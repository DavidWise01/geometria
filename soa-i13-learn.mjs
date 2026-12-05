// Historical analysis only; no new transaction authority.
import {remembering} from './soa-i13-memory.mjs';
export async function learning(antonBytes,learnBytes){
 const memory=await remembering(antonBytes);
 const {instance}=await WebAssembly.instantiate(learnBytes,{});
 const x=instance.exports;
 if(typeof x['soa.learn']!=='function')throw Error('ABI');
 return async function(records,anchor){
   const frozen=JSON.parse(JSON.stringify(records));
   await memory.verify(frozen,anchor);
   const counts=[0,0,0];
   for(const r of frozen)counts[r.trit+1]++;
   x.i13_run();
   if(x['i13.global.LEARN_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
   x['i13.frame_depth'].value=2;
   let v;
   try{v=x['soa.learn'](...counts.flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame imbalance');}
   finally{x.i13_reset();}
   if(!Array.isArray(v)||v.length!==2||v[0]!==0||![0,1,2,3].includes(v[1]))throw Error('invalid strategy');
   return {counts,strategy:v[1],anchor,authority:'NONE'};
 };
}
