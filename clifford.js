"use strict";
const c=document.getElementById("c"),ctx=c.getContext("2d"),rot=document.getElementById("rot"),tilt=document.getElementById("tilt"),stats=document.getElementById("stats");
const tau=2*Math.PI,s=Math.SQRT1_2;
function draw(){
 const a=Number(rot.value)*tau/360,b=Number(tilt.value)*tau/360;
 let error=0;
 function point(u,v){
  const x=s*Math.cos(u),y=s*Math.sin(u),z=s*Math.cos(v),w=s*Math.sin(v);
  const X=x*Math.cos(a)-w*Math.sin(a),W=x*Math.sin(a)+w*Math.cos(a);
  error=Math.max(error,Math.abs(X*X+y*y+z*z+W*W-1));
  return [450+260*X,280+260*(y*Math.sin(b)-z*Math.cos(b))];
 }
 ctx.clearRect(0,0,c.width,c.height);
 function loop(f,color,width){ctx.beginPath();for(let i=0;i<=144;i++){const p=f(tau*i/144);if(i===0)ctx.moveTo(...p);else ctx.lineTo(...p);}ctx.strokeStyle=color;ctx.lineWidth=width;ctx.stroke();}
 for(let j=0;j<36;j++)loop(u=>point(u,tau*j/36),"#65798b88",0.7);
 for(let i=0;i<48;i++)loop(v=>point(tau*i/48,v),"#65798b88",0.7);
 loop(u=>point(u,0),"#c084fc",2.5);loop(v=>point(0,v),"#ffad58",2.5);
 stats.textContent="4D squared norm = 1 · maximum sampled residual "+error.toExponential(3)+" · 48 × 36 mesh";
}
rot.addEventListener("input",draw);tilt.addEventListener("input",draw);draw();
