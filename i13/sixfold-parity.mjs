import assert from 'node:assert/strict';
import {readFile,writeFile,mkdtemp,mkdir,rm,readdir} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fork} from 'node:child_process';
import {persistent} from '../soa-string11m-persistent.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const path=resolve(process.argv[2]),bytes=await readFile(path),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex'),g=await genesis();
const root=await mkdtemp(join(tmpdir(),'soa032-')),children=new Set();
function launch(dir,mode,count,head,stop='none'){
 const child=fork(new URL('./sixfold-worker.mjs',import.meta.url),[path,dir,module,mode,String(count),head,stop],{stdio:['ignore','inherit','inherit','ipc']});children.add(child);
 let result,ready;const boundary=new Promise(r=>ready=r);
 child.on('message',m=>{if(m==='BOUNDARY')ready();else result=m;});
 const done=new Promise((resolve,reject)=>{child.on('error',reject);child.on('exit',(code,signal)=>{children.delete(child);resolve({code,signal,result});});});
 return {child,boundary,done};
}
const timeout=setTimeout(()=>{for(const p of children)p.kill('SIGKILL');process.exit(1)},180000);
try{
 const ref=join(root,'reference');await mkdir(ref);const m=await persistent(ref,bytes,module,[],g);
 const expected=await m.retain(0,m.seed,2,[21932,21932,21932]),raw=await readFile(join(ref,'0001.json'));
 const stages=['before-create','created','partial','written','file-synced','directory-synced'],results=[];
 for(let i=0;i<stages.length;i++){
 const stage=stages[i],dir=join(root,stage);await mkdir(dir);
 const child=launch(dir,'kill',0,m.seed,stage);
 await Promise.race([child.boundary,child.done.then(()=>{throw Error('early exit '+stage);})]);
 child.child.kill('SIGKILL');assert.equal((await child.done).signal,'SIGKILL');
 const names=await readdir(dir);assert.deepEqual(names,i===0?[]:['0001.json']);
 const observed=i===0?Buffer.alloc(0):await readFile(join(dir,'0001.json'));
 if(i===1)assert.equal(observed.length,0);
 if(i===2){assert(observed.length>0&&observed.length<raw.length);assert.deepEqual(observed,raw.subarray(0,observed.length));}
 if(i>=3)assert.deepEqual(observed,raw);
 const old=await launch(dir,'verify',0,m.seed).done,next=await launch(dir,'verify',1,expected.frontier).done;
 assert.equal(old.code,i===0?0:2);assert.equal(next.code,i>=3?0:2);
 if(i===0)assert.equal(old.result.result.frontier,m.seed);
 if(i>=3)assert.deepEqual(next.result.result,expected);
 if(i>0){const retry=await launch(dir,'retry',0,m.seed).done;assert.equal(retry.code,2);assert.deepEqual(await readFile(join(dir,'0001.json')),observed);}
 else assert.deepEqual(await readdir(dir),[]);
 results.push({stage,bytes:observed.length,oldFrontier:old.code===0?'PASS':'HOLD',proposedFrontier:next.code===0?'PASS':'HOLD',fileSyncCompleted:i>=4,directorySyncCompleted:i>=5,staleRetry:i===0?'UNTESTED':'DENIED',finality:'HOLD',authority:'NONE'});
 }
 await writeFile('soa-sixfold-report.json',JSON.stringify({domain:'STRING-11M-032',module,referenceBytes:raw.length,frontier:expected.frontier,interruptions:6,readbacks:12,staleRetries:5,results,independentCustody:'HOLD',authority:'NONE'},null,2),{flag:'wx'});
 console.log('SIXFOLD: six SIGKILL stages; 12 fresh-process readbacks; five stale retries rejected');
}finally{clearTimeout(timeout);for(const p of children)p.kill('SIGKILL');await rm(root,{recursive:true,force:true});}
