// SOA-I13-002: execute pinned compiler output; no host-side policy substitute.
export const cases=[{"name":"SOA_READY","expected":1},{"name":"SOA_FLAY","expected":0},{"name":"SOA_HOLD","expected":-1},{"name":"SOA_DEBT","expected":0},{"name":"SOA_REPLAY","expected":-1},{"name":"SOA_ROLLBACK","expected":-1},{"name":"SOA_CAPACITY","expected":-1},{"name":"SOA_CV","expected":-1},{"name":"SOA_BAD_TRIT","expected":-1}];
export async function qualify(bytes){
 const {instance}=await WebAssembly.instantiate(bytes,{});
 const x=instance.exports;
 if(typeof x.i13_run!=="function"||typeof x.i13_reset!=="function")throw Error("ABI");
 const read=n=>{if(x["i13.kind."+n]?.value!==0||x["i13.state."+n]?.value!==1)throw Error("unbound or nonnumeric "+n);const v=x["i13.global."+n]?.value;if(![-1,0,1].includes(v))throw Error("invalid trit "+n);return v;};
 const results=[];
 for(let pass=0;pass<2;pass++){x.i13_reset();x.i13_run();if(read("SOA_OK")!==1)throw Error("I13 selftest");for(const c of cases){const actual=read(c.name);if(actual!==c.expected)throw Error(c.name);if(pass===0)results.push({...c,actual});}}
 return results;
}
export function capability(trit,verified,requested){if(trit!==1||verified!==true||requested!==true)return "HOLD";return "ELIGIBLE_FOR_SEPARATE_NATIVE_VERIFICATION";}
