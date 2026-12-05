import {readFile,writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {cosmos} from '../soa-i13-cosmos.mjs';
const bytes=await readFile(process.argv[2]),batch=await cosmos(bytes),histogram=Array(9).fill(0),optima=[],all=new Uint8Array(65536);
const expected=[6561,17496,20412,13608,5670,1512,252,24,1];
for(let start=0;start<65536;start+=256){
 const r=batch(start,256);assert.equal(r.start,start);assert.equal(r.count,256);
 for(let i=0;i<9;i++)histogram[i]+=r.histogram[i];optima.push(...r.optima);
 for(let i=0;i<256;i++){let g=start+i,s=0;for(let k=0;k<8;k++)s+=Number(((g>>(2*k))&3)===((21932>>(2*k))&3));assert.equal(r.scores[i],s);all[g]=r.scores[i];}
}
assert.deepEqual(histogram,expected);assert.deepEqual(optima,[21932]);
for(const [s,c] of [[-1,1],[65536,1],[0,257],[0,0],[65535,2],[0.5,1]])assert.throws(()=>batch(s,c));
const sha=async b=>Buffer.from(await crypto.subtle.digest('SHA-256',b)).toString('hex');
const prior=JSON.parse(await readFile('soa-generative-receipt.json','utf8'));
const receipt={domain:'SOA-I13-012',prior:prior.digest,module:await sha(bytes),scoreVector:await sha(all),histogram,optima,count:65536,batches:256,authority:'NONE'};
receipt.digest=await sha(new TextEncoder().encode(JSON.stringify(receipt)));
await writeFile('soa-cosmos-receipt.json',JSON.stringify(receipt,null,2),{flag:'wx'});
console.log('COSMOS: 65536 actual WASM scores; independent parity PASS; unique optimum 21932');
