import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {nativeSun} from '../soa-string11m-native.mjs';
import {operators,interact} from '../soa-string11m.mjs';
import {genesis,replay} from '../soa-string11m-temporal.mjs';
const bytes=await readFile(process.argv[2]),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex'),m=await nativeSun(bytes,module);
let comparisons=0;
const values=[...Array.from({length:17},(_,i)=>i),511,512,513,1022,1023,1024];
for(let op=0;op<4;op++)for(const a of values)for(const b of values){const s=Array(11).fill(0);s[0]=a;s[1]=b;assert.deepEqual(m.pair(op,a,b),interact(s,operators[op],1,2).slice(0,2));comparisons++;}
for(const args of [[-1,0,0],[4,0,0],[0,-1,0],[0,0,1025],[0,1.5,0]])assert.throws(()=>m.pair(...args));
const g=await genesis(),v=await m.traverse([],g,9);assert.equal(v.history.length,81);assert.equal((await replay(v.history,v.head)).state.reduce((a,b)=>a+b,0),66);
await writeFile('soa-native-report.json',JSON.stringify({comparisons,transitions:81,rejections:5,module,head:v.head,authority:'NONE'},null,2),{flag:'wx'});
console.log('NATIVE SUN: '+comparisons+' pair comparisons; 81 transitions; five input rejections');
