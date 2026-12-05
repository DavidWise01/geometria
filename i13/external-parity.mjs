import {readFile,writeFile,mkdtemp,rm,mkdir} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import assert from 'node:assert/strict';
import {prepareCheckpoint,verifyCheckpoint,fixtureCheckpoint,message} from '../soa-i13-external.mjs';
const modules=await Promise.all(process.argv.slice(2).map(p=>readFile(p)));
const evidence=await Promise.all(['soa-environment-receipt.json','soa-adaptive-receipt.json','soa-embassy-receipt.json','soa-continuum-link.json','soa-archive-receipt.json'].map(async p=>JSON.parse(await readFile(p,'utf8'))));
const [t,h,s,l,a]=evidence,anchors={training:t.digest,heldout:h.digest,signed:s.digest,frontier:l.digest,process:a.digest,en:s.proposal.en};
const proposal=await prepareCheckpoint(modules,evidence,anchors);
const pair=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']);
const key=new Uint8Array(await crypto.subtle.exportKey('raw',pair.publicKey));
assert(!s.keys.includes(Buffer.from(key).toString('hex')));
const sig=new Uint8Array(await crypto.subtle.sign('Ed25519',pair.privateKey,message(proposal)));
const checkpoint=await fixtureCheckpoint(proposal,key,sig);
const root=await mkdtemp(join(tmpdir(),'soa020-'));
try{
 const external=join(root,'external');await mkdir(external);
 const path=join(external,'checkpoint.json');await writeFile(path,JSON.stringify(checkpoint),{flag:'wx'});
 const retained=JSON.parse(await readFile(path,'utf8'));
 const result=await verifyCheckpoint(proposal,retained,key,checkpoint.digest);
 assert.equal(result.independentCustody,'HOLD');assert.equal(result.cryptographicConsistency,'PASS');
 let rejected=0;
 for(const field of Object.keys(proposal)){await assert.rejects(()=>verifyCheckpoint(proposal,{...retained,proposal:{...proposal,[field]:'bad'}},key,checkpoint.digest));rejected++;}
 await assert.rejects(()=>verifyCheckpoint(proposal,retained,new Uint8Array(32),checkpoint.digest));rejected++;
 await assert.rejects(()=>verifyCheckpoint(proposal,retained,key,'0'.repeat(64)));rejected++;
 await assert.rejects(()=>verifyCheckpoint(proposal,{...retained,signature:'0'.repeat(128)},key,checkpoint.digest));rejected++;
 await assert.rejects(()=>prepareCheckpoint(modules,[t,h,s,l,{...a,accepted:2}],anchors));rejected++;
 await assert.rejects(()=>prepareCheckpoint(modules,evidence,{...anchors,frontier:'0'.repeat(64)}));rejected++;
 await writeFile('soa-external-checkpoint.json',JSON.stringify(retained,null,2),{flag:'wx'});
 await writeFile('soa-external-result.json',JSON.stringify({...result,rejected},null,2),{flag:'wx'});
 console.log('EXTERNAL: signed checkpoint consistency PASS; '+rejected+' adverse rejections; independent custody HOLD');
}finally{await rm(root,{recursive:true,force:true});}
