import assert from 'node:assert/strict';
import {readFile,writeFile,mkdir,mkdtemp,rm,readdir} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {fork} from 'node:child_process';
import {embassy,hex} from '../soa-string11m-native-embassy.mjs';
import {reconstruct,message,receipt,retain} from '../soa-string11m-hegemonic.mjs';
import {observe,message as observationMessage,signRecord,verifyObservation,retainObservation} from '../soa-string11m-restitution.mjs';
const path=resolve(process.argv[2]),bytes=await readFile(path),module=hex(await crypto.subtle.digest('SHA-256',bytes)),old=JSON.parse(await readFile('soa-embassy-witness-report.json')),record=old.records[0],p=record.proposal,keys=old.keys.map(k=>Uint8Array.from(Buffer.from(k,'hex')));
const root=await mkdtemp(join(tmpdir(),'soa042-')),children=new Set(),fixture=join(root,'fixture.json');
function launch(registry,out,mode){const c=fork(new URL('./diodic-receipt-worker.mjs',import.meta.url),[fixture,registry,out,mode],{stdio:['ignore','inherit','inherit','ipc']});children.add(c);let ready,result;const boundary=new Promise(r=>ready=r);c.on('message',m=>{if(typeof m==='string')ready(m);else result=m;});const done=new Promise((r,j)=>{c.on('error',j);c.on('exit',(code,signal)=>{children.delete(c);r({code,signal,result});});});return {c,boundary,done};}
const timeout=setTimeout(()=>{for(const c of children)c.kill('SIGKILL');process.exit(1)},180000);
try{
 const ref=join(root,'ref'),refOut=join(root,'refOut');await mkdir(ref);await mkdir(refOut);
 const m=await embassy(ref,keys,p.capsule,p.checkpoint,p.frontier,bytes,module),v=await m.consume(0,m.seed,record);
 const proposal=await reconstruct(ref,keys,bytes,module,p.capsule,p.checkpoint,p.frontier,1,v.head,p.challenge);
 const pair=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']),key=new Uint8Array(await crypto.subtle.exportKey('raw',pair.publicKey)),signed=await receipt(proposal,key,await crypto.subtle.sign('Ed25519',pair.privateKey,message(proposal)));
 await retain(refOut,proposal,signed,key,signed.digest);
 const registryRaw=await readFile(join(ref,'0001.json')),receiptRaw=await readFile(join(refOut,'execution.json'));
 await writeFile(fixture,JSON.stringify({path,module,keys:old.keys,capsule:p.capsule,checkpoint:p.checkpoint,frontier:p.frontier,record,head:v.head,challenge:p.challenge,signer:hex(key),anchor:signed.digest,receipt:signed}),{flag:'wx'});
 const f=JSON.parse(await readFile(fixture)),observer=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']),observerKey=new Uint8Array(await crypto.subtle.exportKey('raw',observer.publicKey));
 let rejected=0;const observations=[];
 const stages=['before-consume','consumed','receipt-created','receipt-partial','receipt-written','receipt-file-synced','receipt-directory-synced'];
 const expected=['UNCONSUMED','CONSUMED_WITHOUT_RECEIPT','RECEIPT_FRAGMENT_HOLD','RECEIPT_FRAGMENT_HOLD','READABLE_SIGNED_RECEIPT','READABLE_SIGNED_RECEIPT','READABLE_SIGNED_RECEIPT'],results=[];
 for(let i=0;i<stages.length;i++){
 const registry=join(root,'r'+i),out=join(root,'o'+i);await mkdir(registry);await mkdir(out);
 const k=launch(registry,out,stages[i]);await Promise.race([k.boundary,k.done.then(()=>{throw Error('early exit '+stages[i]);})]);k.c.kill('SIGKILL');assert.equal((await k.done).signal,'SIGKILL');
 assert.deepEqual(await readdir(registry),i===0?[]:['0001.json']);if(i>0)assert.deepEqual(await readFile(join(registry,'0001.json')),registryRaw);
 assert.deepEqual(await readdir(out),i<2?[]:['execution.json']);const raw=i<2?Buffer.alloc(0):await readFile(join(out,'execution.json'));
 if(i===2)assert.equal(raw.length,0);if(i===3){assert(raw.length>0&&raw.length<receiptRaw.length);assert.deepEqual(raw,receiptRaw.subarray(0,raw.length));}if(i>=4)assert.deepEqual(raw,receiptRaw);
 const check=await launch(registry,out,'inspect').done;assert.equal(check.code,0);assert.equal(check.result.result,expected[i]);
 if(i>0){const retry=await launch(registry,out,'retry').done;assert.equal(retry.code,2);assert.deepEqual(await readFile(join(registry,'0001.json')),registryRaw);if(i>=2)assert.deepEqual(await readFile(join(out,'execution.json')),raw);else assert.deepEqual(await readdir(out),[]);}
 const witness=await observe(f,bytes,registry,out);assert.equal(witness.classification,expected[i]);
 const signedObservation=await signRecord(witness,observerKey,await crypto.subtle.sign('Ed25519',observer.privateKey,observationMessage(witness)));
 const dest=join(root,'w'+i);await mkdir(dest);await retainObservation(dest,witness,signedObservation,observerKey,signedObservation.digest);
 for(const bad of [{...witness,historicalRepair:true},{...witness,classification:'RESTORED'},{...witness,receipt:{...witness.receipt,sha256:'0'.repeat(64)}}]){await assert.rejects(()=>verifyObservation(bad,signedObservation,observerKey,signedObservation.digest));rejected++;}
 await assert.rejects(()=>retainObservation(dest,witness,signedObservation,observerKey,signedObservation.digest));rejected++;
 assert.deepEqual(await observe(f,bytes,registry,out),witness);
 observations.push(signedObservation);
 results.push({stage:stages[i],classification:expected[i],registryConsumed:i>0,receiptBytes:raw.length,receiptFileSyncCompleted:i>=5,receiptDirectorySyncCompleted:i>=6,retry:i>0?'DENIED':'UNTESTED',independentCustody:'HOLD'});
 }
 await writeFile('soa-restitution-report.json',JSON.stringify({domain:'STRING-11M-042',module,observations,observationRejections:rejected,interruptions:7,readbacks:7,retryRejections:6,registryByteParity:true,receiptByteParity:true,results,independentCustody:'HOLD',authority:'NONE'},null,2),{flag:'wx'});
 console.log('RESTITUTION: seven signed observations; 28 observation rejections; no historical repair');
}finally{clearTimeout(timeout);for(const c of children)c.kill('SIGKILL');await rm(root,{recursive:true,force:true});}
