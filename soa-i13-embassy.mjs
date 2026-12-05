import {environment,contexts as trainContexts,environments as trainEnvs} from './soa-i13-environment.mjs';
import {adaptive,contexts as heldContexts,environments as heldEnvs} from './soa-i13-adaptive.mjs';
const enc=new TextEncoder(),hex=b=>Array.from(new Uint8Array(b),x=>x.toString(16).padStart(2,'0')).join('');
const sha=async b=>hex(await crypto.subtle.digest('SHA-256',b));
const hash=async x=>sha(enc.encode(JSON.stringify(x)));
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
export const message=(p,i)=>enc.encode(JSON.stringify(['SOA-I13-017',p,i]));
export async function enrollment(keys){if(!Array.isArray(keys)||keys.length!==3||Array.from(keys).some(k=>!(k instanceof Uint8Array)||k.length!==32)||new Set(keys.map(hex)).size!==3)throw Error('keys');return hash(keys.map(hex));}
export async function prepare(tbytes,hbytes,gbytes,t,h,expectedTrain,expectedHeld,en){
 const check=async(r,expected)=>{const {digest,...body}=r;if(digest!==expected||await hash(body)!==expected)throw Error('receipt commitment');};
 await check(t,expectedTrain);await check(h,expectedHeld);
 if(t.domain!=='SOA-I13-015'||h.domain!=='SOA-I13-016'||h.prior!==t.digest||t.incumbent!==11||h.incumbent!==11||t.winner!==22||h.candidate!==22||t.authority!=='NONE'||h.authority!=='NONE'||t.module!==await sha(tbytes)||h.module!==await sha(hbytes)||!eq(t.environments,trainEnvs)||!eq(h.environments,heldEnvs))throw Error('ancestry or module');
 const run=await environment(tbytes),select=await adaptive(hbytes),scores=[],vector=[];
 for(let g=0;g<64;g++){const row=[];for(let e=0;e<3;e++){let total=0;for(const v of trainContexts()){let z=run(g,e,v);total+=z;vector.push(z+32);}row.push(total);}scores.push(row);}
 const robust=scores.map(s=>Math.min(...s));let best=0;for(let g=1;g<64;g++)best=select('adaptive',[best,g,...scores[best],...scores[g]]);
 if(best!==22||!eq(scores,t.scores)||!eq(robust,t.robust)||t.count!==vector.length||t.vector!==await sha(Uint8Array.from(vector)))throw Error('selection replay');
 const held=[],hv=[];for(const g of [11,best]){const row=[];for(let e=0;e<3;e++){let total=0;for(const v of heldContexts()){let z=select('heldout',[g,e,...v]);total+=z;hv.push(z+32);}row.push(total);}held.push(row);}
 if(!eq(held,h.scores)||h.count!==hv.length||h.vector!==await sha(Uint8Array.from(hv))||h.strictImprovement!==true||robust[best]<=robust[11]||Math.min(...held[1])<=Math.min(...held[0]))throw Error('heldout replay');
 return {domain:'SOA-I13-017',ancestor:21932,incumbent:11,candidate:best,training:t.digest,heldout:h.digest,gate:await sha(gbytes),en,oldtrain:robust[11],newtrain:robust[best],oldheld:Math.min(...held[0]),newheld:Math.min(...held[1])};
}
export async function reconcile(gbytes,expected,p,keys,sigs,en){
 if(!eq(expected,p)||p.en!==en||await enrollment(keys)!==en||p.gate!==await sha(gbytes)||!Array.isArray(sigs)||sigs.length!==3||Array.from(sigs).some(s=>!(s instanceof Uint8Array)||s.length!==64))throw Error('proposal or enrollment');
 for(let i=0;i<3;i++){const k=await crypto.subtle.importKey('raw',keys[i],{name:'Ed25519'},false,['verify']);if(!await crypto.subtle.verify('Ed25519',k,sigs[i],message(expected,i)))throw Error('signature');}
 const {instance}=await WebAssembly.instantiate(gbytes,{}),x=instance.exports;x.i13_run();
 if(x['i13.global.EMBASSY_OK'].value!==1||x['i13.frame_depth'].value!==1)throw Error('selftest');
 x['i13.frame_depth'].value=2;let v;try{v=x['soa.embassy'](...[p.ancestor,p.incumbent,p.candidate,p.oldtrain,p.newtrain,p.oldheld,p.newheld,1,1,1].flatMap(n=>[0,n]));if(x['i13.frame_depth'].value!==2)throw Error('frame');}finally{x.i13_reset();}
 if(!Array.isArray(v)||v.length!==2||v[0]!==0||v[1]!==1)throw Error('I13 veto');
 const record={proposal:expected,keys:keys.map(hex),signatures:sigs.map(hex),authority:'NONE',decision:'SIGNED_RECOMMENDATION'};record.digest=await hash(record);return record;
}
