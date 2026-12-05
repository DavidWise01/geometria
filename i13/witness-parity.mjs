import assert from 'node:assert/strict';
import {readFile,writeFile,mkdtemp,open,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {prepareWitness,verifyWitness,checkpoint,message,hash} from '../soa-string11m-witness.mjs';
const bytes=await readFile(process.argv[2]),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex');
const raw=await readFile('soa-sixfold-report.json'),report=JSON.parse(raw),anchor=await hash(report),p=await prepareWitness(bytes,module,report,anchor);
const pair=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']),key=new Uint8Array(await crypto.subtle.exportKey('raw',pair.publicKey)),sig=new Uint8Array(await crypto.subtle.sign('Ed25519',pair.privateKey,message(p))),record=await checkpoint(p,key,sig);
const dir=await mkdtemp(join(tmpdir(),'soa033-'));
try{
 const path=join(dir,'witness.json'),f=await open(path,'wx');try{await f.writeFile(JSON.stringify(record));await f.sync();}finally{await f.close();}
 const d=await open(dir,'r');try{await d.sync();}finally{await d.close();}
 const retained=JSON.parse(await readFile(path)),result=await verifyWitness(p,retained,key,record.digest);assert.equal(result.independentCustody,'HOLD');
 let rejected=0;
 for(const mutate of [r=>r.results.reverse(),r=>r.results[2].proposedFrontier='PASS',r=>r.results[3].fileSyncCompleted=true,r=>r.results[4].directorySyncCompleted=true,r=>r.frontier='0'.repeat(64),r=>r.interruptions=5,r=>r.independentCustody='PASS']){
 const bad=structuredClone(report);mutate(bad);await assert.rejects(async()=>prepareWitness(bytes,module,bad,await hash(bad)));rejected++;
 }
 for(const bad of [{...retained,signature:'0'.repeat(128)},{...retained,proposal:{...p,frontier:'0'.repeat(64)}},{...retained,custody:'PROVEN'}]){await assert.rejects(()=>verifyWitness(p,bad,key,record.digest));rejected++;}
 await assert.rejects(()=>verifyWitness(p,retained,new Uint8Array(32),record.digest));rejected++;
 await assert.rejects(()=>verifyWitness(p,retained,key,'0'.repeat(64)));rejected++;
 assert.deepEqual(await readFile('soa-sixfold-report.json'),raw);
 await writeFile('soa-witness-checkpoint.json',JSON.stringify(retained,null,2),{flag:'wx'});
 await writeFile('soa-witness-report.json',JSON.stringify({...result,observations:6,rejected,module},null,2),{flag:'wx'});
 console.log('WITNESS: signed sixfold checkpoint; '+rejected+' adverse rejections; custody HOLD');
}finally{await rm(dir,{recursive:true,force:true});}
