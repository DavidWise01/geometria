import {readFile,writeFile,mkdtemp,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import assert from 'node:assert/strict';
import {continuum} from '../soa-i13-continuum.mjs';
const modules=await Promise.all(process.argv.slice(2).map(p=>readFile(p)));
const [t,h,r]=await Promise.all(['soa-environment-receipt.json','soa-adaptive-receipt.json','soa-embassy-receipt.json'].map(async p=>JSON.parse(await readFile(p,'utf8'))));
const anchors={training:t.digest,heldout:h.digest,enrollment:r.proposal.en,signed:r.digest};
const root=await mkdtemp(join(tmpdir(),'soa018-')),dir=join(root,'registry');
try{
 await mkdir(dir);const a=await continuum(dir,modules,[t,h],anchors);
 assert.equal((await a.verify(0,a.genesis)).incumbent,11);
 const state=await a.consume(0,a.genesis,r);assert.equal(state.incumbent,22);
 const b=await continuum(dir,modules,[t,h],anchors);assert.deepEqual(await b.verify(1,state.anchor),state);
 await assert.rejects(()=>b.consume(1,state.anchor,r));
 await assert.rejects(()=>b.consume(0,a.genesis,r));
 await assert.rejects(()=>b.verify(1,a.genesis));
 const p=join(dir,'0001.json'),raw=await readFile(p);
 const bad=JSON.parse(raw);bad.record.signatures[0]='0'.repeat(128);await writeFile(p,JSON.stringify(bad));await assert.rejects(()=>b.verify(1,state.anchor));
 await writeFile(p,raw.subarray(0,raw.length-1));await assert.rejects(()=>b.verify(1,state.anchor));
 await writeFile(p,raw);await writeFile(join(dir,'unexpected'),'x');await assert.rejects(()=>b.verify(1,state.anchor));await rm(join(dir,'unexpected'));
 await rm(p);await assert.rejects(()=>b.verify(1,state.anchor));await writeFile(p,raw,{flag:'wx'});
 assert.deepEqual(await b.verify(1,state.anchor),state);
 await writeFile('soa-continuum-state.json',JSON.stringify(state,null,2),{flag:'wx'});
 await writeFile('soa-continuum-link.json',raw,{flag:'wx'});
 console.log('CONTINUUM: single signed consumption; registry reopen; seven adverse rejections; exact original restoration');
}finally{await rm(root,{recursive:true,force:true});}
