import {readFile} from 'node:fs/promises';
import {inspect,execute} from '../soa-string11m-diodic-receipt.mjs';
const [fixture,registry,out,mode]=process.argv.slice(2);
try{const f=JSON.parse(await readFile(fixture)),bytes=await readFile(f.path);
 const boundary=async stage=>{if(stage===mode){process.send(stage);await new Promise(()=>setInterval(()=>{},1000));}};
 const result=mode==='inspect'?await inspect(f,bytes,registry,out):await execute(f,bytes,registry,out,boundary);
 process.send({result},()=>process.disconnect());
}catch(e){process.exitCode=2;process.send({error:e.message},()=>process.disconnect());}
