// SOA-I13-020: signed checkpoint reconciliation, not independent custody.
import {prepare,reconcile,enrollment} from './soa-i13-embassy.mjs';
const enc=new TextEncoder();
const hex=b=>Array.from(new Uint8Array(b),v=>v.toString(16).padStart(2,'0')).join('');
const sha=async b=>hex(await crypto.subtle.digest('SHA-256',b));
const hash=async x=>sha(enc.encode(JSON.stringify(x)));
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const decode=(s,n)=>{if(typeof s!=='string'||s.length!==2*n||!/^[a-f0-9]+$/.test(s))throw Error('hex');return Uint8Array.from(s.match(/../g),v=>parseInt(v,16));};
async function committed(r,expected){const {digest,...body}=r;if(!valid(expected)||digest!==expected||await hash(body)!==expected)throw Error('commitment');}
export const message=p=>enc.encode(JSON.stringify(['SOA-I13-020-CHECKPOINT',p]));
export async function prepareCheckpoint(modules,evidence,anchors){
 const [tb,hb,gb]=modules,[t,h,s,link,archive]=evidence;
 const {training,heldout,signed,frontier,process,en}=anchors;
 if(![training,heldout,signed,frontier,process,en].every(valid))throw Error('anchor');
 await committed(s,signed);await committed(link,frontier);await committed(archive,process);
 const p=await prepare(tb,hb,gb,t,h,training,heldout,en);
 const actual=await reconcile(gb,p,s.proposal,s.keys.map(k=>decode(k,32)),s.signatures.map(k=>decode(k,64)),en);
 if(!eq(actual,s))throw Error('signed receipt');
 const genesis=await hash(['SOA-I13-018',21932,11,training,heldout,en,signed]);
 const expectedLink={domain:'SOA-I13-018',n:1,prior:genesis,ancestor:21932,enrollment:en,record:actual};
 expectedLink.digest=await hash(expectedLink);
 if(!eq(link,expectedLink))throw Error('link');
 const expectedArchive={domain:'SOA-I13-019',prior:frontier,incumbent:22,competingProcesses:2,accepted:1,denied:1,restarted:true,staleRejected:true,wrongAnchorRejected:true,partialWriteRejected:true,partialGenesisRejected:true,fragmentPreserved:true,authority:'NONE'};
 expectedArchive.digest=await hash(expectedArchive);
 if(!eq(archive,expectedArchive))throw Error('archive report');
 return {domain:'SOA-I13-020',ancestor:21932,epoch:1,incumbent:22,enrollment:en,training,heldout,signed,frontier,process,authority:'NONE'};
}
export async function verifyCheckpoint(expected,checkpoint,expectedKey,expectedDigest){
 if(!(expectedKey instanceof Uint8Array)||expectedKey.length!==32||!valid(expectedDigest))throw Error('external anchor');
 if(!eq(checkpoint.proposal,expected)||checkpoint.key!==hex(expectedKey)||checkpoint.digest!==expectedDigest)throw Error('checkpoint mismatch');
 const sig=decode(checkpoint.signature,64);
 const key=await crypto.subtle.importKey('raw',expectedKey,{name:'Ed25519'},false,['verify']);
 if(!await crypto.subtle.verify('Ed25519',key,sig,message(expected)))throw Error('signature');
 const actual={proposal:expected,key:hex(expectedKey),signature:hex(sig),custody:'UNPROVEN',authority:'NONE'};
 actual.digest=await hash(actual);
 if(!eq(actual,checkpoint))throw Error('exact checkpoint');
 return {epoch:1,incumbent:22,checkpoint:actual.digest,cryptographicConsistency:'PASS',independentCustody:'HOLD',authority:'NONE'};
}
export async function fixtureCheckpoint(proposal,key,signature){
 const record={proposal,key:hex(key),signature:hex(signature),custody:'UNPROVEN',authority:'NONE'};
 record.digest=await hash(record);return record;
}
