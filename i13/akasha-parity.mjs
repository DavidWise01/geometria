import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {genesis,append} from '../soa-string11m-temporal.mjs';
import {operators} from '../soa-string11m.mjs';
import {akasha} from '../soa-string11m-akasha.mjs';
const bytes=await readFile(process.argv[2]),module=Buffer.from(await crypto.subtle.digest('SHA-256',bytes)).toString('hex');
const old=await append([],await genesis(),operators[0],1,2),original=JSON.stringify(old.history);
const m=await akasha(bytes,module,old.history,old.head);
let records=[],head=m.seed;
for(const n of [1,2,3]){const v=await m.extend(records,head,n,[21932,21932,21932]);records=v.records;head=v.frontier;}
assert.equal(records.length,14);const v=await m.verify(records,head);assert.equal(JSON.stringify(v.history.slice(0,1)),original);assert.equal(JSON.stringify(old.history),original);
for(const field of ['module','identities','witnesses','i','j','edge','operator','temporal','prior','digest']){const bad=structuredClone(records);bad[0][field]=null;await assert.rejects(()=>m.verify(bad,head));}
await assert.rejects(()=>m.verify(records.slice(0,-1),head));await assert.rejects(()=>m.extend(records,head,1,[1,2,1]));
await writeFile('soa-akasha-report.json',JSON.stringify({module,legacyHead:old.head,seed:m.seed,frontier:head,records,transitions:14,rejections:12,authority:'NONE'},null,2),{flag:'wx'});
console.log('AKASHA: 14 relational receipts; 12 rejection tests; original history unchanged');
