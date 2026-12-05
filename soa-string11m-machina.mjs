import {append,replay,LIMIT,polarity} from './soa-string11m-temporal.mjs';
import {operators,architecture,parse} from './soa-string11m.mjs';
export const MAX_N=9;
export async function machina(bytes,expectedModule){
 const raw=Uint8Array.from(bytes);
 const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',raw)),x=>x.toString(16).padStart(2,'0')).join('');
 if(digest!==expectedModule)throw Error('module anchor');
 const {instance}=await WebAssembly.instantiate(raw,{}),x=instance.exports;
 x.i13_run();if(x['i13.global.DIODE_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 function gate(args){
  if(!Array.isArray(args)||args.length!==6||Array.from(args).some(v=>!Number.isSafeInteger(v)))throw Error('arguments');
  x['i13.frame_depth'].value=2;let v;try{v=x['soa.diode'](...args.flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x.i13_reset();}
  if(!Array.isArray(v)||v.length!==2||v[0]!==0||![-1,1].includes(v[1]))throw Error('tag');
  return v[1];
 }
 async function traverse(history,head,n){
  if(!Number.isInteger(n)||n<1||n>MAX_N)throw Error('recursive bound');
  const past=structuredClone(history);const initial=await replay(past,head);
  if(initial.count+n*n>LIMIT)throw Error('capacity');
  let h=past,frontier=head,state=initial.state;const edges=parse(architecture).edges;
  for(let i=0;i<n;i++)for(let j=0;j<n;j++){
   const k=h.length;if(gate([...polarity,k,k+1,k])!==1)throw Error('native veto');
   const edge=edges[k%edges.length],op=operators[k%operators.length];
   const result=await append(h,frontier,op,...edge);h=result.history;frontier=result.head;state=result.state;
  }
  return {history:h,head:frontier,state,transitions:n*n,module:digest,authority:'NONE'};
 }
 return {gate,traverse};
}
