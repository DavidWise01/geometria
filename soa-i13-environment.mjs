export async function environment(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{}),x=instance.exports;x.i13_run();
 if(x['i13.global.ENV_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 return (g,e,v)=>{
 if(!Number.isInteger(g)||g<0||g>=64||!Number.isInteger(e)||e<0||e>=3||!Array.isArray(v)||v.length!==5||Array.from(v).some(n=>!Number.isSafeInteger(n)||n<0||n>1024)||v[0]+v[1]+v[2]>1024)throw Error('bounds');
 x['i13.frame_depth'].value=2;let z;try{z=x['soa.environmental'](...[g,e,...v].flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x['i13.frame_depth'].value=1;}
 if(!Array.isArray(z)||z[0]!==0||!Number.isInteger(z[1])||z[1]<-32||z[1]>12)throw Error('utility');return z[1];
 };
}
export const environments=[[3,1,1,2,1],[1,3,1,1,3],[2,2,3,3,2]];
export function contexts(){const out=[];for(const h of [0,1])for(const f of [0,1])for(let p=0;p<5;p++)for(let a=0;a<5;a++)for(let d=0;d<5;d++)out.push([h,f,p,a,d]);return out;}
