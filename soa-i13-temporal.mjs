// SOA-I13-014: bounded contextual-genome experiment; no authority.
export async function temporal(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{}),x=instance.exports;
 x.i13_run();
 if(typeof x['soa.temporal']!=='function'||x['i13.global.TEMPORAL_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('ABI/selftest');
 return (g,values)=>{
 if(!Number.isInteger(g)||g<0||g>=64||!Array.isArray(values)||values.length!==5||values.some(v=>!Number.isSafeInteger(v)||v<0||v>1024)||values.slice(0,3).reduce((a,b)=>a+b,0)>1024)throw Error('context bounds');
 x['i13.frame_depth'].value=2;
 let v;try{v=x['soa.temporal'](...[g,...values].flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x['i13.frame_depth'].value=1;}
 if(!Array.isArray(v)||v[0]!==0||![0,1,2,3].includes(v[1]))throw Error('strategy');
 return v[1];
 };
}
