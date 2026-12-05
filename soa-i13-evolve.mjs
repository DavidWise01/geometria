// SOA-I13-008: deterministic qualification receipt; no authorization.
export const evaluation=[[0,0,3,3],[0,3,0,2],[3,0,0,1],[2,3,5,1],[0,2,4,2],[4,0,2,1],[0,0,1024,3],[0,1024,0,2],[1024,0,0,1],[1,0,1023,1],[0,1,1023,2],[2,2,0,1]];
export const training=[[0,0,0,0],[1,0,0,1],[0,1,0,2],[0,0,1,3],[1,1,1,1],[0,1,1,2],[1,0,1,1],[2,0,0,1],[0,0,2,3]];
const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',b)),x=>x.toString(16).padStart(2,'0')).join('');
const enc=new TextEncoder();
export async function observe(bytes,prior='0'.repeat(64)){
 if(!/^[a-f0-9]{64}$/.test(prior))throw Error('invalid predecessor');
 const stable=new Uint8Array(bytes instanceof ArrayBuffer?bytes:Uint8Array.from(bytes));
 const {instance}=await WebAssembly.instantiate(stable,{});
 const x=instance.exports;x.i13_run();
 const read=n=>{const v=x['i13.global.'+n]?.value;if(x['i13.kind.'+n]?.value!==0||x['i13.state.'+n]?.value!==1||!Number.isSafeInteger(v))throw Error('invalid '+n);return v;};
 if(read('EVOLVE_OK')!==1)throw Error('selftest');
 const train=Array.from({length:9},(_,i)=>read('F'+i)),held=Array.from({length:9},(_,i)=>read('V'+i)),winner=read('WINNER');
 if(winner<0||winner>8||train.some((s,i)=>s>train[winner]||(s===train[winner]&&i<winner)))throw Error('selection mismatch');
 if(read('SELECTED_EVAL')!==held[winner])throw Error('evaluation mismatch');
 const r={domain:'SOA-I13-008',prior,module:await sha(stable),training:await sha(enc.encode(JSON.stringify(training))),evaluation:await sha(enc.encode(JSON.stringify(evaluation))),train,held,winner,authority:'NONE'};
 r.digest=await sha(enc.encode(JSON.stringify(r)));return r;
}
export async function verify(bytes,r,expected,prior){if(!/^[a-f0-9]{64}$/.test(expected))return false;try{const actual=await observe(bytes,prior);return actual.digest===expected&&JSON.stringify(actual)===JSON.stringify(r)}catch{return false}}
