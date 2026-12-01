"use strict";
const data=[["He-3",-32.436],["Ne-21",-3.363],["Kr-83",-1.644],["Xe-129",-11.860],["Xe-131",3.516]];
function frequency(i,b){return Number.isInteger(i)&&i>=0&&i<data.length&&Number.isFinite(b)&&b>=0&&b<=100?Math.abs(data[i][1])*b:null;}
if(typeof document==="undefined"){const a=require("node:assert/strict");for(let i=0;i<5;i++)for(let j=0;j<=1000;j++){const b=j/100;a.ok(Math.abs(frequency(i,b/2)*2-frequency(i,b))<1e-12);a.equal(frequency(i,b),Math.abs(data[i][1])*b);}for(const b of [-1,101,NaN,Infinity])a.equal(frequency(0,b),null);a.equal(frequency(5,1),null);console.log("GA-025R Larmor model PASS");}else{
const c=document.getElementById("c"),ctx=c.getContext("2d"),field=document.getElementById("field"),stats=document.getElementById("stats");
function draw(){const b=Number(field.value)/100;ctx.clearRect(0,0,900,460);ctx.font="18px monospace";data.forEach(([s,g],i)=>{const y=55+i*76,f=frequency(i,b);ctx.fillStyle="#aabbd0";ctx.fillText(s,25,y+20);ctx.fillStyle=g<0?"#c084fc":"#ffad58";ctx.fillRect(150,y,600*f/324.36,27);ctx.fillText(f.toFixed(3)+" MHz",155+600*f/324.36,y+20);});stats.textContent="B = "+b.toFixed(2)+" T\n"+data.map(([s,g],i)=>s+": "+frequency(i,b).toFixed(3)+" MHz; signed gamma/2pi "+g+" MHz/T").join("\n");}
field.oninput=draw;draw();}
