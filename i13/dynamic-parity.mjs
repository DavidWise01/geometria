import {readFile,writeFile,mkdtemp,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {execFileSync} from "node:child_process";
import assert from "node:assert/strict";
import {invocation} from "../soa-i13-invoke.mjs";
const compiler=process.argv[2],core=await readFile("i13/anton_core.i13","utf8");
const base=[1,1,1,1,1,1,1,1,1,1,0,1,0,0];
const fixtures=[[base,1]];
for(let i=0;i<10;i++)for(const t of [-1,0]){let v=base.slice();v[i]=t;fixtures.push([v,t]);}
for(const [i,v,t] of [[10,1024,-1],[11,0,-1],[12,1,-1],[12,-1,0],[13,2,0]]){let x=base.slice();x[i]=v;fixtures.push([x,t]);}
const d=await mkdtemp(join(tmpdir(),"soa-i13-"));
try{for(const [v,want] of fixtures){const src=join(d,"invoke.i13"),wasm=join(d,"invoke.wasm");await writeFile(src,invocation(core,v));const log=execFileSync(compiler,["run",src],{encoding:"utf8"});assert(log.split(/\r?\n/).includes("SOA_RESULT = "+want));execFileSync(compiler,["build",src,"-o",wasm]);const {instance}=await WebAssembly.instantiate(await readFile(wasm),{});const x=instance.exports;x.i13_run();assert.equal(x["i13.kind.SOA_RESULT"].value,0);assert.equal(x["i13.state.SOA_RESULT"].value,1);assert.equal(x["i13.global.SOA_RESULT"].value,want);}
for(const bad of [[],[...base,1],base.map((x,i)=>i===0?"1":x),base.map((x,i)=>i===0?2:x),base.map((x,i)=>i===10?0.5:x),base.map((x,i)=>i===13?1026:x)])assert.throws(()=>invocation(core,bad));
console.log("DYNAMIC_NATIVE_WASM = "+fixtures.length+"/26; INVALID_CAPSULE = 6/6");
}finally{await rm(d,{recursive:true,force:true});}
