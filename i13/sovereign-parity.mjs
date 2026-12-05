import {readFile,writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {enrollment,proposal,reconcile,msg} from '../soa-i13-sovereign.mjs';
const e=await readFile(process.argv[2]),g=await readFile(process.argv[3]),zero='0'.repeat(64);
const pairs=await Promise.all(Array.from({length:3},()=>crypto.subtle.generateKey('Ed25519',true,['sign','verify'])));
const keys=await Promise.all(pairs.map(async p=>new Uint8Array(await crypto.subtle.exportKey('raw',p.publicKey))));
const en=await enrollment(keys),p=await proposal(e,g,7,zero,en);
const sign=async p=>Promise.all(pairs.map(async(k,i)=>new Uint8Array(await crypto.subtle.sign('Ed25519',k.privateKey,msg(p,i)))));
const sig=await sign(p),run=(p,s= sig,k=keys,prior=zero,inc=7)=>reconcile(e,g,p,k,s,en,prior,inc);
const record=await run(p);assert.equal(record.proposal.candidate,8);assert.equal(record.authority,'NONE');
for(const field of Object.keys(p)){const bad={...p,[field]:'bad'};await assert.rejects(()=>run(bad));}
await assert.rejects(()=>run(p,[sig[1],sig[0],sig[2]]));
await assert.rejects(()=>run(p,sig.slice(0,2)));
await assert.rejects(()=>run(p,sig,[keys[0],keys[0],keys[2]]));
await assert.rejects(()=>run(p,sig,keys,record.digest));
const equal=await proposal(e,g,8,record.digest,en);const es=await sign(equal);await assert.rejects(()=>run(equal,es,keys,record.digest,8));
await writeFile('soa-sovereign-receipt.json',JSON.stringify(record,null,2),{flag:'wx'});
console.log('SOVEREIGN: signed S7 to S8; 15 adversarial rejections; no mutation authority');
