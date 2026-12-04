// Reusable read-only I13 execution. One compiled module; no host policy substitution.
import {invocation} from './soa-i13-invoke.mjs';
export async function cortex(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{});
 const x=instance.exports;
 if(typeof x['soa.anton']!=='function'||typeof x.i13_run!=='function')throw Error('ABI');
 return function(values){
   invocation('',values); // validates bounded numeric capsule; no compilation
   x.i13_run(); // reset and initialize constants, functions and private counters
   const depth=x['i13.frame_depth'];
   if(depth.value!==1)throw Error('frame baseline');
   depth.value=2; // account for host-entered Anton frame in addition to root
   let result;
   try{result=x['soa.anton'](...values.flatMap(v=>[0,v]));if(depth.value!==2)throw Error('frame imbalance');}
   finally{x.i13_reset();}
   if(!Array.isArray(result)||result.length!==2||result[0]!==0||![-1,0,1].includes(result[1]))throw Error('invalid result');
   return result[1];
 };
}
