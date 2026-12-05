import assert from 'node:assert/strict';
import {readFile,writeFile,mkdtemp,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {execFileSync} from 'node:child_process';
import {embassy,message,hash,hex} from '../soa-string11m-embassy-registry.mjs';
const anchor=JSON.parse(await readFile('soa-sovereign-witness-anchor.json'));
const output=execFileSync('python',['i13/sovereign-capsule.py','soa-sovereign-witness.zip','soa-sovereign-witness-anchor.json'],{encoding:'utf8',timeout:120000});
const replay=JSON.parse(output.trim().split('\n').at(-1));assert.equal(replay.cryptographicConsistency,'PASS');
const pairs=await Promise.all(Array.from({length:3},()=>crypto.subtle.generateKey('Ed25519',true,['sign','verify'])));
const keys=await Promise.all(pairs.map(async k=>new Uint8Array(await crypto.subtle.exportKey('raw',k.publicKey))));
const dir=await mkdtemp(join(tmpdir(),'soa038-'));
try{
 const args=[dir,keys,anchor.sha256,replay.originalCheckpoint,replay.original033Frontier],m=await embassy(...args);
 async function sign(ch){const p=m.prepare(ch),signatures=await Promise.all(pairs.map(async(k,i)=>hex(await crypto.subtle.sign('Ed25519',k.privateKey,message(p,i)))));const body={proposal:p,keys:keys.map(hex),signatures,custody:'UNPROVEN',authority:'NONE'};return {...body,digest:await hash(body)};}
 const one=await sign(await hash(['challenge',1])),two=await sign(await hash(['challenge',2]));
 let v=await m.consume(0,m.seed,one);const original=await readFile(join(dir,'0001.json'));v=await m.consume(1,v.head,two);assert.equal(v.count,2);
 const reopened=await embassy(...args);assert.deepEqual(await reopened.verify(2,v.head),v);
 let rejected=0;async function deny(fn){await assert.rejects(fn);rejected++;}
 await deny(()=>reopened.consume(2,v.head,one));await deny(()=>reopened.consume(1,m.seed,two));await deny(()=>reopened.verify(2,'0'.repeat(64)));await deny(()=>embassy(dir,[keys[0],keys[0],keys[2]],...args.slice(2)));
 const three=await sign(await hash(['challenge',3]));
 for(const mutate of [x=>x.signatures.reverse(),x=>x.signatures.pop(),x=>x.proposal.capsule='0'.repeat(64),x=>x.proposal.checkpoint='0'.repeat(64),x=>x.proposal.frontier='0'.repeat(64),x=>x.proposal.polarity[0]=1,x=>x.custody='PROVEN',x=>x.keys.reverse()]){const bad=structuredClone(three);mutate(bad);await deny(()=>reopened.consume(2,v.head,bad));}
 assert.deepEqual(await readFile(join(dir,'0001.json')),original);
 await writeFile('soa-embassy-witness-report.json',JSON.stringify({domain:'STRING-11M-038',capsule:anchor.sha256,checkpoint:replay.originalCheckpoint,enrollment:m.en,head:v.head,accepted:2,rejected,keys:keys.map(hex),records:[one,two],independentCustody:'HOLD',authority:'NONE'},null,2),{flag:'wx'});
 console.log('EMBASSY: three role-specific signatures, two durable challenges, '+rejected+' rejections');
}finally{await rm(dir,{recursive:true,force:true});}
