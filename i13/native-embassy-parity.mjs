import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,mkdtemp,rm} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {fork} from 'node:child_process';
import {embassy,compiledGate,hash} from '../soa-string11m-native-embassy.mjs';
import {embassy as original} from '../soa-string11m-embassy-registry.mjs';
const path=resolve(process.argv[2]),bytes=await readFile(path),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex'),gate=await compiledGate(bytes,module);
let comparisons=0;for(const a of [-1,0,1])for(const b of [-1,0,1])for(const c of [-1,0,1])for(const used of [0,1])for(const prior of [0,1023,1024]){assert.equal(gate([a,b,c,prior,prior+1,used]),a===1&&b===1&&c===1&&used===0&&prior<1024?1:-1);comparisons++;}
for(const args of [[1,1,1,-1,0,0],[1,1,1,0,0,0],[1,1,1,1023,1025,0],[1,1,1,0,1,-1]]){assert.equal(gate(args),-1);comparisons++;}
const report=JSON.parse(await readFile('soa-embassy-witness-report.json')),record=report.records[0],p=record.proposal,keys=report.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex'))),args=[keys,p.capsule,p.checkpoint,p.frontier];
const root=await mkdtemp(join(tmpdir(),'soa039-')),children=new Set();
function launch(dir,mode){const c=fork(new URL('./native-embassy-worker.mjs',import.meta.url),[join(root,'fixture.json'),dir,mode],{stdio:['ignore','inherit','inherit','ipc']});children.add(c);let ready,result;const boundary=new Promise(r=>ready=r);c.on('message',m=>{if(typeof m==='string')ready(m);else result=m;});const done=new Promise((r,j)=>{c.on('error',j);c.on('exit',(code,signal)=>{children.delete(c);r({code,signal,result});});});return {c,boundary,done};}
const timeout=setTimeout(()=>{for(const c of children)c.kill('SIGKILL');process.exit(1)},180000);
try{const ref=join(root,'ref'),race=join(root,'race'),fault=join(root,'fault');await Promise.all([ref,race,fault].map(d=>mkdir(d)));
 const m=await original(ref,...args),expected=await m.consume(0,m.seed,record),raw=await readFile(join(ref,'0001.json'));
 await writeFile(join(root,'fixture.json'),JSON.stringify({path,module,keys:report.keys,capsule:p.capsule,checkpoint:p.checkpoint,frontier:p.frontier,record,expected:expected.head}),{flag:'wx'});
 const a=launch(race,'race'),b=launch(race,'race');await Promise.race([Promise.all([a.boundary,b.boundary]),a.done.then(()=>{throw Error('early A')}),b.done.then(()=>{throw Error('early B')})]);a.c.send('GO');b.c.send('GO');const results=await Promise.all([a.done,b.done]);assert.equal(results.filter(x=>x.code===0).length,1);assert.equal(results.filter(x=>x.code===2).length,1);
 assert.deepEqual(await readFile(join(race,'0001.json')),raw);const fresh=await launch(race,'verify').done;assert.equal(fresh.code,0);assert.deepEqual(fresh.result.result,expected);
 const k=launch(fault,'kill');await Promise.race([k.boundary,k.done.then(()=>{throw Error('early kill')})]);k.c.kill('SIGKILL');assert.equal((await k.done).signal,'SIGKILL');
 const fragment=await readFile(join(fault,'0001.json'));assert(fragment.length>0&&fragment.length<raw.length);assert.deepEqual(fragment,raw.subarray(0,fragment.length));
 for(const mode of ['old','verify','retry'])assert.equal((await launch(fault,mode).done).code,2);assert.deepEqual(await readFile(join(fault,'0001.json')),fragment);
 await writeFile('soa-native-embassy-report.json',JSON.stringify({module,comparisons,accepted:1,denied:1,byteParity:true,freshProcess:true,interruption:'SIGKILL_AFTER_PARTIAL',fragmentBytes:fragment.length,fragmentPreserved:true,rejections:3,independentCustody:'HOLD',authority:'NONE'},null,2),{flag:'wx'});
 console.log('NATIVE EMBASSY: '+comparisons+' gate comparisons; exclusive writer; SIGKILL preservation');
}finally{clearTimeout(timeout);for(const c of children)c.kill('SIGKILL');await rm(root,{recursive:true,force:true});}
