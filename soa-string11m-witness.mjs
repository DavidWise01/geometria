import {genesis} from './soa-string11m-temporal.mjs';
import {akasha} from './soa-string11m-akasha.mjs';
const enc=new TextEncoder(),eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const hex=b=>Array.from(new Uint8Array(b),x=>x.toString(16).padStart(2,'0')).join('');
const sha=async b=>hex(await crypto.subtle.digest('SHA-256',b));
const hash=async v=>sha(enc.encode(JSON.stringify(v)));
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const stages=['before-create','created','partial','written','file-synced','directory-synced'];
export async function prepareWitness(bytes,module,report,reportAnchor){
 if(!valid(module)||await sha(bytes)!==module||!valid(reportAnchor)||await hash(report)!==reportAnchor)throw Error('anchor');
 const m=await akasha(bytes,module,[],await genesis());
 const v=await m.extend([],m.seed,2,[21932,21932,21932]);
 const block={domain:'STRING-11M-030',block:1,prior:m.seed,frontier:v.frontier,temporal:v.head,n:2,identities:[21932,21932,21932],records:v.records,authority:'NONE'};
 const length=enc.encode(JSON.stringify(block)).length;
 const results=stages.map((stage,i)=>({stage,bytes:i<2?0:i===2?Math.floor(length/2):length,oldFrontier:i===0?'PASS':'HOLD',proposedFrontier:i>=3?'PASS':'HOLD',fileSyncCompleted:i>=4,directorySyncCompleted:i>=5,staleRetry:i===0?'UNTESTED':'DENIED',finality:'HOLD',authority:'NONE'}));
 const expected={domain:'STRING-11M-032',module,referenceBytes:length,frontier:v.frontier,interruptions:6,readbacks:12,staleRetries:5,results,independentCustody:'HOLD',authority:'NONE'};
 if(!eq(report,expected))throw Error('observation matrix');
 return {domain:'STRING-11M-033',ancestor:21932,module,prior:m.seed,frontier:v.frontier,temporal:v.head,report:reportAnchor,block:await hash(block),authority:'NONE'};
}
export const message=p=>enc.encode(JSON.stringify(['STRING-11M-033-WITNESS',p]));
export async function checkpoint(proposal,key,signature){
 const b={proposal,key:hex(key),signature:hex(signature),custody:'UNPROVEN',authority:'NONE'};
 return {...b,digest:await hash(b)};
}
export async function verifyWitness(proposal,record,key,anchor){
 if(!(key instanceof Uint8Array)||key.length!==32||!valid(anchor)||record.digest!==anchor||record.key!==hex(key)||!eq(record.proposal,proposal)||typeof record.signature!=='string'||!/^[a-f0-9]{128}$/.test(record.signature))throw Error('checkpoint');
 const sig=Uint8Array.from(record.signature.match(/../g),v=>parseInt(v,16));
 const k=await crypto.subtle.importKey('raw',key,{name:'Ed25519'},false,['verify']);
 if(!await crypto.subtle.verify('Ed25519',k,sig,message(proposal)))throw Error('signature');
 if(!eq(record,await checkpoint(proposal,key,sig)))throw Error('exact checkpoint');
 return {checkpoint:anchor,frontier:proposal.frontier,cryptographicConsistency:'PASS',independentCustody:'HOLD',authority:'NONE'};
}
export {hash};
