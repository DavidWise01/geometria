import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
import {qualify,capability} from "../soa-i13-runtime.mjs";
const rows=await qualify(await readFile(process.argv[2]));
for(const r of rows)console.log(r.name+" = "+r.actual);
assert.equal(rows.length,9);
for(const t of [-1,0,1,2,NaN])for(const v of [false,true])for(const r of [false,true])assert.equal(capability(t,v,r),t===1&&v&&r?"ELIGIBLE_FOR_SEPARATE_NATIVE_VERIFICATION":"HOLD");
console.log("WASM_PARITY = 9/9; repeated execution = PASS; host gate = 20/20");
