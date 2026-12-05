// SOA-I13-018: single-transition persistent contextual fixture.
import {open,readdir} from 'node:fs/promises';
import {join} from 'node:path';
import {prepare,reconcile} from './soa-i13-embassy.mjs';
const hash=async v=>Buffer.from(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(v)))).toString('hex');
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const decode=(s,n)=>{if(typeof s!=='string'||s.length!==n*2||!/^[a-f0-9]+$/.test(s))throw Error('hex');return Uint8Array.from(Buffer.from(s,'hex'));};
const MAX=16384;
async function read(p){const f=await open(p,'r');try{const b=Buffer.alloc(MAX+1);let n=0;while(n<b.length){const z=await f.read(b,n,b.length-n,n);if(!z.bytesRead)break;n+=z.bytesRead;}if(n>MAX)throw Error('size');return JSON.parse(b.subarray(0,n).toString('utf8'));}finally{await f.close();}}
async function syncdir(p){const f=await open(p,'r');try{await f.sync();}finally{await f.close();}}
export async function continuum(dir,modules,receipts,anchors){
 const [tb,hb,gb]=modules.map(b=>Uint8Array.from(b)),[t,h]=structuredClone(receipts),{training,heldout,enrollment,signed}=structuredClone(anchors);
 if(![training,heldout,enrollment,signed].every(valid))throw Error('anchors');
 const expected=await prepare(tb,hb,gb,t,h,training,heldout,enrollment);
 const genesis=await hash(['SOA-I13-018',21932,11,training,heldout,enrollment,signed]);
 async function authenticate(record){
  if(record.digest!==signed)throw Error('signed anchor');
  const actual=await reconcile(gb,expected,record.proposal,record.keys.map(k=>decode(k,32)),record.signatures.map(s=>decode(s,64)),enrollment);
  if(!eq(actual,record))throw Error('receipt mismatch');
  return actual;
 }
 async function verify(count,anchor){
  if(![0,1].includes(count)||!valid(anchor))throw Error('frontier');
  const names=await readdir(dir);
  if(!eq(names,count?['0001.json']:[]))throw Error('inventory');
  if(!count){if(anchor!==genesis)throw Error('genesis');return {count:0,anchor,incumbent:11,authority:'NONE'};}
  const stored=await read(join(dir,'0001.json')),record=await authenticate(stored.record);
  const link={domain:'SOA-I13-018',n:1,prior:genesis,ancestor:21932,enrollment,record};link.digest=await hash(link);
  if(!eq(link,stored)||link.digest!==anchor)throw Error('frontier mismatch');
  return {count:1,anchor,incumbent:22,authority:'NONE'};
 }
 async function consume(count,anchor,record){
  const state=await verify(count,anchor);
  if(state.count!==0||state.incumbent!==11)throw Error('consumed');
  const actual=await authenticate(structuredClone(record));
  const link={domain:'SOA-I13-018',n:1,prior:genesis,ancestor:21932,enrollment,record:actual};link.digest=await hash(link);
  const raw=JSON.stringify(link);if(Buffer.byteLength(raw)>MAX)throw Error('size');
  const f=await open(join(dir,'0001.json'),'wx');try{await f.writeFile(raw);await f.sync();}finally{await f.close();}
  await syncdir(dir);return verify(1,link.digest);
 }
 return {genesis,verify,consume};
}
