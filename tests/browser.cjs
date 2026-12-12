/**
 * End-to-end acceptance test of the shipped file or the public Pages game. Only the test browser's
 * animation clock is controlled. All actions arrive as genuine input events.
 * Run with playwright-core in NODE_PATH and CHROME set to a Chrome executable.
 */
const { chromium }=require('playwright-core');
const assert=require('node:assert/strict');
const {pathToFileURL}=require('node:url');
const fs=require('node:fs');

async function run(){
 const browser=await chromium.launch({headless:true,executablePath:process.env.CHROME||'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',args:['--mute-audio']});
 const folder='.local/shots/';
 fs.mkdirSync(folder,{recursive:true});
 try{
  const page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:1,hasTouch:true});
  const errors=[],remote=[];
  page.on('pageerror',e=>errors.push(e.stack));
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())});
  page.on('request',req=>{if(req.url().startsWith('http'))remote.push(req.url())});
  await page.addInitScript(()=>{
    let time=1120,queue=[];
    Object.defineProperty(performance,'now',{value:()=>time});
    window.requestAnimationFrame=fn=>queue.push(fn);
    window.advance=ms=>{
      while(ms>0){const dt=Math.min(ms,160);time+=dt;ms-=dt;
        const jobs=queue;queue=[];jobs.forEach(fn=>fn(time));
      }
    };
    window.sounds=[];
    const orig=OscillatorNode.prototype.start;
    OscillatorNode.prototype.start=function(...args){
        window.sounds.push([this.frequency.value,time,this.context.state]);
        return orig.apply(this,args);
    };
  });
  const url=process.env.GAME_URL || pathToFileURL(process.cwd()+'/dist/替我回家.html').href;
  const online=/^https?:/.test(url);
  if(online) {
    page.on('response',r=>{ if (r.status()>=400) console.error('HTTP',r.status(),r.url());});
    page.on('requestfailed',r=>console.error('Request failed',r.url(),r.failure()?.errorText));
  }
  await page.goto(url,{timeout:90000});
  await page.waitForFunction(()=>document.querySelector('canvas').dataset.loaded==='true'||document.querySelector('#ready').innerText.includes('没能'),null,{polling:40,timeout:online?240000:10000});
  const step=async n=>{await page.evaluate(n=>window.advance(n*20),n);assert.deepEqual(errors,[])};
  const text=()=>page.locator('#words').textContent();
  const phase=()=>page.locator('canvas').getAttribute('data-phase');
  const check=async expect=>assert.equal(await phase(),expect,(await text())+' '+expect);
  const note=async str=>assert.ok((await text()).includes(str),(await text())+' missing '+str);
  const seen=new Set();
  const snap=async tag=>{
    console.log(tag,await phase(),await text());
    await page.screenshot({path:folder+tag+'.png'});
    if (process.env.PRESS_SHOTS && !seen.has(tag) &&
        ['cover','together','grab','watch','seam','chase','supper','underbed','album'].includes(tag)) {
      fs.mkdirSync('media',{recursive:true});
      await page.screenshot({path:'media/'+tag+'.jpg',type:'jpeg',quality:94});
    }
    seen.add(tag);
  };
  const tap=async (x,y)=>{await page.mouse.click(x,y);};
  const pressed=async k=>{await page.keyboard.press(k);};
  const sounds=()=>page.evaluate(()=>window.sounds.length);
  await step(11);
  await check('Knock');await snap('cover');
  assert.equal(await sounds(),0);
  await page.touchscreen.tap(136,303);await step(13);
  assert.ok(await sounds()>0,'web audio');
  await note('还差两下');await tap(620,107);await step(21);
  await pressed('Space');await step(58);await note('有人学你');await snap('reply');
  await step(119);await check('Hall');await snap('hall');
  await tap(1215,41);await step(6);await check('Paused');await snap('pause');
  await step(300);await pressed('Escape');await step(7);await check('Hall');
  await tap(388,417);await step(42);await note('现在去右手印');
  await tap(892,417);await step(79);await snap('together');await step(23);await note('门开了');
  await tap(654,214);await step(82);await check('Table');await snap('supper');
  for (const [x,y,n] of [[236,251,48],[500,578,84],[705,246,64],[1011,567,82],[1159,249,90]]){
    await tap(x,y);
    if(x===705){await step(54);await snap('grab');await step(10);}
    else await step(n);
  }
  await snap('word');await note('别   让');
  await step(172);await check('Eye');await snap('underbed');
  await tap(290,320);await step(155);await note('现在的脚步');await snap('freeze');
  await step(106);await note('跑出白圈！');await snap('watch');await tap(520,390);await step(7);
  await step(62);
  await tap(987,486);await step(251);await tap(720,418);await step(79);
  await tap(573,353);await step(243);await tap(847,412);await step(87);await step(120);
  await check('Album');await snap('album');
  await pressed('Space');await step(24);await tap(634,491);await step(22);await snap('album3');
  const carve=async(x,y)=>{
    await page.mouse.move(x-74,y+80);await page.mouse.down();
    for(let i=0;i<3;i++){
        const j=i%2===0?1:-1;
        await page.mouse.move(x+74*j,y-80*j,{steps:12});
        await step(2);
    }
    await page.mouse.up();await step(55);
  };
  await carve(922,277);await note('第四声是风');await snap('erased');
  await tap(643,510);await step(55);
  await check('Needle');await snap('seam');
  const circle=async()=>{
    await page.mouse.move(521,367);await page.mouse.down();
    for(let i=0;i<=73;i++){
        const theta=5*i*Math.PI/180;
        await page.mouse.move(Math.round(654-133*Math.cos(theta)),Math.round(367-133*Math.sin(theta)));
        await step(1);
        if(i===54)await snap('chase');
    }
    await page.mouse.up();
  };
  await tap(521,367);await step(17);await circle();
  await step(10);await note('姐姐');await snap('sister');
  await step(59);await tap(654,367);await step(56);await snap('hug');await step(70);
  await note('接电话');await step(144);await check('Doors');await snap('doors');
  await step(240);await note('长按');await snap('listen');
  await tap(636,370);await step(242);await check('End(Receiver)');await snap('receiver');
  await tap(117,553);await step(290);await check('Doors');
  const door=async(x)=>{await page.mouse.move(x,332);await page.mouse.down();await step(56);await page.mouse.up();await step(239);};
  await door(351);await snap('chosen1');const a=await phase();
  assert.ok(['End(Copy)','End(Sister)'].includes(a));
  await pressed('1');await step(290);await check('Doors');
  await door(929);await snap('chosen2');const b=await phase();
  assert.ok(['End(Copy)','End(Sister)'].includes(b));assert.notEqual(a,b);
  await tap(280,552);await step(64);await check('Needle');
  await tap(521,367);await step(17);await circle();await step(69);await circle();await step(18);
  await note('最后一针');await snap('second');
  await step(370);await check('Doors');await tap(640,375);await step(12);await note('缝死');
  await pressed('KeyR');await step(258);await check('Doors');
  await page.keyboard.down('1');await step(60);await page.keyboard.up('1');await step(230);await check(a);
  await pressed('4');await step(70);await check('Album');
  await tap(640,541);await step(18);await tap(640,541);await step(18);await carve(641,214);
  await note('轮到你了');await snap('disobey');
  await pressed('Space');await step(59);await check('Needle');
  await tap(521,367);await step(17);await circle();await step(69);await tap(651,367);
  await step(290);await check('Doors');await step(483);await snap('silent');
  await step(390);await check('End(Mother)');await snap('mother');
  await pressed('3');await step(106);await check('Knock');await note('你还没敲');
  await snap('back');
  if(online) {
    const host=new URL(url);
    const requests=remote.map(x=>new URL(x));
    const outside=requests.filter(x=>x.origin!==host.origin);
    // The public domain may inject its Cloudflare beacon into HTML responses.
    assert.deepEqual(outside.filter(x=>x.origin!=='https://static.cloudflareinsights.com'
      || !x.pathname.startsWith('/beacon.min.js/')),[]);
    if(outside.length) console.log('Host provided Cloudflare Web Analytics.');
    const parts=await page.evaluate(()=>{
      const s=document.querySelector('script[type="module"]').textContent;
      return JSON.parse(s.match(/const parts=(\[\[.*?\]\]);/)[1]).map(([src])=>new URL(src,location.href).href);
    });
    assert.ok(parts.length>0);
    for(const part of parts) {
      assert.equal(new URL(part).origin,host.origin);
      assert.ok(remote.includes(part),'downloaded '+part);
    }
  } else { assert.deepEqual(remote,[]); }
  assert.deepEqual(errors,[]);
  console.log('Passed. All four endings, both routes, '+await sounds()+' audio events. '+(online?'All game payloads came from the game host.':'No network.'));
 }catch(e){
   for(const page of browser.contexts().flatMap(c=>c.pages()))await page.screenshot({path:folder+'failure.png'}).catch(()=>{});
   throw e;
 }finally{await browser.close();}
}
run().catch(e=>{console.error(e);process.exitCode=1;});
