// SOA-I13-021: bounded portable data-only archive. Trusted verifier stays outside.
import {prepareCheckpoint,verifyCheckpoint} from './soa-i13-external.mjs';
const enc=new TextEncoder(),dec=new TextDecoder('utf-8',{fatal:true});
const hex=b=>Array.from(new Uint8Array(b),v=>v.toString(16).padStart(2,'0')).join('');
const sha=async b=>hex(await crypto.subtle.digest('SHA-256',b));
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export const names=Object.freeze(['anton_environment.wasm','anton_adaptive.wasm','anton_embassy.wasm','soa-environment-receipt.json','soa-adaptive-receipt.json','soa-embassy-receipt.json','soa-continuum-link.json','soa-archive-receipt.json','soa-external-checkpoint.json']);
export const LIMIT=4194304;
function decode(s,n){if(typeof s!=='string'||s.length!==n*2||!/^[a-f0-9]*$/.test(s))throw Error('hex');return Uint8Array.from(s.match(/../g)||[],v=>parseInt(v,16));}
export async function pack(members){
 if(!Array.isArray(members)||members.length!==names.length)throw Error('inventory');
 let total=0;const manifest=[],data=[];
 for(let i=0;i<names.length;i++){const bytes=members[i];if(!(bytes instanceof Uint8Array)||bytes.length<1||bytes.length>1048576)throw Error('member size');total+=bytes.length;if(total>LIMIT)throw Error('total size');manifest.push({name:names[i],size:bytes.length,sha256:await sha(bytes)});data.push(hex(bytes));}
 const body={domain:'SOA-I13-021',manifest,total,data};
 return enc.encode(JSON.stringify(body));
}
export async function unpack(bytes,expected){
 if(!(bytes instanceof Uint8Array)||bytes.length>LIMIT*2+8192||!valid(expected)||await sha(bytes)!==expected)throw Error('archive anchor');
 const a=JSON.parse(dec.decode(bytes));
 if(a.domain!=='SOA-I13-021'||!Array.isArray(a.manifest)||!Array.isArray(a.data)||a.manifest.length!==names.length||a.data.length!==names.length)throw Error('inventory');
 const members=[];let total=0;
 for(let i=0;i<names.length;i++){const m=a.manifest[i];if(m.name!==names[i]||!Number.isInteger(m.size)||m.size<1||m.size>1048576||!valid(m.sha256))throw Error('manifest');total+=m.size;if(total>LIMIT)throw Error('total size');const b=decode(a.data[i],m.size);if(await sha(b)!==m.sha256)throw Error('member commitment');members.push(b);}
 if(total!==a.total||!eq(Array.from(await pack(members)),Array.from(bytes)))throw Error('noncanonical archive');
 return members;
}
export async function verifyPortable(bytes,expected,anchors,key,checkpointDigest){
 const m=await unpack(bytes,expected);
 const evidence=m.slice(3,8).map(b=>JSON.parse(dec.decode(b))),checkpoint=JSON.parse(dec.decode(m[8]));
 const p=await prepareCheckpoint(m.slice(0,3),evidence,anchors);
 const result=await verifyCheckpoint(p,checkpoint,key,checkpointDigest);
 return {...result,archive:expected,members:names.length};
}
export {sha};
