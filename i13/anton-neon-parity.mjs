import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import vm from 'node:vm';
const ctx={window:{},matchMedia:()=>({matches:false})};vm.createContext(ctx);vm.runInContext(await readFile('anton-neon.js','utf8'),ctx);
const n=ctx.window.AntonNeon,labels=[],g={save(){},restore(){},beginPath(){},ellipse(){},stroke(){},fillText(s){labels.push(s)}};
n.paint(g,0,900,460);assert(labels.includes('OBSERVE 0'));assert(labels.includes('EXECUTE 0'));assert(labels.includes('RETAIN 0'));
n.event(0,'READ');n.event(1,'VALIDATED');n.event(2,'RETAINED');n.paint(g,1,900,460);for(const s of ['OBSERVE 1','EXECUTE 1','RETAIN 1','RETAINED'])assert(labels.includes(s));
n.fail('HOLD');n.paint(g,2,900,460);assert.equal(labels.at(-1),'HOLD');assert.throws(()=>n.event(3,'INVALID'));
for(const p of ['anton-agent.js','soa.js']){const raw=await readFile(p,'utf8');new vm.Script(raw);assert(raw.includes('AntonNeon.event(2'));assert(raw.includes('AntonNeon.paint'));}
console.log('NEON: event counters, hold state and actual agent hook syntax qualified');
