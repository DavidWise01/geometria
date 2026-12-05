import {open,readdir} from 'node:fs/promises';
import {join} from 'node:path';
import {akasha} from './soa-string11m-akasha.mjs';
import {LIMIT} from './soa-string11m-temporal.mjs';
const MAX=262144,eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const filename=n=>String(n).padStart(4,'0')+'.json';
const valid=x=>typeof x==='string'&&/^[a-f0-9]{64}$/.test(x);
async function read(path){const f=await open(path,'r');try{const b=Buffer.alloc(MAX+1);let n=0;while(n<b.length){const z=await f.read(b,n,b.length-n,n);if(!z.bytesRead)break;n+=z.bytesRead;}if(n>MAX)throw Error('block size');const raw=b.subarray(0,n).toString('utf8'),v=JSON.parse(raw);if(JSON.stringify(v)!==raw)throw Error('noncanonical');return v;}finally{await f.close();}}
export async function diodic(dir,bytes,module,legacy,legacyHead,boundary=async()=>{}){
 const origin=structuredClone(legacy),m=await akasha(bytes,module,origin,legacyHead);
 async function verify(blocks,frontier){
 if(!Number.isInteger(blocks)||blocks<0||blocks>LIMIT||!valid(frontier))throw Error('anchor');
 const names=(await readdir(dir)).sort();if(!eq(names,Array.from({length:blocks},(_,i)=>filename(i+1))))throw Error('inventory');
 let records=[],prior=m.seed,temporal=legacyHead;
 for(let i=1;i<=blocks;i++){
 const b=await read(join(dir,filename(i)));
 if(!Array.isArray(b.records)||b.records.length<1||b.records.length>81||records.length+b.records.length+origin.length>LIMIT)throw Error('bound');
 const v=await m.extend(records,prior,b.n,b.identities),added=v.records.slice(records.length);
 const expected={domain:'STRING-11M-030',block:i,prior,frontier:v.frontier,temporal:v.head,n:b.n,identities:b.identities,records:added,authority:'NONE'};
 if(!eq(b,expected))throw Error('block mismatch');
 records=v.records;prior=v.frontier;temporal=v.head;
 }
 if(prior!==frontier)throw Error('frontier');
 return {blocks,frontier:prior,temporal,records,authority:'NONE'};
 }
 async function retain(blocks,frontier,n,identities){
 const ids=structuredClone(identities),v=await verify(blocks,frontier),w=await m.extend(v.records,frontier,n,ids);
 const record={domain:'STRING-11M-030',block:blocks+1,prior:frontier,frontier:w.frontier,temporal:w.head,n,identities:ids,records:w.records.slice(v.records.length),authority:'NONE'};
 const raw=JSON.stringify(record);if(Buffer.byteLength(raw)>MAX)throw Error('size');
 await boundary('before-create');
 const f=await open(join(dir,filename(blocks+1)),'wx');try{await boundary('created');const split=Math.floor(raw.length/2);await f.writeFile(raw.slice(0,split));await boundary('partial');await f.writeFile(raw.slice(split));await boundary('written');await f.sync();await boundary('file-synced');}finally{await f.close();}
 const d=await open(dir,'r');try{await d.sync();}finally{await d.close();}
 await boundary('directory-synced');
 return verify(blocks+1,w.frontier);
 }
 return {seed:m.seed,verify,retain};
}
