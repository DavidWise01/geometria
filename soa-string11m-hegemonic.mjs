import {open} from 'node:fs/promises';
import {join} from 'node:path';
import {embassy,hash,hex} from './soa-string11m-native-embassy.mjs';
const enc=new TextEncoder(),eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
export const message=p=>enc.encode(JSON.stringify(['STRING-11M-040-EXECUTION',p]));
export async function reconstruct(dir,keys,bytes,module,capsule,checkpoint,frontier,count,head,challenge){
 const m=await embassy(dir,keys,capsule,checkpoint,frontier,bytes,module);
 const v=await m.verify(count,head);
 if(count<1||!valid(challenge)||v.used.at(-1)!==challenge)throw Error('consumed successor');
 const f=await open(join(dir,String(count).padStart(4,'0')+'.json'),'r');
 let raw;try{const b=Buffer.alloc(16385);let n=0;while(n<b.length){const x=await f.read(b,n,b.length-n,n);if(!x.bytesRead)break;n+=x.bytesRead;}if(n>16384)throw Error('size');raw=b.subarray(0,n);}finally{await f.close();}
 const record=JSON.parse(raw.toString('utf8'));
 if(record.digest!==head||record.record.proposal.challenge!==challenge||JSON.stringify(record)!==raw.toString('utf8'))throw Error('successor readback');
 const {digest,...body}=record;if(await hash(body)!==head)throw Error('successor digest');
 await m.verify(count,head);
 return {domain:'STRING-11M-040',module,capsule,checkpoint,frontier,enrollment:m.en,challenge,index:count,prior:record.prior,successor:head,recordBytes:hex(await crypto.subtle.digest('SHA-256',raw)),admission:'PASS',custody:'UNPROVEN',authority:'NONE'};
}
export async function receipt(p,key,sig){
 const body={proposal:p,key:hex(key),signature:hex(sig)};
 return {...body,digest:await hash(body)};
}
export async function verify(p,record,key,anchor){
 if(!(key instanceof Uint8Array)||key.length!==32||!valid(anchor)||record.digest!==anchor||!eq(record.proposal,p)||record.key!==hex(key)||typeof record.signature!=='string'||!/^[a-f0-9]{128}$/.test(record.signature))throw Error('receipt');
 const sig=Buffer.from(record.signature,'hex'),k=await crypto.subtle.importKey('raw',key,{name:'Ed25519'},false,['verify']);
 if(!await crypto.subtle.verify('Ed25519',k,sig,message(p))||!eq(record,await receipt(p,key,sig)))throw Error('signature or digest');
 return {digest:anchor,successor:p.successor,cryptographicConsistency:'PASS',independentCustody:'HOLD',authority:'NONE'};
}
export async function retain(dir,p,record,key,anchor){
 await verify(p,record,key,anchor);
 const f=await open(join(dir,'execution.json'),'wx');try{await f.writeFile(JSON.stringify(record));await f.sync();}finally{await f.close();}
 const d=await open(dir,'r');try{await d.sync();}finally{await d.close();}
 const r=await open(join(dir,'execution.json'),'r');try{const raw=await r.readFile('utf8');if(raw!==JSON.stringify(record))throw Error('readback');return verify(p,JSON.parse(raw),key,anchor);}finally{await r.close();}
}
