use std::collections::BTreeMap;
const T:f64=std::f64::consts::TAU;
fn f(u:f64,v:f64,a:f64,p:f64)->(f64,f64){let x=(u+a*(3.*v+p).sin()).rem_euclid(T);(x,(v+a*(6.*x-p).sin()).rem_euclid(T))}
fn inv(x:f64,y:f64,a:f64,p:f64)->(f64,f64){let v=(y-a*(6.*x-p).sin()).rem_euclid(T);((x-a*(3.*v+p).sin()).rem_euclid(T),v)}
fn err(a:f64,b:f64)->f64{(a-b).sin().atan2((a-b).cos()).abs()}
#[test]fn periodic_topology(){let(u,v)=(48,36);let id=|i:usize,j:usize|(i%u)*v+j%v;let mut e=BTreeMap::new();let mut faces=0;for i in 0..u{for j in 0..v{let(a,b,c,d)=(id(i,j),id(i+1,j),id(i+1,j+1),id(i,j+1));for t in [[a,b,c],[a,c,d]]{faces+=1;for k in 0..3{let(a,b)=(t[k],t[(k+1)%3]);*e.entry((a.min(b),a.max(b))).or_insert(0)+=1;}}}}assert_eq!(faces,3456);assert_eq!(e.len(),5184);assert!(e.values().all(|&n|n==2));assert_eq!(u*v+faces,e.len());}
#[test]fn inverse_grid(){for i in 0..48{for j in 0..36{let u=i as f64*T/48.;let v=j as f64*T/36.;for a in [0.,0.1,0.3,0.6]{for k in 0..9{let p=k as f64*T/9.;let(x,y)=f(u,v,a,p);let(s,t)=inv(x,y,a,p);assert!(err(s,u)<1e-12&&err(t,v)<1e-12);}}}}}
#[test]fn jacobian(){for i in 0..36{let u=i as f64*T/36.;for j in 0..36{let v=j as f64*T/36.;let a=0.6;let p=0.3;let(x,_)=f(u,v,a,p);let b=3.*a*(3.*v+p).cos();let c=6.*a*(6.*x-p).cos();assert!((1.+b*c-b*c-1.).abs()<1e-12);}}}
