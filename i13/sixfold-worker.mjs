import {readFile} from 'node:fs/promises';
import {diodic} from '../soa-string11m-diodic.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const [path,dir,module,mode,count,head,stop]=process.argv.slice(2);
try{
 const boundary=async stage=>{if(mode==='kill'&&stage===stop){process.send('BOUNDARY');await new Promise(()=>setInterval(()=>{},1000));}};
 const m=await diodic(dir,await readFile(path),module,[],await genesis(),boundary);
 const result=mode==='verify'?await m.verify(Number(count),head):await m.retain(Number(count),head,2,[21932,21932,21932]);
 process.send({status:'PASS',result},()=>process.disconnect());
}catch(e){process.exitCode=2;process.send({status:'HOLD',reason:e.message},()=>process.disconnect());}
