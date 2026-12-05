import {open,readdir} from 'node:fs/promises';
import {join} from 'node:path';
const enc=new TextEncoder(),eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export const hex=b=>Buffer.from(b).toString('hex');
export const hash=async v=>hex(await crypto.subtle.digest('SHA-256',enc.encode(JSON.stringify(v))));
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const roles=['PAST_READS','PRESENT_EXECUTES','FUTURE_WRITES'];
export const message=(p,i)=>enc.encode(JSON.stringify(['STRING-11M-038-SIGN',roles[i],p]));
export async function embassy(dir,keys,capsule,checkpoint,frontier){
 if(!Array.isArray(keys)||keys.length!==3||Array.from(keys).some(k=>!(k instanceof Uint8Array)||k.length!==32)||new Set(keys.map(hex)).size!==3||![capsule,checkpoint,frontier].every(valid))throw Error('enrollment');
 const ks=keys.map(k=>Uint8Array.from(k)),en=await hash(['STRING-11M-038',roles,ks.map(hex)]),seed=await hash(['STRING-11M-038-REGISTRY',capsule,checkpoint,frontier,en]);
 const name=i=>String(i).padStart(4,'0')+'.json';
 function prepare(challenge){if(!valid(challenge))throw Error('challenge');return {domain:'STRING-11M-038',capsule,checkpoint,frontier,enrollment:en,challenge,polarity:[-1,1,-1],authority:'NONE'};}
 async function authenticate(record){
 const p=prepare(record.proposal.challenge);
 if(!eq(record.proposal,p)||!eq(record.keys,ks.map(hex))||!Array.isArray(record.signatures)||record.signatures.length!==3)throw Error('proposal');
 for(let i=0;i<3;i++){const s=record.signatures[i];if(typeof s!=='string'||!/^[a-f0-9]{128}$/.test(s))throw Error('signature');const k=await crypto.subtle.importKey('raw',ks[i],{name:'Ed25519'},false,['verify']);if(!await crypto.subtle.verify('Ed25519',k,Buffer.from(s,'hex'),message(p,i)))throw Error('signature');}
 const body={proposal:p,keys:ks.map(hex),signatures:record.signatures,custody:'UNPROVEN',authority:'NONE'};
 if(!eq(record,{...body,digest:await hash(body)}))throw Error('record');
 }
 async function verify(count,expected){
 if(!Number.isInteger(count)||count<0||count>1024||!eq((await readdir(dir)).sort(),Array.from({length:count},(_,i)=>name(i+1))))throw Error('inventory');
 let head=seed;const used=new Set();
 for(let i=1;i<=count;i++){const f=await open(join(dir,name(i)),'r');let raw;try{const b=Buffer.alloc(16385);let n=0;while(n<b.length){const v=await f.read(b,n,b.length-n,n);if(!v.bytesRead)break;n+=v.bytesRead;}if(n>16384)throw Error('size');raw=b.subarray(0,n).toString('utf8');}finally{await f.close();}
 const v=JSON.parse(raw);if(JSON.stringify(v)!==raw)throw Error('canonical');await authenticate(v.record);const ch=v.record.proposal.challenge;if(used.has(ch))throw Error('replay');const body={domain:'STRING-11M-038-REGISTRY',index:i,prior:head,record:v.record};if(!eq(v,{...body,digest:await hash(body)}))throw Error('ancestry');used.add(ch);head=v.digest;}
 if(head!==expected)throw Error('frontier');return {count,head,used:[...used],independentCustody:'HOLD',authority:'NONE'};
 }
 async function consume(count,expected,record){const frozen=structuredClone(record),v=await verify(count,expected);if(count>=1024||v.used.includes(frozen.proposal.challenge))throw Error('capacity or replay');await authenticate(frozen);const body={domain:'STRING-11M-038-REGISTRY',index:count+1,prior:expected,record:frozen},x={...body,digest:await hash(body)},raw=JSON.stringify(x);if(Buffer.byteLength(raw)>16384)throw Error('size');const f=await open(join(dir,name(count+1)),'wx');try{await f.writeFile(raw);await f.sync();}finally{await f.close();}const d=await open(dir,'r');try{await d.sync();}finally{await d.close();}return verify(count+1,x.digest);}
 return {seed,en,prepare,verify,consume};
}
