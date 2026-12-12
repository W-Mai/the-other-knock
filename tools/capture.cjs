// Capture an actual offline browser run. No microphone, no desktop, no stage jumps.
const {chromium}=require('playwright-core');
const {pathToFileURL}=require('node:url');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
(async()=>{
  const br=await chromium.launch({headless:true,executablePath:process.env.CHROME||'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',args:['--mute-audio','--autoplay-policy=no-user-gesture-required']});
  try{
    const p=await br.newPage({viewport:{width:1280,height:720}, deviceScaleFactor:1});
    p.on('pageerror',e=>console.log('err',e.stack));
    p.on('console',m=>{if(m.type()==='error') console.log(m.text().slice(0,500));});
    fs.mkdirSync('.local',{recursive:true});
    fs.writeFileSync('.local/take.webm','');
    await p.exposeFunction('chunk',bytes=>fs.appendFileSync('.local/take.webm',Buffer.from(bytes,'base64')));
    await p.addInitScript(()=>{
      const context=new AudioContext({sampleRate:48000}), sink=context.createMediaStreamDestination();
      const orig=AudioNode.prototype.connect;
      AudioNode.prototype.connect=function(node,...args) {
        if(node===context.destination)orig.call(this,sink);
        return orig.call(this,node,...args);
      };
      window.AudioContext=new Proxy(window.AudioContext,{construct:()=>context});
      const tasks=[];
      window.startTake=async()=>{
        await context.resume();
        const film=document.querySelector('canvas').captureStream(50);
        const stream=new MediaStream([...film.getVideoTracks(), ...sink.stream.getAudioTracks()]);
        const movie=new MediaRecorder(stream,{mimeType:'video/webm;codecs=vp8,opus',videoBitsPerSecond:14000000,audioBitsPerSecond:192000});
        movie.ondataavailable=e=>{
           if(!e.data.size)return;
           const r=new FileReader(), prev=tasks.at(-1)||Promise.resolve();
           tasks.push(new Promise(resolve=>{r.onload=async()=>{await prev;await window.chunk(r.result.slice(r.result.lastIndexOf(',')+1));resolve();};r.readAsDataURL(e.data);}));
        };
        window.stopTake=()=>new Promise(resolve=>{
          movie.onstop=async()=>{await Promise.all(tasks);resolve();};movie.stop();
        });
        movie.start(750);
      };
    });
    await p.goto(pathToFileURL(process.cwd()+'/dist/替我回家.html').href);
    await p.waitForSelector('canvas[data-loaded=true]',{timeout:9000});
    const now=()=>Date.now();
    const wait=ms=>p.waitForTimeout(Math.max(ms,0));
    const tap=(x,y)=>p.mouse.click(x,y,{delay:29});
    const phase=async k=>p.waitForFunction(key=>document.querySelector('canvas').dataset.phase===key,k,{timeout:18000});
    const at=async(key)=>p.waitForFunction(q=>document.querySelector('#words').textContent.includes(q),key,{timeout:11000});
    await wait(550);
    await p.evaluate(()=>window.startTake());
    const begin=now();
    const mark=async(name)=>console.log(name,(now()-begin)/1000,await p.locator('#words').innerText());
    try {
      await wait(1570);await tap(94,501);await wait(315);await tap(156,505);await wait(736);await tap(207,506);
      await phase('Hall');await mark('hall');await wait(1020);
      await tap(388,417);await wait(846);await tap(892,417);await at('门开了');await wait(730);await tap(654,214);
      await phase('Table');await mark('table');await wait(1080);
      let t=now();
      for(const [x,y,ms] of [[236,251,965],[500,578,1680],[705,246,1280],[1011,567,1640],[1159,249,1800]]){
        await tap(x,y);t+=ms;await wait(t-now());
      }
      await mark('supper');
      await phase('Eye');await mark('eye');await wait(710);await tap(290,320);await at('跑出白圈！');
      await wait(530);await tap(752,494);await at('撕下来了');await wait(1250);await mark('rip');
    }finally{await p.evaluate(()=>window.stopTake());}
  }finally{await br.close();}
  const ts=execFileSync("ffprobe",["-v","error","-show_entries","packet=pts_time","-select_streams","v:0","-of","csv=p=0",".local/take.webm"],{encoding:"utf8"}).trim().split("\n");
  const last=Number(ts.at(-1));
  if(!Number.isFinite(last)||last<20)throw Error("Incomplete recording");
  const fade=last-0.68;
  console.log(ts.length+' frames. Duration '+last+' seconds.');
  execFileSync('ffmpeg',['-y','-loglevel','error','-i','.local/take.webm','-vf','fps=30,fade=t=in:d=0.28,fade=t=out:st='+fade+':d=0.65','-c:v','libx264','-pix_fmt','yuv420p','-crf','16','-preset','fast','-c:a','aac','-b:a','192k','-af','areverse,afade=t=in:d=0.6,areverse','-movflags','+faststart','dist/替我回家-试玩.mp4'],{stdio:'inherit'});
})().catch(e=>{console.error(e);process.exitCode=1;});
