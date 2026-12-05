import assert from 'node:assert/strict';
import {readFile,writeFile,mkdtemp,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawnSync} from 'node:child_process';
import {persistent} from '../soa-string11m-persistent.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const path=resolve(process.argv[2]),bytes=await readFile(path),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex');
const root=await mkdtemp(join(tmpdir(),'soa030-')),dir=join(root,'registry');
try{
 await mkdir(dir);const m=await persistent(dir,bytes,module,[],await genesis()),ids=[21932,21932,21932];
 let v=await m.retain(0,m.seed,2,ids);const original=await readFile(join(dir,'0001.json'));
 v=await m.retain(1,v.frontier,3,ids);assert.equal(v.records.length,13);assert.deepEqual(await readFile(join(dir,'0001.json')),original);
 const child=spawnSync(process.execPath,[new URL('./persistent-worker.mjs',import.meta.url).pathname,path,dir,module,'2',v.frontier],{encoding:'utf8',timeout:120000});
 assert.equal(child.status,0,child.stderr);assert.deepEqual(JSON.parse(child.stdout),v);
 await assert.rejects(()=>m.retain(1,m.seed,1,ids));
 await assert.rejects(()=>m.verify(2,'0'.repeat(64)));
 const p=join(dir,'0003.json');await writeFile(p,'{"domain":',{flag:'wx'});
 const fragment=await readFile(p);
 await assert.rejects(()=>m.verify(2,v.frontier));await assert.rejects(()=>m.verify(3,v.frontier));await assert.rejects(()=>m.retain(2,v.frontier,1,ids));
 assert.deepEqual(await readFile(p),fragment);assert.deepEqual(await readFile(join(dir,'0001.json')),original);
 await writeFile('soa-persistent-report.json',JSON.stringify({module,blocks:2,records:13,frontier:v.frontier,temporal:v.temporal,freshProcess:true,rejections:5,fragmentPreserved:true,authority:'NONE'},null,2),{flag:'wx'});
 console.log('PERSISTENT: two complete blocks; 13 receipts; fresh process; five rejections');
}finally{await rm(root,{recursive:true,force:true});}
