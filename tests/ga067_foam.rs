// GA-067: shared midpoint mesh and reversible radial twist.
use std::collections::BTreeMap;
type P=[f64;2];type F=[usize;3];
fn mesh(d:usize)->(Vec<P>,Vec<F>){let mut v=vec![[0.,0.]];for i in 0..6{let a=i as f64*std::f64::consts::PI/3.;v.push([0.9*a.cos(),0.9*a.sin()]);}let mut f:Vec<F>=(0..6).map(|i|[0,i+1,(i+1)%6+1]).collect();for _ in 0..d{let mut mid=BTreeMap::new();let mut next=Vec::new();for [a,b,c] in f{let mut m=|a:usize,b:usize|{let k=(a.min(b),a.max(b));*mid.entry(k).or_insert_with(||{let i=v.len();v.push([(v[a][0]+v[b][0])/2.,(v[a][1]+v[b][1])/2.]);i})};let x=m(a,b);let y=m(b,c);let z=m(c,a);next.extend([[a,x,z],[x,b,y],[z,y,c],[x,y,z]]);}f=next;}(v,f)}
fn twist(p:P,a:f64,t:f64)->P{let r=p[0].hypot(p[1]);let theta=p[1].atan2(p[0])+a*(std::f64::consts::TAU*r).sin()*t.sin();[r*theta.cos(),r*theta.sin()]}
#[test]fn topology(){for d in 0..=5{let (v,f)=mesh(d);let mut e=BTreeMap::new();for t in &f{for i in 0..3{let a=t[i];let b=t[(i+1)%3];*e.entry((a.min(b),a.max(b))).or_insert(0)+=1;}}assert_eq!(f.len(),6*4usize.pow(d as u32));assert_eq!(v.len()+f.len(),e.len()+1);assert_eq!(e.values().filter(|&&n|n==1).count(),6*2usize.pow(d as u32));assert!(e.values().all(|&n|n==1||n==2));}}
#[test]fn radial_inverse(){let(v,_)=mesh(4);for p in v{for a in [0.,0.3,0.6,1.2]{for t in [0.,0.5,1.,2.,3.,4.,5.,6.]{let q=twist(p,a,t);let r=twist(q,-a,t);assert!((p[0].hypot(p[1])-q[0].hypot(q[1])).abs()<1e-12);assert!((p[0]-r[0]).hypot(p[1]-r[1])<1e-12);}}}}
#[test]fn zero_amplitude(){let(v,_)=mesh(3);for p in v{let q=twist(p,0.,1.);assert!((p[0]-q[0]).hypot(p[1]-q[1])<1e-12);}}
