const triples=[[1,2,3,1],[1,4,5,1],[1,6,7,1],[2,4,6,1],[2,5,7,-1],[3,4,7,-1],[3,5,6,-1]];
const all=[1,2,3,4,5,6,7], phi=new Map(triples.map(t=>[t.slice(0,3).join(''),t[3]]));
const comp=a=>all.filter(x=>!a.includes(x));
const sign=a=>a.reduce((s,x,i)=>s*((a.slice(i+1).filter(y=>y<x).length%2)?-1:1),1);
const psi=new Map(triples.map(t=>{const a=t.slice(0,3),b=comp(a);return [b.join(''),t[3]*sign([...a,...b])]}));
let n=0,cal=0;
function check(x){if(!x)throw Error('assertion failed');n++}
for(let i=1;i<=7;i++)for(let j=i+1;j<=7;j++)for(let k=j+1;k<=7;k++){
 const a=[i,j,k],b=comp(a),p=phi.get(a.join(''))||0,q=psi.get(b.join(''))||0;
 check(Math.abs(p)<=1);check(Math.abs(q)<=1);check(q===p*sign([...a,...b]));check(p===q*sign([...b,...a]));if(p)cal++;
}
for(let i=1;i<=7;i++)for(let j=i+1;j<=7;j++)check(triples.filter(t=>t.slice(0,3).includes(i)&&t.slice(0,3).includes(j)).length===1);
check(cal===7);check(psi.size===7);
const result={assertions:n,calibrated:cal,uncalibrated:35-cal,dual:[...psi]};console.log(result);
