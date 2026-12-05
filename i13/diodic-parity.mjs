import assert from 'node:assert/strict';
import {readFile,writeFile,mkdtemp,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fork} from 'node:child_process';
import {diodic} from '../soa-string11m-diodic.mjs';
import {persistent} from '../soa-string11m-persistent.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const path=resolve(process.argv[2]),bytes=await readFile(path),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex'),g=await genesis();
const root=await mkdtemp(join(tmpdir(),'soa031-')),children=new Set();
function launch(dir,mode,count,head){
 const child=fork(new URL('./diodic-worker.mjs',import.meta.url),[path,dir,module,mode,String(count),head],{stdio:['ignore','inherit','inherit','ipc']});children.add(child);
 let result,ready,partial;const r=new Promise(x=>ready=x),p=new Promise(x=>partial=x);
 child.on('message',m=>{if(m==='READY')ready();else if(m==='PARTIAL')partial();else result=m;});
 const done=new Promise((resolve,reject)=>{child.on('error',reject);child.on('exit',(code,signal)=>{children.delete(child);resolve({code,signal,result});});});
 return {child,ready:r,partial:p,done};
}
const timeout=setTimeout(()=>{for(const p of children)p.kill('SIGKILL');process.exit(1)},180000);
try{
 const race=join(root,'race'),fault=join(root,'fault'),reference=join(root,'reference');await Promise.all([race,fault,reference].map(d=>mkdir(d)));
 const m=await diodic(race,bytes,module,[],g),old=await persistent(reference,bytes,module,[],g);
 const expected=await old.retain(0,old.seed,2,[21932,21932,21932]);
 const a=launch(race,'race',0,m.seed),b=launch(race,'race',0,m.seed);
 await Promise.race([Promise.all([a.ready,b.ready]),a.done.then(()=>{throw Error('early A')}),b.done.then(()=>{throw Error('early B')})]);
 a.child.send('GO');b.child.send('GO');const outcomes=await Promise.all([a.done,b.done]);
 assert.equal(outcomes.filter(x=>x.code===0&&x.result?.status==='PASS').length,1);
 assert.equal(outcomes.filter(x=>x.code===2&&x.result?.status==='HOLD').length,1);
 const accepted=outcomes.find(x=>x.code===0).result.result;assert.deepEqual(accepted,expected);
 const raw=await readFile(join(race,'0001.json'));assert.deepEqual(raw,await readFile(join(reference,'0001.json')));
 const check=await launch(race,'verify',1,expected.frontier).done;assert.equal(check.code,0);assert.deepEqual(check.result.result,expected);
 const f=await diodic(fault,bytes,module,[],g),k=launch(fault,'interrupt',0,f.seed);
 await Promise.race([k.partial,k.done.then(()=>{throw Error('early interruption exit')})]);
 k.child.kill('SIGKILL');assert.equal((await k.done).signal,'SIGKILL');
 const fragment=await readFile(join(fault,'0001.json'));assert(fragment.length>0&&fragment.length<raw.length);assert.deepEqual(fragment,raw.subarray(0,fragment.length));
 for(const [count,head] of [[0,f.seed],[1,expected.frontier]]){const x=await launch(fault,'verify',count,head).done;assert.equal(x.code,2);}
 await assert.rejects(()=>f.retain(0,f.seed,2,[21932,21932,21932]));
 assert.deepEqual(await readFile(join(fault,'0001.json')),fragment);assert.deepEqual(await readFile(join(race,'0001.json')),raw);
 await writeFile('soa-diodic-report.json',JSON.stringify({module,competitors:2,accepted:1,denied:1,receipts:4,frontier:expected.frontier,legacyByteParity:true,interruption:'SIGKILL_AFTER_PARTIAL_WRITE',fragmentBytes:fragment.length,fragmentPreserved:true,restartRejections:2,appendRejected:true,authority:'NONE'},null,2),{flag:'wx'});
 console.log('DIODIC: exclusive writer; exact 030 byte parity; actual SIGKILL during instrumented retain; fragment preserved');
}finally{clearTimeout(timeout);for(const p of children)p.kill('SIGKILL');await rm(root,{recursive:true,force:true});}
