const $=id=>document.getElementById(id);
const canvas=$("canvas"),ctx=canvas.getContext("2d");
let running=!matchMedia("(prefers-reduced-motion: reduce)").matches,angle=0,busy=false;
const records=[],cap=1024;
function fib(n){const a=[0n,1n];for(let i=2;i<=n;i++)a.push(a[i-1]+a[i-2]);return a.slice(0,n+1)}
function squares(n){const f=fib(n),s=[{x:0,y:0,k:1,d:0}];let l=0,t=0,r=1,b=1;
 for(let i=2;i<=n;i++){const k=Number(f[i]),d=(i-2)%4;let x,y;
 if(d===0){x=r;y=t;r+=k}
 else if(d===1){x=l;y=t-k;t-=k}
 else if(d===2){x=l-k;y=t;l-=k}
 else{x=l;y=b;b+=k}
 s.push({x,y,k,d});
 }return {s,l,t,r,b}}
function draw(){const n=Number($("n").value),seed=Number($("seed").value);const {s,l,t,r,b}=squares(n);const w=canvas.clientWidth,h=canvas.clientHeight,dpr=Math.min(devicePixelRatio||1,2);
 if(canvas.width!==Math.round(w*dpr)||canvas.height!==Math.round(h*dpr)){canvas.width=Math.round(w*dpr);canvas.height=Math.round(h*dpr)}
 ctx.setTransform(dpr,0,0,dpr,0,0);ctx.fillStyle="#080a13";ctx.fillRect(0,0,w,h);
 ctx.save();ctx.translate(w/2,h/2);ctx.rotate(angle);const scale=Math.min(w,h)*.83/Math.hypot(r-l,b-t);ctx.scale(scale,scale);ctx.translate(-(l+r)/2,-(t+b)/2);
 s.forEach(({x,y,k,d},i)=>{const hue=(seed+i*37)%360;ctx.fillStyle="hsla("+hue+",85%,55%,.10)";ctx.strokeStyle="hsl("+hue+",90%,70%)";ctx.lineWidth=1.5/scale;ctx.fillRect(x,y,k,k);ctx.strokeRect(x,y,k,k);
 const corners=[[x,y+k,Math.PI*1.5,Math.PI*2],[x,y+k,Math.PI*1.5,Math.PI*2],[x+k,y+k,Math.PI,Math.PI*1.5],[x+k,y,Math.PI*.5,Math.PI],[x,y,0,Math.PI*.5]];
 const c=corners[i===0?0:d+1];ctx.beginPath();ctx.arc(c[0],c[1],k,c[2],c[3]);ctx.stroke();
 });ctx.restore();if(running)angle+=.002;requestAnimationFrame(draw)}
function update(){const n=Number($("n").value),f=fib(n+1);$("golden").textContent="Ratio "+(Number(f[n+1])/Number(f[n])).toFixed(9)+" · Cassini "+(f[n+1]*f[n-1]-f[n]*f[n]);$("depth").textContent=n;$("values").textContent="F("+n+") = "+f[n]+" · "+n+" indexed squares";}
$("n").oninput=update;$("motion").onclick=()=>{running=!running;$("motion").textContent=running?"Pause rotation":"Resume rotation"};
$("motion").textContent=running?"Pause rotation":"Resume rotation";
$("generate").onclick=()=>{$("seed").value=(Number($("seed").value)+137)%361};
const hex=b=>Array.from(b,x=>x.toString(16).padStart(2,"0")).join("");
const unhex=s=>Uint8Array.from(s.match(/../g)||[],x=>parseInt(x,16));
async function digest(index,n,value,previous){const prefix=new TextEncoder().encode("GA002\\0"),b=new Uint8Array(prefix.length+24+32);b.set(prefix);const d=new DataView(b.buffer);d.setBigUint64(prefix.length,BigInt(index));d.setBigUint64(prefix.length+8,BigInt(n));d.setBigUint64(prefix.length+16,BigInt(value));b.set(unhex(previous),prefix.length+24);return hex(new Uint8Array(await crypto.subtle.digest("SHA-256",b)))}
function render(message){$("status").textContent=message+" · "+records.length+" / "+cap;$("log").textContent=JSON.stringify(records.slice(-3),null,2)}
async function exclusive(fn){if(busy)return;busy=true;$("append").disabled=$("verify").disabled=true;try{await fn()}catch(e){render("HOLD: "+e.message)}finally{busy=false;$("append").disabled=$("verify").disabled=false}}
$("append").onclick=()=>exclusive(async()=>{if(records.length>=cap){render("HOLD: capacity");return}const index=records.length,n=Number($("n").value),value=fib(n)[n].toString(),previous=records.at(-1)?.digest||"0".repeat(64);const hash=await digest(index,n,value,previous);records.push({index,n,value,previous,digest:hash});render("Appended")});
$("verify").onclick=()=>exclusive(async()=>{let prev="0".repeat(64);for(let i=0;i<records.length;i++){const r=records[i];if(r.index!==i||r.previous!==prev||r.value!==fib(r.n)[r.n].toString()||r.digest!==await digest(i,r.n,r.value,prev))throw Error("invalid receipt "+i);prev=r.digest}render("Verified local chain")});
$("export").onclick=()=>{const url=URL.createObjectURL(new Blob([JSON.stringify(records,null,2)],{type:"application/json"}));const a=document.createElement("a");a.href=url;a.download="GA002-ledger.json";a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)};
update();draw();
