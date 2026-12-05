import {relationalSun} from './soa-string11m-relational.mjs';
import {genesis,replay,LIMIT} from './soa-string11m-temporal.mjs';
const enc=new TextEncoder(),eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const hash=async v=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',enc.encode(JSON.stringify(v)))),b=>b.toString(16).padStart(2,'0')).join('');
export async function akasha(bytes,module,legacy,legacyHead){
 const m=await relationalSun(bytes,module),origin=structuredClone(legacy);await replay(origin,legacyHead);
 const seed=await hash(['STRING-11M-029',legacyHead,origin.length,module]);
 async function block(history,head,prior,n,ids){
 const v=await m.traverse(history,head,n,ids);
 const records=[];for(let k=0;k<v.transitions;k++){
 const t=v.history[history.length+k],body={domain:'STRING-11M-029',index:t.index,prior,module,identities:ids.slice(),witnesses:[1,1,1],n,i:Math.floor(k/n),j:k%n,edge:[t.a,t.b],operator:t.operator,temporal:t.digest,authority:'NONE'};
 const record={...body,digest:await hash(body)};records.push(record);prior=record.digest;
 }
 return {history:v.history,head:v.head,records,frontier:prior};
 }
 async function verify(records,expected){
 if(!Array.isArray(records)||records.length+origin.length>LIMIT)throw Error('capacity');
 const frozen=structuredClone(records);let history=structuredClone(origin),head=legacyHead,frontier=seed;
 for(let p=0;p<frozen.length;){
 const z=frozen[p];if(!z||!Number.isInteger(z.n)||z.n<1||z.n>9||p+z.n*z.n>frozen.length)throw Error('block');
 const v=await block(history,head,frontier,z.n,z.identities);
 if(!eq(v.records,frozen.slice(p,p+v.records.length)))throw Error('relational receipt');
 p+=v.records.length;history=v.history;head=v.head;frontier=v.frontier;
 }
 if(frontier!==expected)throw Error('frontier');
 return {history,head,frontier,count:frozen.length,authority:'NONE'};
 }
 async function extend(records,expected,n,ids){
 const frozen=structuredClone(records),labels=structuredClone(ids),v=await verify(frozen,expected);
 const w=await block(v.history,v.head,v.frontier,n,labels);
 return {...w,records:[...frozen,...w.records]};
 }
 return {seed,verify,extend};
}
