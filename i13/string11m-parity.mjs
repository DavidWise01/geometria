import assert from 'node:assert/strict';
import {architecture,parse,operators,interact} from '../soa-string11m.mjs';
const a=parse(architecture);assert.equal(a.nodes.length,11);assert.equal(a.edges.length,10);assert.equal(a.boundaries.length,13);
let count=0;for(const op of operators)for(let x=0;x<=16;x++)for(let y=0;y<=16;y++){const s=Array(11).fill(0);s[0]=x;s[1]=y;const v=interact(s,op,1,2);assert.equal(v.reduce((a,b)=>a+b,0),x+y);count++;}
for(const bad of [architecture.slice(0,-1),architecture.replace('11','12'),architecture.replace('[4]','(4)'),architecture+'x'])assert.throws(()=>parse(bad));
console.log('STRING11M: '+count+' conservation comparisons; four malformed architectures rejected');
