"use strict";
// GA-008 R1. Positive windings on the embedded ring torus R=3, r=1.
const GA8 = (() => {
  const tau = 2 * Math.PI;
  function winding(p, q) {
    if (!Number.isInteger(p) || !Number.isInteger(q) || p < 1 || p > 48 || q < 1 || q > 36)
      throw new RangeError("Expected p in 1..48 and q in 1..36");
    let d = p, k = q;
    while (k) [d, k] = [k, d % k];
    return {p, q, d, a:p/d, b:q/d, period:tau/d};
  }

  // s is measured in radians of one primitive circuit.
  function angles({p, d, a, b}, j, s) {
    if (!Number.isInteger(j) || j < 0 || j >= d || !Number.isFinite(s))
      throw new RangeError("Invalid component or parameter");
    return [a*s, b*s + tau*j/p];
  }
  function point(w, j, s) {
    const [u,v] = angles(w,j,s), rho = 3 + Math.cos(v);
    return [rho*Math.cos(u), rho*Math.sin(u), Math.sin(v)];
  }
  // At u = 0 mod 2π, primitive parameter s = 2πk/a.
  function section(w, j) {
    return Array.from({length:w.a}, (_,k) => (w.q*k+j) % w.p);
  }

  function qualify() {
    let checks=0, pairs=0, coprime=0, components=0, sections=0, controls=0;
    let maxClosure=0, maxSurface=0;
    function check(ok, tag) {
      checks++;
      if (!ok) throw new Error("Check " + checks + " failed at " + tag);
    }
    const dist = (x,y) => Math.hypot(...x.map((v,i) => v-y[i]));
    for (let p=1;p<=48;p++) for (let q=1;q<=36;q++) {
      const w=winding(p,q), {d,a,b}=w, tag=p+","+q;
      pairs++;
      if (d===1) coprime++;
      let divisor=1;
      for (let i=1;i<=Math.min(p,q);i++) if (p%i===0 && q%i===0) divisor=i;
      check(divisor===d && a*d===p && b*d===q, tag+" reduction");
      // A return must occur at a major seam, t=2πk/p. Find the first.
      let first=1;
      while ((first*q)%p!==0) first++;
      check(first===a && Math.abs(tau*first/p-w.period)<1e-13, tag+" first return");
      const seen=new Set();
      for (let j=0;j<d;j++) {
        components++;
        const start=point(w,j,0), error=dist(start,point(w,j,tau));
        maxClosure=Math.max(error,maxClosure);
        check(error<1e-10, tag+" closure");
        for (const [k,m] of section(w,j).entries()) {
          sections++;
          check(!seen.has(m) && m%d===j, tag+" separate meridian classes");
          seen.add(m);
          const v=tau*m/p;
          check(dist(point(w,j,tau*k/a),[3+Math.cos(v),0,Math.sin(v)])<1e-10,
                tag+" 3D meridian");
        }
        for (let h=0;h<13;h++) {
          const s=tau*h/13, [x,y,z]=point(w,j,s);
          const rho=Math.hypot(x,y), u=Math.atan2(y,x), v=Math.atan2(z,rho-3);
          const residual=Math.abs(Math.hypot(rho-3,z)-1);
          maxSurface=Math.max(maxSurface,residual);
          check(residual<1e-10, tag+" torus");
          check(Math.abs(Math.sin((a*v-b*u-tau*j/d)/2))<1e-10,tag+" phase from xyz");
          check(dist([x,y,z],point(w,j,s+tau))<1e-10,tag+" repeated circuit");
        }
      }
      check(seen.size===p,tag+" complete meridian");
    }
    function reject(f) {
      let ok=false;
      try { f(); } catch(e) { ok=e instanceof RangeError; }
      check(ok,"domain refusal");
      controls++;
    }
    for (const [p,q] of [[0,1],[1,0],[49,1],[1,37],[1.5,2],[3,-1],[NaN,2],[1,Infinity]])
      reject(()=>winding(p,q));
    const w=winding(4,6);
    for (const j of [-1,0.5,2]) reject(()=>point(w,j,0));
    reject(()=>point(w,0,Infinity));
    check(section(w,0).join()==="0,2" && section(w,1).join()==="1,3","double trefoil");
    return {revision:"GA-008 R1",status:"PASS",checks,pairs,coprime,retraced:pairs-coprime,
      components,meridianPoints:sections,negativeControls:controls,
      tolerance:1e-10,maxClosure,maxSurface};
  }
  return {tau,winding,angles,point,section,qualify};
})();
if (typeof module !== "undefined" && module.exports) {
  module.exports=GA8;
  if (require.main===module) console.log(JSON.stringify(GA8.qualify(),null,2));
}
