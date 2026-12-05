import {readFile,writeFile,mkdtemp,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {names,pack,unpack,sha} from '../soa-i13-portable.mjs';
const members=await Promise.all(names.map(n=>readFile(n))),bytes=await pack(members),digest=await sha(bytes);
const [t,h,s,l,a,c]=members.slice(3).map(b=>JSON.parse(b.toString('utf8')));
const anchors={training:t.digest,heldout:h.digest,signed:s.digest,frontier:l.digest,process:a.digest,en:s.proposal.en};
const root=await mkdtemp(join(tmpdir(),'soa021-'));
try{
 const path=join(root,'portable.json'),anchor=join(root,'anchor.json');
 await writeFile(path,bytes,{flag:'wx'});
 await writeFile(anchor,JSON.stringify({archive:digest,anchors,key:c.key,checkpoint:c.digest}),{flag:'wx'});
 const verifier=new URL('./portable-cli.mjs',import.meta.url);
 const result=spawnSync(process.execPath,[verifier.pathname,path,anchor],{cwd:root,encoding:'utf8',timeout:180000});
 assert.equal(result.status,0,result.stderr);const report=JSON.parse(result.stdout);
 assert.equal(report.independentCustody,'HOLD');assert.equal(report.cryptographicConsistency,'PASS');
 const restored=await unpack(bytes,digest);for(let i=0;i<names.length;i++)assert.deepEqual(Buffer.from(restored[i]),members[i]);
 const original=JSON.parse(Buffer.from(bytes).toString('utf8'));
 let rejected=0;
 for(const mutate of [a=>a.manifest.pop(),a=>a.manifest[0].name='../evil',a=>a.manifest[1].name=a.manifest[0].name,a=>a.data[0]='00',a=>a.total++,a=>a.manifest[0].sha256='0'.repeat(64),a=>a.data.push('00')]){
  const bad=structuredClone(original);mutate(bad);const raw=Buffer.from(JSON.stringify(bad));await assert.rejects(async()=>unpack(raw,await sha(raw)));rejected++;
 }
 await assert.rejects(()=>unpack(bytes,'0'.repeat(64)));rejected++;
 await assert.rejects(async()=>{const raw=bytes.slice(0,-1);return unpack(raw,await sha(raw));});rejected++;
 await writeFile('soa-portable-archive.json',bytes,{flag:'wx'});
 await writeFile('soa-portable-anchor.json',JSON.stringify({archive:digest,anchors,key:c.key,checkpoint:c.digest},null,2),{flag:'wx'});
 await writeFile('soa-portable-result.json',JSON.stringify({...report,rejected,bytes:bytes.length},null,2),{flag:'wx'});
 console.log('PORTABLE: 9 exact members; isolated process verification; 9 adverse rejections; custody HOLD');
}finally{await rm(root,{recursive:true,force:true});}
