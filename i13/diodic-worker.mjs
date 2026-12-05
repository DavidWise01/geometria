import {readFile} from 'node:fs/promises';
import {diodic} from '../soa-string11m-diodic.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const [path,dir,module,mode,count,head]=process.argv.slice(2);
try{
 const gate=async stage=>{
 if(mode==='race'&&stage==='before-create')await new Promise(resolve=>{process.once('message',resolve);process.send('READY');});
 if(mode==='interrupt'&&stage==='partial'){process.send('PARTIAL');await new Promise(()=>setInterval(()=>{},1000));}
 };
 const m=await diodic(dir,await readFile(path),module,[],await genesis(),gate);
 const result=mode==='verify'?await m.verify(Number(count),head):await m.retain(Number(count),head,2,[21932,21932,21932]);
 process.send({status:'PASS',result},()=>process.disconnect());
}catch(e){process.exitCode=2;process.send({status:'HOLD',reason:e.message},()=>process.disconnect());}
