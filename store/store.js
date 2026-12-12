'use strict';
const find = selector => document.querySelector(selector);
const frames = [...document.querySelectorAll('.frames button')];
const gallery = find('.gallery');
const film = find('video');
const play = find('.screen-play');
const stage = find('.theater');
const still = find('.enlarge');
const modal = find('dialog');
const label = find('.shot-name');
let current = 0;
const number = n => String(n).padStart(2, '0');

function show(index, updateURL = true) {
  current = index;
  const target = frames[index];
  frames.forEach(frame => frame.setAttribute('aria-pressed', frame === target));
  label.textContent = target.getAttribute('aria-label');
  find('.counter').textContent = number(index + 1) + ' / ' + number(frames.length);
  if (updateURL) history.replaceState(null, '', '#' + target.dataset.shot);

  film.pause();
  film.controls = false;
  film.hidden = play.hidden = index !== 0;
  still.hidden = index === 0;
  stage.classList.remove('showing-video');
  if (index) {
    const image = target.querySelector('img');
    for (const destination of [still.querySelector('img'), modal.querySelector('img')]) {
      destination.src = image.src;
      destination.alt = image.alt;
    }
  } else if (film.readyState) {
    film.currentTime = 0;
  }
}

function fromFragment() {
  const index = frames.findIndex(frame => frame.dataset.shot === location.hash.slice(1));
  if (index >= 0) show(index, false);
}

function move(direction) {
  const start = modal.open ? 1 : 0;
  const length = frames.length - start;
  show(start + (current - start + direction + length) % length);
}

play.addEventListener('click', async () => {
  play.hidden = true;
  film.controls = true;
  stage.classList.add('showing-video');
  film.focus({preventScroll: true});
  try {
    await film.play();
  } catch (error) {
    if (error.name === 'AbortError') return;
    play.hidden = false;
    stage.classList.remove('showing-video');
    find('.video-fallback').hidden = false;
  }
});
film.addEventListener('ended', () => show(0));
still.addEventListener('click', () => modal.showModal());
find('.close').addEventListener('click', () => modal.close());
modal.addEventListener('click', event => {
  if (event.target === modal) modal.close();
});
frames.forEach((frame, i) => frame.addEventListener('click', () => show(i)));
for (const panel of [gallery, modal]) {
  for (const button of panel.querySelectorAll('.skip')) {
    button.addEventListener('click', () => move(button.classList.contains('back') ? -1 : 1));
  }
  panel.addEventListener('keydown', event => {
    if (event.target === film || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    event.preventDefault();
    const focusFrame = frames.includes(event.target);
    move(event.key === 'ArrowLeft' ? -1 : 1);
    if (focusFrame) frames[current].focus({preventScroll: true});
    else if (!modal.open && event.target.hidden) stage.focus({preventScroll: true});
  });
  let down;
  panel.addEventListener('touchstart', event => {
    down = event.touches.length === 1 && event.target !== film ? event.touches[0] : null;
  }, {passive: true});
  panel.addEventListener('touchend', event => {
    if (!down || !event.changedTouches.length) return;
    const x = event.changedTouches[0].clientX - down.clientX;
    const y = event.changedTouches[0].clientY - down.clientY;
    if (Math.abs(x) > 45 && Math.abs(x) > 1.5 * Math.abs(y)) move(x < 0 ? 1 : -1);
    down = null;
  }, {passive: true});
}
const share = find('#share');
let reset;
share.addEventListener('click', async () => {
  const uri = new URL(location.href);
  uri.hash = frames[current].dataset.shot;
  try {
    if (navigator.share && matchMedia('(pointer: coarse)').matches) {
      await navigator.share({title: document.title, url: uri.href});
    } else {
      await navigator.clipboard.writeText(uri.href);
      const text = share.querySelector('span');
      text.textContent = '已复制';
      share.classList.add('copied');
      clearTimeout(reset);
      reset = setTimeout(() => {
        text.textContent = '分享';
        share.classList.remove('copied');
      }, 2000);
    }
  } catch (error) {
    if (error.name !== 'AbortError') window.prompt('复制此链接', uri.href);
  }
});
document.addEventListener('visibilitychange', () => {
  if (document.hidden) film.pause();
});
window.addEventListener('hashchange', fromFragment);
if (matchMedia('(max-width: 800px)').matches) {
  film.poster = '../media/cover.jpg';
  frames[0].querySelector('img').src = film.poster;
}
show(0, false);
fromFragment();
