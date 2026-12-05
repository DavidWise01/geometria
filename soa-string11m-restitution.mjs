import {open,readdir} from 'node:fs/promises';
import {join} from 'node:path';
import {inspect} from './soa-string11m-diodic-receipt.mjs';
import {hash,hex} from './soa-string11m-native-embassy.mjs';
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b),enc=new TextEncoder();
async function snapshot(dir,name){
 const names=await readdir(dir);if(names.length===0)return {present:false,bytes:0,sha256:null};
 if(names.length!==1||names[0]!==name)throw Error('inventory');
 const f=await open(join(dir,name),'r');try{const b=Buffer.alloc(16385);let n=0;while(n<b.length){const z=await f.read(b,n,b.length-n,n);if(!z.bytesRead)break;n+=z.bytesRead;}if(n>16384)throw Error('size');return {present:true,bytes:n,sha256:hex(await crypto.subtle.digest('SHA-256',b.subarray(0,n)))};}finally{await f.close();}
}
export async function observe(f,bytes,registry,out){
 const before=[await snapshot(registry,'0001.json'),await snapshot(out,'execution.json')];
 const classification=await inspect(f,bytes,registry,out);
 const after=[await snapshot(registry,'0001.json'),await snapshot(out,'execution.json')];
 if(!eq(before,after))throw Error('observation changed');
 return {domain:'STRING-11M-042',module:f.module,capsule:f.capsule,checkpoint:f.checkpoint,challenge:f.challenge,expectedHead:f.head,expectedReceipt:f.anchor,classification,registry:before[0],receipt:before[1],historicalRepair:false,reexecution:false,independentCustody:'HOLD',authority:'NONE'};
}
export const message=p=>enc.encode(JSON.stringify(['STRING-11M-042-OBSERVATION',p]));
export async function signRecord(p,key,sig){const body={proposal:p,key:hex(key),signature:hex(sig)};return {...body,digest:await hash(body)};}
export async function verifyObservation(p,r,key,anchor){
 if(!(key instanceof Uint8Array)||key.length!==32||r.key!==hex(key)||r.digest!==anchor||!eq(p,r.proposal)||typeof r.signature!=='string'||!/^[a-f0-9]{128}$/.test(r.signature))throw Error('observation anchor');
 const k=await crypto.subtle.importKey('raw',key,{name:'Ed25519'},false,['verify']),sig=Buffer.from(r.signature,'hex');
 if(!await crypto.subtle.verify('Ed25519',k,sig,message(p))||!eq(r,await signRecord(p,key,sig)))throw Error('signature');
 return r.digest;
}
export async function retainObservation(dir,p,r,key,anchor){
 await verifyObservation(p,r,key,anchor);
 const f=await open(join(dir,'observation.json'),'wx');try{await f.writeFile(JSON.stringify(r));await f.sync();}finally{await f.close();}
 const d=await open(dir,'r');try{await d.sync();}finally{await d.close();}
 const h=await open(join(dir,'observation.json'),'r');try{const raw=await h.readFile('utf8');if(raw!==JSON.stringify(r))throw Error('readback');return verifyObservation(p,JSON.parse(raw),key,anchor);}finally{await h.close();}
}
