/** Real-time screen, focus and mute test on a scale-2 touch device. */
const {chromium}=require('playwright-core');
const {pathToFileURL}=require('node:url');
const assert=require('node:assert/strict');
const fs=require('node:fs');

(async()=>{
 const browser=await chromium.launch({headless:true,executablePath:process.env.CHROME||'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',args:['--mute-audio']});
 try {
  const page=await browser.newPage({viewport:{width:844,height:390},deviceScaleFactor:2,isMobile:true,hasTouch:true,reducedMotion:'reduce'});
  const errors=[];
  page.on('pageerror',e=>errors.push(e.stack));
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())});
  await page.addInitScript(()=>{
    window.notes=0;
    const orig=OscillatorNode.prototype.start;
    OscillatorNode.prototype.start=function(...a){window.notes++;return orig.apply(this,a);};
  });
  await page.goto(pathToFileURL(process.cwd()+'/dist/替我回家.html').href);
  await page.waitForSelector('canvas[data-loaded="true"]',{timeout:8000});
  const canvas=page.locator('canvas'),screen=()=>canvas.getAttribute('data-phase');
  const hint=()=>page.locator('#words').textContent();
  const wait=ms=>page.waitForTimeout(ms);
  const tap=async(x,y)=>{const b=await canvas.boundingBox();await page.touchscreen.tap(b.x+x*b.width/1280,b.y+y*b.height/720);await wait(152);};
  const snap=async name=>page.screenshot({path:'.local/shots/'+name+'.png',scale:'css'});
  fs.mkdirSync('.local/shots',{recursive:true});
  const voices=()=>page.evaluate(()=>window.notes);
  await wait(360);
  await snap('phone');
  await tap(1124,42);
  await tap(155,347);
  console.log('phone',await hint(),'oscillators after mute',await voices());
  assert.equal(await voices(),0);
  await tap(1125,42);
  await tap(430,400);
  assert.ok(await voices()>0);
  await page.evaluate(()=>window.dispatchEvent(new Event('blur')));await wait(300);
  assert.equal(await screen(),'Paused');
  await tap(639,356);
  assert.equal(await screen(),'Knock');
  await tap(781,352);await wait(4100);assert.equal(await screen(),'Hall');
  await tap(387,418);await wait(675);await tap(891,415);await wait(2020);
  console.log('touch',await hint());
  assert.match(await hint(),/门开了/);
  await snap('touch');
  await page.setViewportSize({width:390,height:844});await wait(320);await snap('portrait');
  await page.setViewportSize({width:980,height:495});await wait(320);await tap(653,215);await wait(1450);
  assert.equal(await screen(),'Table');
  await page.keyboard.press('KeyR');await wait(440);assert.equal(await screen(),'Table');
  await tap(1210,42);await tap(638,497);await wait(355);assert.equal(await screen(),'Knock');
  assert.deepEqual(errors,[]);
  console.log('Passed. Reduced motion, touch, mute, pause on blur, two rotations, reset, return to title.');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
