// SOA-I13-010: native persistent strategy succession, not mutation authority.
import {open,readdir,mkdir} from 'node:fs/promises';
import {join} from 'node:path';
import {reconcile} from './soa-i13-sovereign.mjs';
const ZERO='0'.repeat(64),LIMIT=1024,MAX=16384;
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const sha=async x=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(JSON.stringify(x)))),b=>b.toString(16).padStart(2,'0')).join('');
const unhex=(s,n)=>{if(typeof s!=='string'||s.length!==2*n||!/^[a-f0-9]+$/.test(s))throw Error('hex');return Uint8Array.from(s.match(/../g),x=>parseInt(x,16));};
const name=n=>String(n).padStart(4,'0')+'.json';
async function read(p){const f=await open(p,'r');try{const b=Buffer.alloc(MAX+1);const {bytesRead}=await f.read(b,0,b.length,0);if(bytesRead>MAX)throw Error('size');return JSON.parse(b.subarray(0,bytesRead).toString('utf8'));}finally{await f.close();}}
async function syncDir(p){const f=await open(p,'r');try{await f.sync();}finally{await f.close();}}
export async function eternal(dir,evolve,gate,en,initial){
 if(!valid(en)||!Number.isInteger(initial)||initial<0||initial>8)throw Error('genesis');
 const genesis=await sha(['SOA-I13-010',en,initial,ZERO]);
 async function verify(count,anchor){
  if(!Number.isInteger(count)||count<0||count>LIMIT||!valid(anchor))throw Error('frontier');
  const names=(await readdir(dir)).sort();
  if(names.length!==count||names.some((n,i)=>n!==name(i+1)))throw Error('inventory');
  let head=genesis,incumbent=initial,prior=ZERO;
  for(let i=1;i<=count;i++){
   const stored=await read(join(dir,name(i))),r=stored.record;
   const actual=await reconcile(evolve,gate,r.proposal,r.keys.map(s=>unhex(s,32)),r.signatures.map(s=>unhex(s,64)),en,prior,incumbent);
   if(JSON.stringify(actual)!==JSON.stringify(r))throw Error('signed record mismatch');
   const link={domain:'SOA-I13-010',n:i,prior:head,en,record:actual};
   link.digest=await sha(link);
   if(JSON.stringify(link)!==JSON.stringify(stored))throw Error('link mismatch');
   head=link.digest;prior=actual.digest;incumbent=actual.proposal.candidate;
  }
  if(head!==anchor)throw Error('anchor mismatch');
  return {count,anchor,incumbent,prior,authority:'NONE'};
 }
 async function consume(count,anchor,record){
  const state=await verify(count,anchor);
  if(count>=LIMIT)throw Error('capacity');
  const actual=await reconcile(evolve,gate,record.proposal,record.keys.map(s=>unhex(s,32)),record.signatures.map(s=>unhex(s,64)),en,state.prior,state.incumbent);
  if(JSON.stringify(actual)!==JSON.stringify(record))throw Error('record mismatch');
  const link={domain:'SOA-I13-010',n:count+1,prior:anchor,en,record:actual};link.digest=await sha(link);
  const raw=JSON.stringify(link);if(Buffer.byteLength(raw)>MAX)throw Error('size');
  const f=await open(join(dir,name(count+1)),'wx');try{await f.writeFile(raw);await f.sync();}finally{await f.close();}
  await syncDir(dir);
  return verify(count+1,link.digest);
 }
 return {genesis,verify,consume};
}
