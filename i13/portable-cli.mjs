import {open} from 'node:fs/promises';
import {verifyPortable,LIMIT} from '../soa-i13-portable.mjs';
async function bounded(path,max){const f=await open(path,'r');try{const b=Buffer.alloc(max+1);let n=0;while(n<b.length){let r=await f.read(b,n,b.length-n,n);if(!r.bytesRead)break;n+=r.bytesRead;}if(n>max)throw Error('size');return b.subarray(0,n);}finally{await f.close();}}
try{const [path,ap]=process.argv.slice(2),a=JSON.parse(await bounded(ap,8192));if(typeof a.key!=='string'||!/^[a-f0-9]{64}$/.test(a.key))throw Error('key');const result=await verifyPortable(await bounded(path,LIMIT*2+8192),a.archive,a.anchors,Uint8Array.from(Buffer.from(a.key,'hex')),a.checkpoint);console.log(JSON.stringify(result));}catch(e){console.error('HOLD: '+e.message);process.exitCode=2;}
