import {readFile,writeFile,mkdtemp,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import assert from 'node:assert/strict';
import {observe,verify,training,evaluation} from '../soa-i13-evolve.mjs';
const bytes=await readFile(process.argv[2]),zero='0'.repeat(64);
assert.equal(new Set([...training,...evaluation].map(x=>JSON.stringify(x.slice(0,3)))).size,21);
const r=await observe(bytes);assert.deepEqual(r.train,[100,399,198,197,496,295,294,693,892]);assert.deepEqual(r.held,[0,599,398,197,596,395,194,993,1192]);assert.equal(r.winner,8);
const d=await mkdtemp(join(tmpdir(),'soa008-'));
try{const p=join(d,'receipt.json');await writeFile(p,JSON.stringify(r),{flag:'wx'});const q=JSON.parse(await readFile(p,'utf8'));assert(await verify(bytes,q,r.digest,zero));for(const field of Object.keys(r)){const bad=structuredClone(q);bad[field]='bad';assert.equal(await verify(bytes,bad,r.digest,zero),false);}
const successor=await observe(bytes,r.digest);assert(await verify(bytes,successor,successor.digest,r.digest));assert.equal(await verify(bytes,successor,successor.digest,zero),false);await writeFile('soa-evolution-receipt.json',JSON.stringify(r,null,2),{flag:'wx'});
console.log('EVOLUTION: 81 selection + 108 evaluation classifications; receipt reload and succession PASS');
}finally{await rm(d,{recursive:true,force:true})}
