import {readFile} from 'node:fs/promises';
import {embassy} from '../soa-string11m-native-embassy.mjs';
const [fixture,dir,mode]=process.argv.slice(2);
try{const f=JSON.parse(await readFile(fixture)),bytes=await readFile(f.path);
const boundary=async stage=>{if(mode==='race'&&stage==='before-create')await new Promise(r=>{process.once('message',r);process.send('READY')});if(mode==='kill'&&stage==='partial'){process.send('PARTIAL');await new Promise(()=>setInterval(()=>{},1000));}};
const m=await embassy(dir,f.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex'))),f.capsule,f.checkpoint,f.frontier,bytes,f.module,boundary);
const result=mode==='verify'?await m.verify(1,f.expected):mode==='old'?await m.verify(0,m.seed):await m.consume(0,m.seed,f.record);
process.send({result},()=>process.disconnect());
}catch(e){process.exitCode=2;process.send({error:e.message},()=>process.disconnect());}
