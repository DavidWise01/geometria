import {architecture,parse,interact,operators} from './soa-string11m.mjs';
export const temporal="{{ past reads , [[ present executes , (( future writes )-) ]+] }-}";
export const polarity=Object.freeze([-1,1,-1]);
export const LIMIT=1024;
const enc=new TextEncoder();
const hash=async v=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',enc.encode(JSON.stringify(v)))),b=>b.toString(16).padStart(2,'0')).join('');
const initial=()=>Array.from({length:11},(_,i)=>i+1);
const valid=x=>typeof x==='string'&&/^[0-9a-f]{64}$/.test(x);
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export function semantics(s){if(typeof s!=='string'||s.length>256||s.replace(/\s+/g,'')!==temporal.replace(/\s+/g,''))throw Error('temporal syntax');return [...polarity];}
export async function genesis(){parse(architecture);return hash(['STRING-11M-025',architecture,temporal,initial()]);}
async function transition(prior,index,state,op,a,b){
 if(!operators.includes(op))throw Error('operator');
 const after=interact(state,op,a,b);
 const body={domain:'STRING-11M-025',index,prior,polarity:[-1,1,-1],operator:op,a,b,before:state.slice(),after,authority:'NONE'};
 return {...body,digest:await hash(body)};
}
export async function replay(history,expected){
 if(!Array.isArray(history)||history.length>LIMIT||!valid(expected))throw Error('history');
 let head=await genesis(),state=initial();
 for(let i=0;i<history.length;i++){const r=history[i];if(!r||typeof r!=='object')throw Error('record');const actual=await transition(head,i+1,state,r.operator,r.a,r.b);if(!eq(actual,r))throw Error('receipt mismatch');head=actual.digest;state=actual.after;}
 if(head!==expected)throw Error('frontier');
 return {head,count:history.length,state,authority:'NONE'};
}
export async function append(history,expected,op,a,b){
 const snapshot=structuredClone(history);
 const past=await replay(snapshot,expected);
 if(past.count>=LIMIT)throw Error('capacity');
 const record=await transition(past.head,past.count+1,past.state,op,a,b);
 return {history:[...snapshot,record],head:record.digest,state:record.after};
}
