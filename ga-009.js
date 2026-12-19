"use strict";
// GA-009 R1. An observation is built from one input snapshot.
const Hotel = (() => {
  const limit=96, tau=2*Math.PI, cap=1024;
  function escape(x,y,a,b){
    // The chamber restricts |c| to <= 2, so radius 2 suffices.
    for(let k=0;k<=limit;k++){
      if(x*x+y*y>4) return k;
      const next=x*x-y*y+a;
      y=2*x*y+b; x=next;
    }
    return null;
  }
  function pair(n){
    if(!Number.isInteger(n)||n<1||n>8) throw RangeError("Index must be 1–8");
    let p=1,q=1;
    for(let i=1;i<n;i++) [p,q]=[q,p+q];
    return [p,q];
  }
  // Orthogonal change of basis, componentwise for three equal-weight points.
  function jacobi(A,B,C){
    const axis=(u,v,w,s)=>A.map((x,i)=>(u*x+v*B[i]+w*C[i])/Math.sqrt(s));
    return {rho:axis(-1,1,0,2),lambda:axis(-1,-1,2,6),center:axis(1,1,1,3)};
  }
  function freeze(o){
    if(o && typeof o==="object"){Object.values(o).forEach(freeze);Object.freeze(o)}
    return o;
  }
  function observe({a,b,u,v,n,t,offset}){
    if(![a,b,u,v,t,offset].every(Number.isFinite)||Math.hypot(a,b)>2||
       Math.abs(u)>2||Math.abs(v)>2||t<0||t>360||Math.abs(offset)>180)
      throw RangeError("Outside chamber bounds");
    const [p,q]=pair(n);
    const ka=escape(0,0,a,b),kb=escape(u,v,a,b);
    const phase=((q-p)*t+offset)*tau/360;
    const x=(ka??limit)/limit, y=(kb??limit)/limit,z=Math.sin(phase);
    const A=[x,0,0], B=[0,y,0], C=[0,0,z];
    return freeze({input:{a,b,u,v,n,t,offset},p,q,ka,kb,phase,A,B,C,...jacobi(A,B,C)});
  }
  // Physical storage is append-only. Room numbers are ages, newest first.
  function hotel(max=cap){
    if(!Number.isSafeInteger(max)||max<1||max>cap)throw RangeError("Room capacity");
    const log=[];
    return {
      admit(input){
        if(log.length>=max)throw RangeError("Hotel full. Export the session before starting a new one.");
        const entry=freeze({id:log.length+1,state:observe(input)});
        log.push(entry);return entry;
      },
      read(room){
        if(!Number.isSafeInteger(room)||room<0||room>=log.length)throw RangeError("Empty room");
        return log[log.length-1-room];
      },
      get size(){return log.length},
      history:()=>log.slice()
    };
  }
  function qualify(){
    let checks=0, samples=0, maxNormError=0, maxInverseError=0, refusals=0;
    function check(pass,label){checks++;if(!pass)throw Error(label)}
    function refuse(f){let ok=false;try{f()}catch(e){ok=e instanceof RangeError}check(ok,"refusal");refusals++}
    const expected=[[1,1],[1,2],[2,3],[3,5],[5,8],[8,13],[13,21],[21,34]];
    const phases=[0,1,0,-1];
    check(escape(0,0,0,0)===null,"fixed point");
    check(escape(0,0,-1,0)===null,"period two");
    check(escape(0,0,-2,0)===null,"boundary");
    check(escape(0,0,1,0)===3,"critical escape");
    check(escape(1.5,0,0,0)===1,"Julia exterior");
    const h=hotel(),original=[];
    for(let n=1;n<=8;n++){
      const [p,q]=expected[n-1];
      check(pair(n).join()===expected[n-1].join(),"Fibonacci clock");
      for(let i=0;i<144;i++){
        const t=360*i/144, offset=90*(i%4-2);
        const input={n,t,offset,a:1.7*Math.cos(t*tau/360),b:.55*Math.sin(t*tau/360),
                     u:Math.cos(i*.31),v:Math.sin(i*.27)};
        const s=observe(input);samples++;
        const {A,B,C,rho,lambda,center}=s;
        check(A[1]===0&&A[2]===0&&B[0]===0&&B[2]===0&&C[0]===0&&C[1]===0,"axis pins");
        check(A[0]>=0&&A[0]<=1&&B[1]>=0&&B[1]<=1&&Math.abs(C[2])<=1,"bounds");
        check(observe({...input,u:0,v:0}).kb===s.ka,"common c");
        const left=(q*t+offset)*Math.PI/180,right=p*t*Math.PI/180;
        check(Math.abs(C[2]-(Math.sin(left)*Math.cos(right)-Math.cos(left)*Math.sin(right)))<1e-12,"phase difference");
        check(Math.abs(observe({...input,t:360}).C[2]-phases[(i+2)%4])<1e-12,"phase closure");
        const norm=(...vs)=>vs.flat().reduce((sum,x)=>sum+x*x,0);
        const err=Math.abs(norm(A,B,C)-norm(rho,lambda,center));
        maxNormError=Math.max(maxNormError,err);check(err<1e-12,"orthogonality");
        for(let k=0;k<3;k++){
          const m=center[k]/Math.sqrt(3),d=rho[k]/Math.sqrt(2),e=lambda[k]/Math.sqrt(6);
          const delta=Math.max(Math.abs(m-d-e-A[k]),Math.abs(m+d-e-B[k]),Math.abs(m+2*e-C[k]));
          maxInverseError=Math.max(delta,maxInverseError);check(delta<1e-12,"inverse");
        }
        const shift=w=>w.map((x,k)=>x+[.75,-2,.25][k]);
        const moved=jacobi(shift(A),shift(B),shift(C));
        check(norm(...[rho,lambda].map((r,j)=>r.map((v,k)=>v-[moved.rho,moved.lambda][j][k])))<1e-24,"translation invariance");
        if(h.size<cap){
          const prev=h.size?h.read(0):null,entry=h.admit(input);original.push(entry);
          check(h.read(0)===entry&&(!prev||h.read(1)===prev),"room shift");
        }
      }
    }
    const seed=h.read(0).state.input;
    refuse(()=>h.admit(seed));
    for(const room of [-1,.5,cap])refuse(()=>h.read(room));
    for(const patch of [{a:3},{b:NaN},{u:Infinity},{v:-3},{t:-1},{n:0},{n:9},{offset:181}])
      refuse(()=>observe({...seed,...patch}));
    const empty=hotel();refuse(()=>empty.admit({...seed,n:1.1}));check(!empty.size,"atomic refusal");
    h.history().reverse().forEach((e,i)=>check(e===original[cap-i-1]&&h.read(i)===e&&Object.isFrozen(e.state.A),"ancestry"));
    return {revision:"GA-009 R1",status:"PASS",checks,samples,rooms:h.size,refusals,maxNormError,maxInverseError};
  }
  return {observe,hotel,limit,cap,pair,escape,qualify};
})();
if(typeof module!=="undefined"&&module.exports){
  module.exports=Hotel;
  if(require.main===module)console.log(JSON.stringify(Hotel.qualify(),null,2));
}
