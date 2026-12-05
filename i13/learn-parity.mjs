import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {remembering,genesis} from '../soa-i13-memory.mjs';
import {learning} from '../soa-i13-learn.mjs';
const anton=await readFile(process.argv[2]),wasm=await readFile(process.argv[3]);
const m=await remembering(anton),learn=await learning(anton,wasm);
const base=[1,1,1,1,1,1,1,1,1,1,0,1,0,0];
let state={records:[],anchor:genesis};
assert.equal((await learn(state.records,state.anchor)).strategy,0);
for(const [trit,want] of [[1,3],[0,2],[-1,1],[1,1]]){
 const v=base.slice();v[0]=trit;state=await m.append(state.records,state.anchor,v);
 const before=JSON.stringify(state);const result=await learn(state.records,state.anchor);
 assert.equal(result.strategy,want);assert.equal(result.authority,'NONE');assert.equal(JSON.stringify(state),before);
}
const bad=structuredClone(state.records);bad[0].trit=-1;
await assert.rejects(()=>learn(bad,state.anchor));
await assert.rejects(()=>learn(state.records,genesis));
await assert.rejects(()=>learn(state.records.slice(0,3),state.anchor));
console.log('LEARNING: 5 strategies observed; 3 adversarial histories rejected; source unchanged');
