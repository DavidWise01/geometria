"use strict";
const c=document.getElementById("c"),ctx=c.getContext("2d"),controls=["time","omega","gamma"].map(id=>document.getElementById(id)),stats=document.getElementById("stats");
const z=.4,r0=Math.sqrt(1-z*z);
function point(t,w,g){const r=r0*Math.exp(-g*t);return [r*Math.cos(w*t),r*Math.sin(w*t),z];}
function project([x,y,z]){return [450+210*(x*.8660254038-y*.5),280+210*(x*.25+y*.4330127019-z*.8660254038)];}
function draw(){const [T,w,g]=controls.map(e=>Number(e.value)/10);ctx.clearRect(0,0,c.width,c.height);ctx.strokeStyle="#91a6b988";ctx.lineWidth=1.2;for(const [rx,ry] of [[210,210],[210,70],[70,210]]){ctx.beginPath();ctx.ellipse(450,280,rx,ry,0,0,2*Math.PI);ctx.stroke();}
ctx.strokeStyle="#c084fc";ctx.lineWidth=2.5;ctx.beginPath();for(let i=0;i<=720;i++){const p=project(point(T*i/720,w,g));if(i===0)ctx.moveTo(...p);else ctx.lineTo(...p);}ctx.stroke();
for(const [t,color] of [[0,"#c084fc"],[T,"#ffad58"]]){ctx.fillStyle=color;ctx.beginPath();ctx.arc(...project(point(t,w,g)),7,0,2*Math.PI);ctx.fill();}
const b=point(T,w,g),r=Math.min(1,Math.hypot(...b)),l=[(1+r)/2,(1-r)/2],s=-l.reduce((a,x)=>a+(x>0?x*Math.log2(x):0),0);stats.textContent="t="+T.toFixed(1)+" · ω="+w.toFixed(1)+" · γ="+g.toFixed(1)+"\nPurity "+((1+r*r)/2).toFixed(6)+" · Entropy "+s.toFixed(6)+" bits · z="+z+" · Trace 1";}
controls.forEach(e=>e.addEventListener("input",draw));draw();