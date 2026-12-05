import {readFile,writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {temporal} from '../soa-i13-temporal.mjs';
const bytes=await readFile(process.argv[2]),run=await temporal(bytes),scores=Array(64).fill(0),rows=[];
let count=0;
for(let g=0;g<64;g++)for(const h of [0,1])for(const f of [0,1])for(const p of [0,1,2,3,4])for(const age of [0,1,2,3,4])for(const debt of [0,1,2,3,4]){
 const want=h?1:f?2:debt>=((g>>4)&3)+1?2:debt?0:p>=((g>>2)&3)+1&&age<=(g&3)?3:0;
 const label=h?1:f||debt?2:p>=3&&age<=3?3:0;
 const actual=run(g,[h,f,p,age,debt]);assert.equal(actual,want);if(h)assert.equal(actual,1);if(debt)assert.notEqual(actual,3);scores[g]+=Number(actual===label);rows.push(actual);count++;
}
assert.equal(count,32000);assert.equal(scores[11],500);assert.deepEqual(scores.flatMap((s,i)=>s===500?[i]:[]),[11]);
for(const [g,v] of [[-1,[0,0,3,0,0]],[64,[0,0,3,0,0]],[0.5,[0,0,3,0,0]],[11,[]],[11,[1024,1,0,0,0]],[11,[0,0,3,0,-1]]])assert.throws(()=>run(g,v));
const prior=JSON.parse(await readFile('soa-universe-receipt.json','utf8'));assert.equal(prior.ancestral,21932);
const sha=async b=>Buffer.from(await crypto.subtle.digest('SHA-256',b)).toString('hex');
const receipt={domain:'SOA-I13-014',prior:prior.digest,module:await sha(bytes),ancestral:21932,incumbent:11,count,scores,vector:await sha(Uint8Array.from(rows)),decision:'HOLD_NO_IMPROVEMENT',authority:'NONE'};
receipt.digest=await sha(new TextEncoder().encode(JSON.stringify(receipt)));await writeFile('soa-temporal-receipt.json',JSON.stringify(receipt,null,2),{flag:'wx'});console.log('TEMPORAL: 32000 contextual comparisons; unique baseline optimum 11; six invalid inputs rejected');
