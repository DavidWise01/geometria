import {readFile,mkdtemp,writeFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import assert from 'node:assert/strict';
import {remembering,genesis} from '../soa-i13-memory.mjs';
const bytes=await readFile(process.argv[2]),m=await remembering(bytes);
const d=await mkdtemp(join(tmpdir(),'soa005-'));
try{
 let state={records:[],anchor:genesis};
 const ready=[1,1,1,1,1,1,1,1,1,1,0,1,0,0];
 for(let i=0;i<9;i++){const v=ready.slice();v[0]=i%3-1;state=await m.append(state.records,state.anchor,v);assert.equal(state.records[i].trit,v[0]);}
 const p=join(d,'ledger.json');await writeFile(p,JSON.stringify(state));const restored=JSON.parse(await readFile(p,'utf8'));const fresh=await remembering(bytes);assert.equal(await fresh.verify(restored.records,state.anchor),state.anchor);
 for(const field of ['n','prior','module','input','trit','digest']){const bad=structuredClone(restored.records);bad[3][field]=field==='input'?ready:field==='trit'?2:'bad';await assert.rejects(()=>fresh.verify(bad,state.anchor));}
 await assert.rejects(()=>fresh.verify(restored.records.slice(0,8),state.anchor));
 await assert.rejects(()=>fresh.verify([...restored.records,restored.records[8]],state.anchor));
 await assert.rejects(()=>fresh.verify(restored.records,genesis));
 await assert.rejects(()=>fresh.append(restored.records,state.anchor,[]));
 assert.equal(await fresh.verify(restored.records,state.anchor),state.anchor);
 console.log('SOA005: 9 receipts; reload PASS; 10 adversarial rejections; original frontier PASS');
}finally{await rm(d,{recursive:true,force:true});}
