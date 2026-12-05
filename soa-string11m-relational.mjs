import {operators,interact,architecture,parse} from './soa-string11m.mjs';
import {append,replay,LIMIT,polarity} from './soa-string11m-temporal.mjs';
const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',b)),x=>x.toString(16).padStart(2,'0')).join('');
export async function relationalSun(bytes,anchor){
 const raw=Uint8Array.from(bytes),module=await sha(raw);if(module!==anchor)throw Error('module anchor');
 const {instance}=await WebAssembly.instantiate(raw,{}),x=instance.exports;
 x.i13_run();if(x['i13.global.DIODE_OK'].value!==1||x['i13.global.INTERACTION_OK'].value!==1||x['i13.global.RELATION_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 function call(name,args){if(Array.from(args).some(v=>!Number.isSafeInteger(v)))throw Error('integer');x['i13.frame_depth'].value=2;let v;try{v=x[name](...args.flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x.i13_reset();}if(!Array.isArray(v)||v.length!==2||v[0]!==0||!Number.isSafeInteger(v[1]))throw Error('tag');return v[1];}
 function pair(op,a,b){const first=call('soa.interaction',[op,a,b]);if(first<0)throw Error('native veto');const second=a+b-first;if(first>1024||second<0||second>1024)throw Error('bounds');return [first,second];}
 function relation(a,b,A,B,C){
 if([A,B,C].some(v=>!Number.isSafeInteger(v)))throw Error('identity');
 return call('soa.relation',[a,b,Number(A===B),Number(C===B),Number(C===A)]);
 }
 async function traverse(history,head,n,identities){ 
 if(!Array.isArray(identities)||identities.length!==3||Array.from(identities).some(v=>!Number.isSafeInteger(v)))throw Error('identities');
 const [A,B,C]=identities;
 if(!Number.isInteger(n)||n<1||n>9)throw Error('recursion');
 let h=structuredClone(history),p=await replay(h,head),state=p.state,frontier=head;
 if(h.length+n*n>LIMIT)throw Error('capacity');
 const edges=parse(architecture).edges;
 for(let i=0;i<n;i++)for(let j=0;j<n;j++){
 const k=h.length;if(call('soa.diode',[...polarity,k,k+1,k])!==1)throw Error('diode');
 const [a,b]=edges[k%edges.length],op=k%4,expected=state.slice();
 if(relation(a,b,A,B,C)!==1)throw Error('relational veto');
 [expected[a-1],expected[b-1]]=pair(op,state[a-1],state[b-1]);
 const v=await append(h,frontier,operators[op],a,b);
 if(JSON.stringify(v.state)!==JSON.stringify(expected))throw Error('native/host parity');
 h=v.history;frontier=v.head;state=expected;
 }
 return {history:h,head:frontier,state,transitions:n*n,module,authority:'NONE'};
 }
 return {pair,relation,traverse};
}
