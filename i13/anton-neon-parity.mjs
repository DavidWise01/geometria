import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import vm from 'node:vm';
const ctx={window:{},matchMedia:()=>({matches:false})};vm.createContext(ctx);vm.runInContext(await readFile('anton-neon.js','utf8'),ctx);
const n=ctx.window.AntonNeon,labels=[],g={save(){},restore(){},beginPath(){},ellipse(){},arc(){},fill(){},stroke(){},fillText(s){labels.push(s)}};
n.paint(g,0,900,460);assert(labels.includes('OBSERVE 0'));assert(labels.includes('EXECUTE 0'));assert(labels.includes('RETAIN 0'));
assert.equal(n.state().bits,'000');assert.equal(n.state().cell,13);assert.equal(n.cells.length,27);for(let i=0;i<27;i++){assert.equal(n.index(n.cells[i]),i);assert.equal(n.index(Array.from(n.cells[i],x=>-x)),26-i);}assert.throws(()=>n.index([0,0,2]));for(let d=1;d<=360;d++)assert.equal(n.sector(d),Math.floor((d-1)/120));assert.throws(()=>n.sector(0));assert.throws(()=>n.sector(361));n.event(0,'READ');assert.equal(n.state().bits,'100');assert.equal(n.state().cell,4);n.event(1,'VALIDATED');assert.equal(n.state().bits,'110');assert.equal(n.state().cell,13);n.event(2,'RETAINED');assert.equal(n.state().bits,'111');assert.equal(n.state().cell,22);assert.equal(n.state().polarity,'WHITE');n.paint(g,1,900,460);for(const s of ['OBSERVE 1','EXECUTE 1','RETAIN 1','RETAINED'])assert(labels.includes(s));
n.fail('HOLD');n.paint(g,2,900,460);assert.equal(labels.at(-1),'HOLD');assert.equal(n.state().hold,true);n.event(0,'NEXT');assert.equal(n.state().bits,'100');assert.equal(n.state().hold,false);assert.throws(()=>n.event(3,'INVALID'));
for(const p of ['anton-agent.js','soa.js']){const raw=await readFile(p,'utf8');new vm.Script(raw);assert(raw.includes('AntonNeon.event(2'));assert(raw.includes('AntonNeon.paint'));}
console.log('NEON: event counters, hold state and actual agent hook syntax qualified');
