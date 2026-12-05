import {readFile,open} from 'node:fs/promises';
import {join} from 'node:path';
import {continuum} from '../soa-i13-continuum.mjs';
const [mode,dir,anchor,...paths]=process.argv.slice(2);
const modules=await Promise.all(paths.map(p=>readFile(p)));
const [t,h,r]=await Promise.all(['soa-environment-receipt.json','soa-adaptive-receipt.json','soa-embassy-receipt.json'].map(async p=>JSON.parse(await readFile(p,'utf8'))));
const anchors={training:t.digest,heldout:h.digest,enrollment:r.proposal.en,signed:r.digest};
try{
 const registry=await continuum(dir,modules,[t,h],anchors);
 let state;
 if(mode==='consume'){
   await new Promise(resolve=>{process.once('message',resolve);process.send('READY');});
   state=await registry.consume(0,registry.genesis,r);
 }else if(mode==='verify'){state=await registry.verify(1,anchor);}
 else if(mode==='genesis'){state=await registry.verify(0,registry.genesis);}
 else if(mode==='interrupt'){
   // Deliberate fault injection, not a production consume operation.
   await registry.verify(0,registry.genesis);
   const f=await open(join(dir,'0001.json'),'wx');
   await f.writeFile('{"domain":"SOA-I13-018",');
   await f.sync();
   process.send('PARTIAL');
   await new Promise(()=>{setInterval(()=>{},1000);});
 }else throw Error('mode');
 process.send({status:'PASS',state},()=>process.disconnect());
}catch(e){process.send({status:'HOLD',reason:String(e.message)},()=>process.disconnect());process.exitCode=2;}
