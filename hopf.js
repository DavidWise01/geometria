"use strict";
const c=document.getElementById("c"),ctx=c.getContext("2d"),count=document.getElementById("count"),rot=document.getElementById("rot"),stats=document.getElementById("stats");
const tau=2*Math.PI,s=Math.SQRT1_2;
function draw(){
 const n=Number(count.value),angle=Number(rot.value)*tau/360;let error=0;
 ctx.clearRect(0,0,c.width,c.height);
 for(let j=0;j<n;j++){
 const l=tau*j/n;ctx.beginPath();
 for(let i=0;i<=240;i++){
 const t=tau*i/240,a=s*Math.cos(t+l),b=s*Math.sin(t+l),d=s*Math.cos(t),e=s*Math.sin(t);
 const h=[2*(a*d+b*e),2*(b*d-a*e),a*a+b*b-d*d-e*e];
 error=Math.max(error,Math.abs(h[0]-Math.cos(l)),Math.abs(h[1]-Math.sin(l)),Math.abs(h[2]));
 const x=a/(1-e),y=b/(1-e),z=d/(1-e);
 const X=x*Math.cos(angle)-z*Math.sin(angle),Z=x*Math.sin(angle)+z*Math.cos(angle);
 const px=450+105*X,py=280+105*(y*.85-Z*.52);
 if(i===0)ctx.moveTo(px,py);else ctx.lineTo(px,py);
 }
 ctx.strokeStyle="hsl("+((j*270/n+30)%360)+" 85% 70%)";ctx.lineWidth=1.6;ctx.stroke();
 }
 stats.textContent=n+" distinct equatorial fibers · maximum base-coordinate residual "+error.toExponential(3);
}
count.addEventListener("input",draw);rot.addEventListener("input",draw);draw();
