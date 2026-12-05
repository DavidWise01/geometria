import assert from 'node:assert/strict';
import {temporal,semantics,genesis,append,replay} from '../soa-string11m-temporal.mjs';
import {operators} from '../soa-string11m.mjs';
assert.deepEqual(semantics(temporal),[-1,1,-1]);
let head=await genesis(),history=[];
for(let i=0;i<16;i++){const old=JSON.stringify(history);const v=await append(history,head,operators[i%4],1,2);assert.equal(JSON.stringify(history),old);history=v.history;head=v.head;assert.equal(v.state.reduce((a,b)=>a+b,0),66);}
assert.equal((await replay(history,head)).count,16);
for(const bad of [temporal.replace(')-)',')+)'),temporal.replace(']+]',']-]'),temporal.replace('}-}','}+}'),temporal.replace('reads','writes')])assert.throws(()=>semantics(bad));
for(const mutate of [h=>h.reverse(),h=>h.pop(),h=>h[0].after[0]++,h=>h[0].polarity[1]=-1,h=>h[1].prior='0'.repeat(64)]){const bad=structuredClone(history);mutate(bad);await assert.rejects(()=>replay(bad,head));}
await assert.rejects(()=>append(history,'0'.repeat(64),operators[0],1,2));
console.log('DIODE: 16 append-only transitions; 10 malformed/stale rejections');
