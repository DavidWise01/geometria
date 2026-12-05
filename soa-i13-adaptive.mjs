export async function adaptive(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{}),x=instance.exports;
 x.i13_run();if(x['i13.global.ADAPTIVE_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 return (name,args)=>{
 const n=name==='adaptive'?8:name==='heldout'?7:0;
 if(!n||!Array.isArray(args)||args.length!==n||Array.from(args).some(v=>!Number.isSafeInteger(v)||Math.abs(v)>16000))throw Error('bounds');
 if(name==='adaptive'&&(args[0]<0||args[0]>=64||args[1]<0||args[1]>=64))throw Error('genome');
 if(name==='heldout'&&(args[0]<0||args[0]>=64||args[1]<0||args[1]>=3||args.slice(2).some(v=>v<0||v>1024)||args[2]+args[3]+args[4]>1024))throw Error('context');
 x['i13.frame_depth'].value=2;let z;try{z=x['soa.'+name](...args.flatMap(v=>[0,v]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x['i13.frame_depth'].value=1;}
 if(!Array.isArray(z)||z[0]!==0||!Number.isInteger(z[1])||(name==='adaptive'?![args[0],args[1]].includes(z[1]):z[1]<-32||z[1]>12))throw Error('result');return z[1];
 };
}
export const environments=[[0,4,1,2,4],[3,1,4,4,1],[2,3,2,2,2]];
export function contexts(){const out=[];for(let h of [0,2])for(let f of [0,2])for(let p of [0,2,3,5])for(let a of [0,1,3,5])for(let d of [0,1,3,5])out.push([h,f,p,a,d]);return out;}
