import {readFile} from 'node:fs/promises';
import {persistent} from '../soa-string11m-persistent.mjs';
import {genesis} from '../soa-string11m-temporal.mjs';
const [path,dir,module,count,head]=process.argv.slice(2);
try{const m=await persistent(dir,await readFile(path),module,[],await genesis());const v=await m.verify(Number(count),head);console.log(JSON.stringify(v));}catch(e){console.error('HOLD: '+e.message);process.exitCode=2;}
