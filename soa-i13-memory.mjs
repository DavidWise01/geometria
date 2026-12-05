// SOA-I13-005: canonical observation ledger, not authorization.
import {cortex} from './soa-i13-cortex.mjs';
import {invocation} from './soa-i13-invoke.mjs';
export const LIMIT=1024;
const ZERO='0'.repeat(64);
const enc=new TextEncoder();
const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',b)),x=>x.toString(16).padStart(2,'0')).join('');
const canonical=r=>JSON.stringify(['SOA-I13-005',r.n,r.prior,r.module,r.input,r.trit]);
const exact=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export async function remembering(bytes){
 const stable=new Uint8Array(bytes instanceof ArrayBuffer?bytes:Uint8Array.from(bytes));
 const module=await sha(stable),run=await cortex(stable);
 async function verify(records,anchor){
   if(!Array.isArray(records)||records.length>LIMIT||!(/^[a-f0-9]{64}$/).test(anchor))throw Error('invalid ledger');
   let head=ZERO;
   for(let i=0;i<records.length;i++){
     const r=records[i];invocation('',r.input);
     const candidate={n:i+1,prior:head,module,input:r.input.slice(),trit:run(r.input)};
     candidate.digest=await sha(enc.encode(canonical(candidate)));
     if(!exact(candidate,r))throw Error('receipt mismatch at '+(i+1));
     head=candidate.digest;
   }
   if(head!==anchor)throw Error('frontier mismatch');
   return head;
 }
 async function append(records,anchor,input){
   const frozen=JSON.parse(JSON.stringify(records));const values=input.slice();
   invocation('',values);await verify(frozen,anchor);
   if(frozen.length===LIMIT)throw Error('capacity');
   const r={n:frozen.length+1,prior:anchor,module,input:values,trit:run(values)};
   r.digest=await sha(enc.encode(canonical(r)));
   return {records:[...frozen,r],anchor:r.digest};
 }
 return {module,verify,append};
}
export const genesis=ZERO;
