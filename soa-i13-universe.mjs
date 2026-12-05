// SOA-I13-013 read-only contextual policy.
export async function universe(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{});
 const x=instance.exports;x.i13_run();
 if(x['i13.global.UNIVERSE_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 return values=>{
 if(!Array.isArray(values)||values.length!==5||values.some(v=>!Number.isSafeInteger(v)||v<0||v>1024)||values[0]+values[1]+values[2]>1024)throw Error('context bounds');
 x['i13.frame_depth'].value=2;
 let v;try{v=x['soa.universe'](...values.flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x['i13.frame_depth'].value=1;}
 if(!Array.isArray(v)||v[0]!==0||![0,1,2,3].includes(v[1]))throw Error('strategy');
 return v[1];
 };
}
