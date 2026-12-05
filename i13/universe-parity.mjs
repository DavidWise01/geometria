import {readFile,writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {universe} from '../soa-i13-universe.mjs';
const bytes=await readFile(process.argv[2]),run=await universe(bytes),hist=[0,0,0,0],rows=[];
for(const h of [0,1,3])for(const f of [0,1,3])for(const p of [0,1,3])for(const age of [0,3,4,1024])for(const debt of [0,1,1024]){
 const want=h>0?1:f>0||debt>0?2:p>=3&&age<=3?3:0;
 const actual=run([h,f,p,age,debt]);assert.equal(actual,want);hist[actual]++;rows.push([h,f,p,age,debt,actual]);
}
for(const v of [[],[0,0,1,-1,0],[0,0,1,0,0.5],[1024,1,0,0,0],[0,0,0,1025,0],[0,0,0,0,1025]])assert.throws(()=>run(v));
const sha=async b=>Buffer.from(await crypto.subtle.digest('SHA-256',b)).toString('hex');
const prev=JSON.parse(await readFile('soa-cosmos-receipt.json','utf8'));assert.deepEqual(prev.optima,[21932]);
const receipt={domain:'SOA-I13-013',prior:prev.digest,module:await sha(bytes),ancestral:21932,histogram:hist,count:rows.length,vector:await sha(new TextEncoder().encode(JSON.stringify(rows))),authority:'NONE'};
receipt.digest=await sha(new TextEncoder().encode(JSON.stringify(receipt)));await writeFile('soa-universe-receipt.json',JSON.stringify(receipt,null,2),{flag:'wx'});console.log('UNIVERSE: '+rows.length+' contextual comparisons; six invalid capsules rejected; ancestry retained');
