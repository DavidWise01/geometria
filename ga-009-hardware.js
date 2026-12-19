"use strict";
// Browser model. Each returned row is the observable state after a rising edge.
const Chip = (() => {
  const Q=2**28,S=2**16;
  const defaults=[-.8,.156,.2,.1,3,60,0];
  function encode([a,b,u,v,n,t,d]){
    const fixed=[a,b,u,v].map(x=>Math.round(x*Q));
    if(![a,b,u,v].every(Number.isFinite)||![n,t,d].every(Number.isInteger)||
       n<1||n>8||t<0||t>360||Math.abs(d)>180||fixed.some(x=>Math.abs(x)>2*Q)||
       BigInt(fixed[0])**2n+BigInt(fixed[1])**2n>4n*BigInt(Q)**2n)
      throw RangeError("Check c within radius 2, seed components within ±2 and integer angle controls.");
    return [...fixed,n,t,d];
  }
  function jacobi(x,y,z){
    const mul=(a,b)=>Math.floor(a*b/S);
    return [mul(x,-46341),mul(y,46341),0,mul(x,-26755),mul(y,-26755),mul(z,53510),
      mul(x,37837),mul(y,37837),mul(z,37837)];
  }
  function* clock([a,b,u,v,n,t,d]){
    const A={r:0,i:0,k:0,e:0},B={r:u,i:v,k:0,e:0};
    const phase=([0,0,1,1,2,3,5,8,13][n]*t+d+360)%360;
    function advance(w){
      if(w.e)return;
      const r=BigInt(w.r),i=BigInt(w.i);
      if(r*r+i*i>(4n<<56n)) w.e=1;
      else if(w.k<96){
        w.r=Number((r*r-i*i)>>28n)+a;
        w.i=Number((r*i)>>27n)+b;
        w.k++;
      }
    }
    let x=0,y=0,z=0;
    for(let edge=1;edge<=100;edge++){
      if(edge===2) z=Math.round(S*Math.sin(phase*Math.PI/180));
      if(edge>=2&&edge<=98){advance(A);advance(B)}
      if(edge===99){x=Math.round(A.k*S/96);y=Math.round(B.k*S/96)}
      yield {edge,ar:A.r,ai:A.i,br:B.r,bi:B.i,ka:A.k,kb:B.k,ea:A.e,eb:B.e,
        x,y,z,basis:jacobi(x,y,z),busy:+(edge<100),done:+(edge===100)};
    }
  }
  function trace(inputs){
    return Array.from(clock(inputs));
  }
  function pack(values,widths){
    return values.reduce((acc,value,i)=>(acc<<BigInt(widths[i]))|BigInt.asUintN(widths[i],BigInt(value)),0n);
  }
  function packet(inputs,r){
    return pack([...inputs,r.ea,r.eb,r.ka,r.kb,r.x,r.y,r.z,...r.basis],
      [32,32,32,32,4,9,10,1,1,7,7,...Array(12).fill(18)]).toString(16).padStart(96,"0");
  }
  function vcd(rows){
    const fields={busy:1,done:1,ea:1,eb:1,edge:7,ka:7,kb:7,ar:32,ai:32,br:32,bi:32,x:18,y:18,z:18};
    const list=Object.entries(fields);
    let s="$comment Browser reference, arbitrary 2 ns period. $end\n$timescale 1ns $end\n$scope module hotel $end\n$var wire 1 ! clk $end\n";
    list.forEach(([name,bits],i)=>s+="$var wire "+bits+" "+String.fromCharCode(65+i)+" "+name+" $end\n");
    s+="$upscope $end\n$enddefinitions $end\n";
    rows.forEach((r,i)=>{
      s+="#"+(i*2)+"\n0!\n#"+(i*2+1)+"\n1!\n";
      list.forEach(([name,bits],j)=>{
        const v=BigInt.asUintN(bits,BigInt(r[name])).toString(2).padStart(bits,"0");
        s+=(bits===1?v:"b"+v+" ")+String.fromCharCode(65+j)+"\n";
      });
    });
    return s;
  }
  return {encode,clock,trace,pack,packet,vcd,defaults,Q,S};
})();
if(typeof module!=="undefined")module.exports=Chip;
