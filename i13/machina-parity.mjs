import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {machina} from '../soa-string11m-machina.mjs';
import {genesis,replay} from '../soa-string11m-temporal.mjs';
const bytes=await readFile(process.argv[2]),digest=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex');
const m=await machina(bytes,digest);let comparisons=0;
for(const p of [-1,0,1])for(const c of [-1,0,1])for(const f of [-1,0,1])for(const k of [0,1,1023,1024]){assert.equal(m.gate([p,c,f,k,k+1,k]),p===-1&&c===1&&f===-1&&k<1024?1:-1);comparisons++;}
let history=[],head=await genesis(),transitions=0;
for(const n of [1,2,3,4,5,6,7,8,9]){
 const snapshot=JSON.stringify(history),r=await m.traverse(history,head,n);assert.equal(JSON.stringify(history),snapshot);assert.deepEqual(r.history.slice(0,history.length),history);assert.equal(r.transitions,n*n);assert.equal(r.state.reduce((a,b)=>a+b,0),66);history=r.history;head=r.head;transitions+=n*n;
}
assert.equal((await replay(history,head)).count,285);
for(const n of [0,10,1.5])await assert.rejects(()=>m.traverse(history,head,n));
await assert.rejects(()=>m.traverse(history,'0'.repeat(64),1));
await assert.rejects(()=>machina(bytes,'0'.repeat(64)));
await writeFile('soa-machina-report.json',JSON.stringify({comparisons,transitions,head,module:digest,authority:'NONE'},null,2),{flag:'wx'});
console.log('MACHINA: 108 native gate comparisons; 285 transitions; five negative tests');
