import {readFile,writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
const bytes=await readFile(process.argv[2]);const {instance}=await WebAssembly.instantiate(bytes,{});const x=instance.exports;
const expected=[21932,21933,21920,21948,21996,22188,22956,26028,38316];
const sha=async b=>Buffer.from(await crypto.subtle.digest('SHA-256',b)).toString('hex');
let rows=[];
for(let pass=0;pass<3;pass++){x.i13_run();const read=n=>{assert.equal(x['i13.kind.'+n].value,0);assert.equal(x['i13.state.'+n].value,1);return x['i13.global.'+n].value;};
rows=expected.map((g,i)=>{assert.equal(read('G'+i),g);assert.equal(read('S'+i),i===0?8:7);return {id:i,genome:g,score:read('S'+i)};});assert.equal(read('WINNER'),0);assert.equal(read('GENERATE_OK'),1);x.i13_reset();}
const previous=JSON.parse(await readFile('soa-eternal-state.json','utf8'));assert.equal(previous.incumbent,8);
const receipt={domain:'SOA-I13-011',prior:previous.anchor,module:await sha(bytes),rows,winner:0,incumbent:8,decision:'HOLD_NO_IMPROVEMENT',authority:'NONE'};
receipt.digest=await sha(new TextEncoder().encode(JSON.stringify(receipt)));await writeFile('soa-generative-receipt.json',JSON.stringify(receipt,null,2),{flag:'wx'});
console.log('GENERATIVE: 9 genomes; 72 classifications per matrix; 54 genome/score assertions; incumbent preserved');
