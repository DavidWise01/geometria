const $=id=>document.getElementById(id),canvas=$("surface"),ctx=canvas.getContext("2d");
let values=[3,0,0,0,3,0,0,0,3],seed=19,angle=.45,running=!matchMedia("(prefers-reduced-motion: reduce)").matches,busy=false;
const records=[],cap=1024,genesis="0".repeat(64);
const names=["ux","uy","uz","vx","vy","vz","wx","wy","wz"];
for(let i=0;i<9;i++){const l=document.createElement("label"),o=document.createElement("output"),s=document.createElement("input");l.textContent=names[i]+" ";o.id="o"+i;s.id=names[i];s.type="range";s.min=-5;s.max=5;s.step=1;s.value=values[i];s.oninput=()=>{values[i]=Number(s.value);update()};l.append(o,s);$("controls").append(l)}
$("controls").style.display="grid";$("controls").style.gridTemplateColumns="repeat(3,minmax(0,1fr))";$("controls").style.gap="4px 12px";
function vol(v){const [a,b,c,d,e,f,g,h,i]=v.map(BigInt);return a*(e*i-f*h)-b*(d*i-f*g)+c*(d*h-e*g)}
function vertices(v){return Array.from({length:8},(_,k)=>Array.from({length:3},(_,j)=>(k&1?v[j]:0)+(k&2?v[j+3]:0)+(k&4?v[j+6]:0)))}
const edges=Array.from({length:8},(_,k)=>[1,2,4].filter(bit=>!(k&bit)).map(bit=>[k,k|bit])).flat();
const faces=[[0,1,3,2],[4,5,7,6],[0,1,5,4],[2,3,7,6],[0,2,6,4],[1,3,7,5]];
function update(){names.forEach((n,i)=>{$(n).value=values[i];$("o"+i).textContent=values[i];$(n).setAttribute("aria-label",n+" = "+values[i])});const v=vol(values);$("result").textContent="V = "+v+" · |V| = "+(v<0n?-v:v);$("detail").textContent=(v>0n?"Positive":v<0n?"Negative":"Degenerate")+" orientation · 8 indexed vertices · 12 indexed edges"}
function frame(){const w=canvas.clientWidth,h=canvas.clientHeight,k=Math.min(devicePixelRatio||1,2);if(canvas.width!==Math.round(w*k)||canvas.height!==Math.round(h*k)){canvas.width=Math.round(w*k);canvas.height=Math.round(h*k)}ctx.setTransform(k,0,0,k,0,0);ctx.fillStyle="#080a12";ctx.fillRect(0,0,w,h);const p=vertices(values),mid=p[7].map(x=>x/2),scale=Math.min(w,h)/25;
const points=p.map(q=>{const [x,y,z]=q.map((x,i)=>x-mid[i]);const X=x*Math.cos(angle)+z*Math.sin(angle),Z=-x*Math.sin(angle)+z*Math.cos(angle),Y=y*Math.cos(.55)-Z*Math.sin(.55);return [w/2+X*scale,h/2-Y*scale,y*Math.sin(.55)+Z*Math.cos(.55)]});
const z=vol(values),color=z>0n?"#f2b46e":z<0n?"#b99bff":"#77ded8";
ctx.strokeStyle="#302b40";ctx.lineWidth=.6;for(let i=1;i<=5;i++){ctx.beginPath();ctx.arc(w/2,h/2,Math.min(w,h)*i/12,0,Math.PI*2);ctx.stroke()}
for(const face of faces.slice().sort((a,b)=>a.reduce((s,i)=>s+points[i][2],0)-b.reduce((s,i)=>s+points[i][2],0))){ctx.beginPath();face.forEach((i,j)=>j?ctx.lineTo(...points[i].slice(0,2)):ctx.moveTo(...points[i].slice(0,2)));ctx.closePath();ctx.fillStyle=color+"18";ctx.fill();ctx.strokeStyle=color+"60";ctx.stroke()}
for(const [a,b] of edges){ctx.beginPath();ctx.moveTo(...points[a].slice(0,2));ctx.lineTo(...points[b].slice(0,2));ctx.strokeStyle=a===0?({1:"#ffa667",2:"#b99bff",4:"#77ded8"}[b]):color;ctx.lineWidth=a===0?2.8:1.4;ctx.stroke()}
points.forEach((q,i)=>{ctx.beginPath();ctx.arc(q[0],q[1],3,0,2*Math.PI);ctx.fillStyle=color;ctx.fill();ctx.font="11px monospace";ctx.fillText(i.toString(2).padStart(3,"0"),q[0]+5,q[1]-5)});if(running)angle+=.005;requestAnimationFrame(frame)}
$("next").onclick=()=>{values=values.map((v,i)=>{seed=(seed*73+41+i)%997;return seed%11-5});update()};$("swap").onclick=()=>{values=[...values.slice(3,6),...values.slice(0,3),...values.slice(6)];update()};$("collapse").onclick=()=>{values=[...values.slice(0,6),...values.slice(0,3)];update()};$("motion").onclick=()=>{running=!running;$("motion").textContent=running?"Pause rotation":"Resume rotation"};$("motion").textContent=running?"Pause rotation":"Resume rotation";
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
async function hash(r){return hex(new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(JSON.stringify(["GA005",r.index,...r.operands,r.volume,r.previous])))))}
function render(msg){$("status").textContent=msg+" · "+records.length+" / "+cap;$("log").textContent=JSON.stringify(records.slice(-3),null,2)}
async function exclusive(fn){if(busy)return;busy=true;$("append").disabled=$("verify").disabled=true;try{await fn()}catch(e){render("HOLD: "+e.message)}finally{busy=false;$("append").disabled=$("verify").disabled=false}}
$("append").onclick=()=>exclusive(async()=>{if(records.length>=cap){render("HOLD: capacity");return}const operands=values.slice(),r={index:records.length,operands,volume:vol(operands).toString(),previous:records.at(-1)?.digest||genesis};r.digest=await hash(r);records.push(r);render("Appended")});
$("verify").onclick=()=>exclusive(async()=>{let p=genesis;for(let i=0;i<records.length;i++){const r=records[i];if(r.index!==i||r.previous!==p||r.volume!==vol(r.operands).toString()||r.digest!==await hash(r))throw Error("invalid receipt "+i);p=r.digest}render("Verified local chain")});
$("export").onclick=()=>{const url=URL.createObjectURL(new Blob([JSON.stringify(records,null,2)],{type:"application/json"}));const a=document.createElement("a");a.href=url;a.download="GA005-ledger.json";a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)};update();frame();
