"use strict";
const c=document.getElementById("c"),ctx=c.getContext("2d"),axis=document.getElementById("axis"),angle=document.getElementById("angle"),stats=document.getElementById("stats");
function mul(p,q){const [a,b,c,d]=p,[e,f,g,h]=q;return [a*e-b*f-c*g-d*h,a*f+b*e+c*h-d*g,a*g-b*h+c*e+d*f,a*h+b*g-c*f+d*e];}
function rotate(q,v){return mul(mul(q,[0,...v]),[q[0],-q[1],-q[2],-q[3]]).slice(1);}
function draw(){const t=Number(angle.value)*Math.PI/360,q=[Math.cos(t),0,0,0];q[Number(axis.value)+1]=Math.sin(t);const neg=q.map(x=>-x);
ctx.clearRect(0,0,c.width,c.height);let error=0;
function frame(r,cx,color){const p=Array.from({length:8},(_,k)=>{const v=Array.from({length:3},(_,j)=>(k>>j)&1?1:-1);const a=rotate(r,v),b=rotate(r.map(x=>-x),v);error=Math.max(error,...a.map((x,i)=>Math.abs(x-b[i])));return [cx+80*(a[0]+.45*a[2]),280+80*(a[1]-.35*a[2])];});ctx.strokeStyle=color;ctx.lineWidth=2;for(let k=0;k<8;k++)for(let j=0;j<3;j++)if(!(k&(1<<j))){ctx.beginPath();ctx.moveTo(...p[k]);ctx.lineTo(...p[k|(1<<j)]);ctx.stroke();}ctx.fillStyle=color;ctx.font="20px monospace";ctx.fillText(cx===225?"q":"−q",cx-10,65);}
frame(q,225,"#c084fc");frame(neg,675,"#ffad58");stats.textContent="q = ("+q.map(x=>x.toFixed(5)).join(", ")+")\nDouble-cover residual: "+error.toExponential(3)+" · squared norm "+q.reduce((a,x)=>a+x*x,0).toFixed(12);}
axis.addEventListener("change",draw);angle.addEventListener("input",draw);draw();
