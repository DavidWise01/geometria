import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
const {instance}=await WebAssembly.instantiate(await readFile(process.argv[2]),{});
const x=instance.exports;
const expected=[100,399,198,197,496,295,294,693,892];
for(let pass=0;pass<3;pass++){
 x.i13_run();
 for(let i=0;i<9;i++){const n='F'+i;assert.equal(x['i13.kind.'+n].value,0);assert.equal(x['i13.state.'+n].value,1);assert.equal(x['i13.global.'+n].value,expected[i]);}
 assert.equal(x['i13.global.WINNER'].value,8);
 assert.equal(x['i13.global.ADAPT_OK'].value,1);
 x.i13_reset();
}
console.log('ADAPTIVE_SCORES = 27/27; WINNER = 8');
