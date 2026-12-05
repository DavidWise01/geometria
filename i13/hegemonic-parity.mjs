import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,mkdtemp,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {embassy,hex} from '../soa-string11m-native-embassy.mjs';
import {reconstruct,message,receipt,verify,retain} from '../soa-string11m-hegemonic.mjs';
const bytes=await readFile(process.argv[2]),module=hex(await crypto.subtle.digest('SHA-256',bytes));
const native=JSON.parse(await readFile('soa-native-embassy-report.json'));assert.equal(native.module,module);assert.equal(native.comparisons,166);
const old=JSON.parse(await readFile('soa-embassy-witness-report.json')),keys=old.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex'))),p=old.records[0].proposal;
const root=await mkdtemp(join(tmpdir(),'soa040-')),dir=join(root,'registry'),out=join(root,'receipt');
try{
 await mkdir(dir);await mkdir(out);
 const m=await embassy(dir,keys,p.capsule,p.checkpoint,p.frontier,bytes,module);
 let v=await m.consume(0,m.seed,old.records[0]);const prior=await readFile(join(dir,'0001.json'));
 v=await m.consume(1,v.head,old.records[1]);assert.equal(v.head,old.head);
 const challenge=old.records[1].proposal.challenge,args=[dir,keys,bytes,module,p.capsule,p.checkpoint,p.frontier,2,v.head,challenge];
 const proposal=await reconstruct(...args),pair=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']),key=new Uint8Array(await crypto.subtle.exportKey('raw',pair.publicKey));
 const sig=await crypto.subtle.sign('Ed25519',pair.privateKey,message(proposal)),record=await receipt(proposal,key,sig);
 const result=await retain(out,proposal,record,key,record.digest),frozen=await readFile(join(out,'execution.json'));
 let rejected=0;async function deny(fn){await assert.rejects(fn);rejected++;}
 for(const field of ['module','enrollment','challenge','successor','prior','recordBytes','checkpoint','capsule']){const bad={...proposal,[field]:'0'.repeat(64)};await deny(()=>verify(bad,record,key,record.digest));}
 await deny(()=>verify(proposal,{...record,signature:'0'.repeat(128)},key,record.digest));
 await deny(()=>verify(proposal,record,new Uint8Array(32),record.digest));
 await deny(()=>retain(out,proposal,record,key,record.digest));
 await deny(()=>reconstruct(...args.slice(0,-1),old.records[0].proposal.challenge));
 assert.deepEqual(await readFile(join(out,'execution.json')),frozen);assert.deepEqual(await readFile(join(dir,'0001.json')),prior);
 assert.deepEqual(await reconstruct(...args),proposal);
 await writeFile('soa-hegemonic-receipt.json',frozen,{flag:'wx'});
 await writeFile('soa-hegemonic-report.json',JSON.stringify({...result,module,index:2,rejected,priorPreserved:true,receiptPreserved:true,fixtureSigner:true},null,2),{flag:'wx'});
 console.log('HEGEMONIC: signed native execution receipt; '+rejected+' rejections; original ancestry preserved');
}finally{await rm(root,{recursive:true,force:true});}
