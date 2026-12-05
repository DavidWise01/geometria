import {readFile,writeFile,mkdtemp,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fork} from 'node:child_process';
import assert from 'node:assert/strict';
const paths=process.argv.slice(2),root=await mkdtemp(join(tmpdir(),'soa019-'));
const children=new Set();
function launch(mode,dir,anchor='-'){
 const child=fork(new URL('./archive-worker.mjs',import.meta.url),[mode,dir,anchor,...paths],{stdio:['ignore','inherit','inherit','ipc']});children.add(child);
 let resolveReady,resolvePartial;
 const ready=new Promise(r=>resolveReady=r),partial=new Promise(r=>resolvePartial=r);
 let result;child.on('message',m=>{if(m==='READY')resolveReady();else if(m==='PARTIAL')resolvePartial();else result=m;});
 const done=new Promise((resolve,reject)=>{child.on('error',reject);child.on('exit',(code,signal)=>{children.delete(child);resolve({code,signal,result});});});
 return {child,ready,partial,done};
}
const run=async (...args)=>launch(...args).done;
const timeout=setTimeout(()=>{for(const p of children)p.kill('SIGKILL');console.error('archive timeout');process.exit(1)},180000);
try{
 const race=join(root,'race'),broken=join(root,'interrupted');await mkdir(race);await mkdir(broken);
 const p=launch('consume',race),q=launch('consume',race);
 await Promise.race([Promise.all([p.ready,q.ready]),p.done.then(()=>{throw Error('early exit A')}),q.done.then(()=>{throw Error('early exit B')})]);
 p.child.send('GO');q.child.send('GO');
 const results=await Promise.all([p.done,q.done]);
 assert.equal(results.filter(x=>x.code===0&&x.result?.status==='PASS').length,1);
 assert.equal(results.filter(x=>x.code===2&&x.result?.status==='HOLD').length,1);
 const state=results.find(x=>x.code===0).result.state;assert.equal(state.incumbent,22);
 const original=await readFile(join(race,'0001.json'));
 assert.deepEqual(original,await readFile('soa-continuum-link.json'));
 const restarted=await run('verify',race,state.anchor);assert.equal(restarted.code,0);assert.deepEqual(restarted.result.state,state);
 const stale=await run('genesis',race);assert.equal(stale.code,2);
 const wrong=await run('verify',race,'0'.repeat(64));assert.equal(wrong.code,2);
 const k=launch('interrupt',broken);
 await Promise.race([k.partial,k.done.then(()=>{throw Error('early fault exit')})]);
 k.child.kill('SIGKILL');const killed=await k.done;assert.equal(killed.signal,'SIGKILL');
 const fragment=await readFile(join(broken,'0001.json'));
 const denied=await run('verify',broken,state.anchor);assert.equal(denied.code,2);
 const blocked=await run('genesis',broken);assert.equal(blocked.code,2);
 assert.deepEqual(await readFile(join(broken,'0001.json')),fragment);
 assert.deepEqual(await readFile(join(race,'0001.json')),original);
 const receipt={domain:'SOA-I13-019',prior:state.anchor,incumbent:22,competingProcesses:2,accepted:1,denied:1,restarted:true,staleRejected:true,wrongAnchorRejected:true,partialWriteRejected:true,partialGenesisRejected:true,fragmentPreserved:true,authority:'NONE'};
 receipt.digest=Buffer.from(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(receipt)))).toString('hex');
 await writeFile('soa-archive-receipt.json',JSON.stringify(receipt,null,2),{flag:'wx'});
 console.log('ARCHIVE: 2 competing consumers; exactly 1 accepted; fresh process readback; SIGKILL partial fixture HOLD');
}finally{clearTimeout(timeout);for(const p of children)p.kill('SIGKILL');await rm(root,{recursive:true,force:true});}
