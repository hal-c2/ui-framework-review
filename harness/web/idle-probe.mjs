// idle CPU of the browser tree in a given app state. node idle-probe.mjs <url> <state: fresh|focusinput|afternew>
import { chromium } from "playwright"; import fs from "node:fs";
const [url, state] = process.argv.slice(2); const W=1280,H=800;
const b = await chromium.launch({headless:true}); const p = await (await b.newContext({viewport:{width:W,height:H}})).newPage();
await p.goto(url); await new Promise(r=>setTimeout(r,1500));
if (state==="focusinput") await p.mouse.click(436,28);
if (state==="afternew") { await p.mouse.click(888,28); }
await new Promise(r=>setTimeout(r,2000));
const kids=(pid)=>{let out=[pid];for(const d of fs.readdirSync("/proc")){if(!/^\d+$/.test(d))continue;try{const s=fs.readFileSync(`/proc/${d}/stat`,"utf8");const pp=+s.slice(s.lastIndexOf(")")+2).split(" ")[1];if(pp===pid)out.push(...kids(+d));}catch{}}return out};
const ticks=(ps)=>ps.reduce((a,x)=>{try{const s=fs.readFileSync(`/proc/${x}/stat`,"utf8");const f=s.slice(s.lastIndexOf(")")+2).split(" ");return a+ +f[11]+ +f[12]}catch{return a}},0);
const ps=kids(process.pid).slice(1); const t0=ticks(ps), w0=Date.now(); await new Promise(r=>setTimeout(r,8000));
console.log(state, ((ticks(kids(process.pid).slice(1))-t0)/100/((Date.now()-w0)/1000)*100).toFixed(2)+"%");
await b.close();
