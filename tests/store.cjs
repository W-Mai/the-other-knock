/** Check the public trailer, image deep links, launch link and download catalogue. */
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { chromium } = require('playwright-core');
const base = new URL(process.env.STORE_URL || 'http://127.0.0.1:41889/store/');
const out = '.local/shots';
fs.mkdirSync(out, {recursive:true});

(async () => {
  const browser = await chromium.launch({
    headless:true,
    executablePath:process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    args:['--mute-audio','--disable-gpu']
  });
  try {
    const errors = [];
    const main = await browser.newPage({ viewport: {width:1440,height:960}, reducedMotion:'reduce' });
    const listen = page => {
      page.on('pageerror', e => errors.push(e.stack));
      page.on('response', r => { if (r.status() >= 400) errors.push(r.status()+' '+r.url()); });
    };
    listen(main);
    const open = (page, url) => page.goto(url.toString(), {timeout:90000});
    const snap = (page, name, fullPage=false) => page.screenshot({path:out+'/store-'+name+'.png',fullPage,scale:'css'});
    const noOverflow = async page => {
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1), false);
    };
    await open(main, base);
    const shots = main.locator('.frames button');
    assert.equal(await shots.count(), 6);
    await snap(main,'desktop');
    await snap(main,'full',true);
    await noOverflow(main);
    assert.ok(await main.locator('img[src]').evaluateAll(imgs => imgs.every(i => i.naturalWidth > 0)));
    await main.locator('.screen-play').click();
    await main.waitForFunction(() => document.querySelector('video').currentTime > .5, null, {timeout:60000});
    const seconds = await main.locator('video').evaluate(v => {
      v.textTracks[0].mode = 'showing';
      return v.duration;
    });
    assert.ok(seconds>29 && seconds<31);
    await main.waitForFunction(() => document.querySelector('video').textTracks[0].cues?.length >= 5);
    await shots.nth(1).click();
    assert.ok(await main.locator('video').evaluate(v => v.paused));
    await main.keyboard.press('ArrowRight');
    assert.equal(new URL(main.url()).hash, '#supper');
    await main.locator('.enlarge').click();
    await main.locator('dialog[open]').waitFor();
    await main.keyboard.press('ArrowRight');
    assert.equal(new URL(main.url()).hash, '#grab');
    assert.match(await main.locator('dialog img').getAttribute('src'), /grab\.jpg$/);
    await snap(main,'zoom');
    await main.keyboard.press('Escape');
    await main.locator('dialog').waitFor({state:'hidden'});
    const packages = await main.locator('.downloads a').evaluateAll(anchors => anchors.map(a => a.href));
    assert.equal(new Set(packages).size,6);
    const root = 'https://github.com/W-Mai/the-other-knock/releases/download/v1.0.0/The-Other-Knock-';
    for (const file of ['macOS-arm64.zip','macOS-x64.zip','Linux-arm64.tar.gz',
                         'Linux-x64.tar.gz','Windows-x64.zip','Offline.html']) {
      assert.ok(packages.includes(root+file),file);
    }
    for (const width of [1280,1024,900,801,800,544,375,320]) {
      await main.setViewportSize({width,height:800});
      await noOverflow(main);
      if (width===900) await snap(main,'tablet');
    }
    const phone = await browser.newPage({viewport:{width:390,height:844},isMobile:true,hasTouch:true,
      reducedMotion:'reduce',deviceScaleFactor:2});
    listen(phone);
    await open(phone, base);
    await snap(phone,'phone');
    await phone.locator('[data-shot="chase"]').tap();
    await phone.locator('.enlarge').tap();
    await phone.locator('dialog .forward').tap();
    assert.equal(new URL(phone.url()).hash,'#together');
    await phone.locator('dialog .close').tap();
    await phone.locator('.take').tap();
    assert.equal(new URL(phone.url()).hash,'#downloads');
    await snap(phone,'downloads');
    await noOverflow(phone);
    await open(phone, new URL('#album',base));
    await phone.reload();
    await phone.locator('[data-shot="album"][aria-pressed="true"]').waitFor();
    await phone.locator('a.play').tap();
    await phone.waitForURL(new URL('../',base).href);
    await phone.waitForSelector('canvas[data-loaded=true]',{timeout:240000});
    await phone.locator('canvas').tap();
    await phone.waitForFunction(() => document.querySelector('#words').textContent.includes('还差两下'));
    assert.deepEqual(errors,[]);
    console.log('Passed. '+seconds.toFixed(2)+'s trailer, captions, keyboard & touch gallery, modal, deep link, six downloads and first knock from phone.');
  } finally {
    await browser.close();
  }
})().catch(error=>{console.error(error);process.exitCode=1;});
