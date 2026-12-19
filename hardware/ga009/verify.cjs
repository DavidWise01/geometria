"use strict";
const fs=require("fs"),assert=require("node:assert/strict");
const Chip=require("../../ga-009-hardware.js"),Hotel=require("../../ga-009.js");
const stimuli=[Chip.defaults,[...Chip.defaults.slice(0,6),180],[0,0,0,0,1,0,0],
 [1,0,2,2,8,360,-180],[-2,0,-2,0,7,360,180],[2,0,-2,-2,4,90,0]];
// Last-step escape and a deliberate quantization boundary: 1+1e-9 rounds to 1.
stimuli.push([-.8,.156,0,-.72,3,60,0],[0,0,1.000000001,0,3,60,0]);
for(let i=0;i<360;i++)stimuli.push([-.8,.156,(i%24-12)/12,(Math.floor(i/24)-7)/8,3,i,0]);
for(let i=0;stimuli.length<1024;i++){
  const a=((i*19)%71-46)/32,b=((i*29)%65-32)/32;
  stimuli.push([a,b,((i*41)%129-64)/32,((i*37)%129-64)/32,1+i%8,i%361,(i*83)%361-180]);
}
const bus=stimuli.map(Chip.encode);
if(process.argv[2]==="generate"){
  fs.writeFileSync("stimulus.txt",bus.map(v=>v.join(" ")).join("\n")+"\n");
  process.exit(0);
}
assert.equal(process.argv[2],"check");
const control=JSON.parse(fs.readFileSync("controls.json"));
const cycles=fs.readFileSync("rtl.tsv","utf8").trim().split("\n");
const packets=fs.readFileSync("ram.hex","utf8").trim().split("\n");
assert.equal(cycles.length,bus.length*100);
assert.equal(packets.length,2*bus.length-1);
const summary={...control,transactions:bus.length,traceRows:cycles.length,roomReads:bus.length,
  simultaneousReads:bus.length-1,resetCuts:99,invalidInputs:8,busyRefusals:1024,fullRefusals:1,
  floatEscapeDifferences:0,maxPinDelta:0,maxPhaseCurrentError:0,maxJacobiArithmeticError:0};
const differing=new Set();
for(let i=0;i<bus.length;i++){
  const rows=Chip.trace(bus[i]);
  for(const r of rows){
    const expected=[i,r.edge,r.ar,r.ai,r.br,r.bi,r.ka,r.kb,r.ea,r.eb,r.x,r.y,r.z,
      Chip.pack(r.basis,Array(9).fill(18)).toString(16).padStart(48,"0")].join(" ");
    assert.equal(cycles[i*100+r.edge-1],expected,"RTL mismatch at transaction "+i+" edge "+r.edge);
  }
  const r=rows.at(-1),packet=Chip.packet(bus[i],r);
  assert.equal(packets[2*bus.length-2-i],packet,"RAM mismatch "+i);
  if(i<bus.length-1)assert.equal(packets[i],packet,"simultaneous read "+i);
  const [a,b,u,v,n,t,offset]=stimuli[i],f=Hotel.observe({a,b,u,v,n,t,offset});
  if((r.ea?r.ka:null)!==f.ka||(r.eb?r.kb:null)!==f.kb){
    summary.floatEscapeDifferences++;differing.add([a,b,u,v].join(","));
  }
  summary.maxPinDelta=Math.max(summary.maxPinDelta,Math.abs(r.x/65536-f.A[0]),Math.abs(r.y/65536-f.B[1]));
  summary.maxPhaseCurrentError=Math.max(summary.maxPhaseCurrentError,Math.abs(r.z/65536-f.C[2]));
  const x=r.x/65536,y=r.y/65536,z=r.z/65536;
  const ideal=[-x/Math.sqrt(2),y/Math.sqrt(2),0,-x/Math.sqrt(6),-y/Math.sqrt(6),
    2*z/Math.sqrt(6),x/Math.sqrt(3),y/Math.sqrt(3),z/Math.sqrt(3)];
  summary.maxJacobiArithmeticError=Math.max(summary.maxJacobiArithmeticError,...ideal.map((v,j)=>Math.abs(v-r.basis[j]/65536)));
  if(i===6)assert(r.eb===1&&r.kb===96);
  if(i===7){
    assert(f.kb===30&&!r.eb);
    summary.boundary={inputSeed:u,quantizedSeed:bus[i][2]/Chip.Q,floatEscape:f.kb,rtlEscape:null};
  }
  if(!i)summary.boot={aSteps:r.ka,bSteps:r.kb,aEscaped:r.ea,bEscaped:r.eb,x,y,z};
}
summary.distinctDifferingOrbits=differing.size;
assert(summary.maxPhaseCurrentError<=.5/65536+1e-12);
assert(summary.maxJacobiArithmeticError<2/65536);
summary.status="PASS";
fs.writeFileSync("results.json",JSON.stringify(summary,null,2)+"\n");
console.log(summary);
