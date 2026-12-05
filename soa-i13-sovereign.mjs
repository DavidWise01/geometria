// Signed strategy recommendation, no native mutation authority.
import {observe,verify} from './soa-i13-evolve.mjs';
const enc=new TextEncoder(),zero='0'.repeat(64);
const hex=b=>Array.from(new Uint8Array(b),x=>x.toString(16).padStart(2,'0')).join('');
const sha=async b=>hex(await crypto.subtle.digest('SHA-256',b));
const msg=(p,role)=>enc.encode(JSON.stringify(['SOA-I13-009',p,role]));
export {msg};
export async function enrollment(keys){if(keys.length!==3||keys.some(k=>k.length!==32)||new Set(keys.map(hex)).size!==3)throw Error('enrollment');return sha(enc.encode(JSON.stringify(keys.map(hex))));}
export async function proposal(evolveBytes,gateBytes,incumbent,prior,en){
 if(!Number.isInteger(incumbent)||incumbent<0||incumbent>8||!(/^[a-f0-9]{64}$/).test(prior)||!(/^[a-f0-9]{64}$/).test(en))throw Error('proposal');
 const r=await observe(evolveBytes,zero);
 return {domain:'SOA-I13-009',prior,en,receipt:r.digest,gate:await sha(gateBytes),incumbent,candidate:r.winner,oldscore:r.held[incumbent],newscore:r.held[r.winner]};
}
export async function reconcile(evolveBytes,gateBytes,p,keys,sigs,expectedEnrollment,expectedPrior,expectedIncumbent){
 if(await enrollment(keys)!==expectedEnrollment||sigs.length!==3||sigs.some(s=>s.length!==64))throw Error('witness shape');
 const actual=await proposal(evolveBytes,gateBytes,expectedIncumbent,expectedPrior,expectedEnrollment);
 if(JSON.stringify(p)!==JSON.stringify(actual))throw Error('proposal mismatch');
 for(let i=0;i<3;i++){const k=await crypto.subtle.importKey('raw',keys[i],{name:'Ed25519'},false,['verify']);if(!await crypto.subtle.verify('Ed25519',k,sigs[i],msg(actual,i)))throw Error('signature');}
 const {instance}=await WebAssembly.instantiate(gateBytes,{});const x=instance.exports;x.i13_run();
 if(x['i13.global.SOV_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 x['i13.frame_depth'].value=2;
 let v;try{v=x['soa.succession'](...[actual.incumbent,actual.candidate,actual.oldscore,actual.newscore,1,1,1].flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x.i13_reset();}
 if(!Array.isArray(v)||v[0]!==0||v[1]!==1)throw Error('I13 veto');
 const record={proposal:actual,keys:keys.map(hex),signatures:sigs.map(hex),authority:'NONE'};record.digest=await sha(enc.encode(JSON.stringify(record)));return record;
}
