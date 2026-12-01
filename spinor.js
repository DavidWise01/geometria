"use strict";
const c=document.getElementById("c"),ctx=c.getContext("2d"),theta=document.getElementById("theta"),phi=document.getElementById("phi"),phase=document.getElementById("phase"),stats=document.getElementById("stats");
const rad=Math.PI/180;
function project(x,y,z){return [450+200*(x*.8660254038-y*.5),280+200*(x*.25+y*.4330127019-z*.8660254038)];}
function point(t,p){return project(Math.sin(t)*Math.cos(p),Math.sin(t)*Math.sin(p),Math.cos(t));}
function line(f){ctx.beginPath();for(let i=0;i<=144;i++){const p=f(i/144);if(i===0)ctx.moveTo(...p);else ctx.lineTo(...p);}ctx.stroke();}
function draw(){const t=Number(theta.value)*rad,p=Number(phi.value)*rad,g=Number(phase.value)*rad/2;
const a=Math.cos(t/2)*Math.cos(g),b=Math.cos(t/2)*Math.sin(g),d=Math.sin(t/2)*Math.cos(p+g),e=Math.sin(t/2)*Math.sin(p+g);
const v=[2*(a*d+b*e),2*(a*e-b*d),a*a+b*b-d*d-e*e];
ctx.clearRect(0,0,c.width,c.height);ctx.strokeStyle="#71849a88";ctx.lineWidth=1;
for(let j=1;j<12;j++)line(s=>point(Math.PI*j/12,2*Math.PI*s));
for(let j=0;j<12;j++)line(s=>point(Math.PI*s,Math.PI*j/6));
const end=project(...v);ctx.strokeStyle="#c084fc";ctx.lineWidth=4;ctx.beginPath();ctx.moveTo(450,280);ctx.lineTo(...end);ctx.stroke();ctx.fillStyle="#ffad58";ctx.beginPath();ctx.arc(...end,7,0,2*Math.PI);ctx.fill();
stats.textContent="Spinor: ("+[a,b,d,e].map(x=>x.toFixed(6)).join(", ")+")\nBloch: ("+v.map(x=>x.toFixed(6)).join(", ")+")\nNorm residual: "+Math.abs(a*a+b*b+d*d+e*e-1).toExponential(3)+" · P(0): "+(100*(a*a+b*b)).toFixed(2)+"%";
}
for(const e of [theta,phi,phase])e.addEventListener("input",draw);draw();
