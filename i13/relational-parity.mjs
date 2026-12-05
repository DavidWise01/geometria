import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {relationalSun} from '../soa-string11m-relational.mjs';
import {architecture,parse} from '../soa-string11m.mjs';
import {genesis,replay} from '../soa-string11m-temporal.mjs';
const bytes=await readFile(process.argv[2]),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex'),m=await relationalSun(bytes,module);
const edges=parse(architecture).edges;assert.deepEqual(edges,[[1,2],[2,3],[3,4],[3,5],[5,6],[5,7],[7,8],[8,9],[8,10],[10,11]]);
let comparisons=0,accepted=0;
for(let a=1;a<=11;a++)for(let b=1;b<=11;b++)for(let A=0;A<=2;A++)for(let B=0;B<=2;B++)for(let C=0;C<=2;C++){
 const ok=edges.some(e=>e[0]===a&&e[1]===b)&&A===B&&B===C;
 assert.equal(m.relation(a,b,A,B,C),ok?1:-1);comparisons++;if(ok)accepted++;
}
let history=[],head=await genesis();
for(const n of [1,2,3,4,5,6,7,8,9]){const old=JSON.stringify(history);const v=await m.traverse(history,head,n,[21932,21932,21932]);assert.equal(JSON.stringify(history),old);assert.deepEqual(v.history.slice(0,history.length),history);assert.equal(v.state.reduce((s,x)=>s+x,0),66);history=v.history;head=v.head;}
assert.equal((await replay(history,head)).count,285);
for(const ids of [[1,1,2],[1,2,1],[2,1,1]])await assert.rejects(()=>m.traverse(history,head,1,ids));
await writeFile('soa-relational-report.json',JSON.stringify({comparisons,accepted,rejected:comparisons-accepted,transitions:285,module,head,authority:'NONE'},null,2),{flag:'wx'});
console.log('RELATIONAL: '+comparisons+' comparisons; '+accepted+' accepted; 285 transitions');
