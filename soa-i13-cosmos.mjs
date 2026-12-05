// SOA-I13-012: bounded exhaustive actual I13 WASM execution.
export async function cosmos(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{});
 const x=instance.exports;
 if(typeof x['soa.cosmos']!=='function')throw Error('ABI');
 x.i13_run();
 if(x['i13.global.COSMOS_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 const score=g=>{
   if(!Number.isInteger(g)||g<0||g>=65536)throw Error('genome range');
   x['i13.frame_depth'].value=2;
   let v;
   try{v=x['soa.cosmos'](0,g);if(x['i13.frame_depth'].value!==2)throw Error('frame');}
   finally{x['i13.frame_depth'].value=1;}
   if(!Array.isArray(v)||v.length!==2||v[0]!==0||!Number.isInteger(v[1])||v[1]<0||v[1]>8)throw Error('score');
   return v[1];
 };
 return function batch(start,count){
   if(!Number.isInteger(start)||!Number.isInteger(count)||start<0||count<1||count>256||start+count>65536)throw Error('batch');
   const histogram=Array(9).fill(0),optima=[],scores=[];
   for(let g=start;g<start+count;g++){const s=score(g);histogram[s]++;scores.push(s);if(s===8)optima.push(g);}
   return {start,count,histogram,optima,scores};
 };
}
