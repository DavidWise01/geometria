import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {cortex} from '../soa-i13-cortex.mjs';
const run=await cortex(await readFile(process.argv[2]));
const base=[1,1,1,1,1,1,1,1,1,1,0,1,0,0];
let n=0;
for(let pass=0;pass<10;pass++){
 assert.equal(run(base),1);n++;
 for(let i=0;i<10;i++)for(const t of [-1,0]){const v=base.slice();v[i]=t;assert.equal(run(v),t);n++;}
 for(const [i,v,t] of [[10,1024,-1],[11,0,-1],[12,1,-1],[12,-1,0],[13,2,0]]){const x=base.slice();x[i]=v;assert.equal(run(x),t);n++;}
 assert.throws(()=>run([]));assert.equal(run(base),1);n++;
}
console.log('REUSABLE_EXECUTIONS = '+n+'/270; INVALID_CAPSULE = 10/10');
