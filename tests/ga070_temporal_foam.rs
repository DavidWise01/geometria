const T:f64=std::f64::consts::TAU;
type P=[f64;2];
fn f([u,v]:P,a:f64,p:f64)->P{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn inv([x,y]:P,a:f64,p:f64)->P{let v=(y-a*(6.*x-p).sin()).rem_euclid(T);[(x-a*(3.*v+p).sin()).rem_euclid(T),v]}
fn err(a:P,b:P)->f64{a.into_iter().zip(b).map(|(x,y)|(x-y).sin().atan2((x-y).cos()).abs()).fold(0.,f64::max)}
fn schedule(seed:u32)->Vec<f64>{let s=seed.wrapping_mul(1664525).wrapping_add(1013904223) as f64/4294967296.*T;(0..360).map(|k|T*k as f64/360.+s).collect()}
#[test]fn complete_history(){for seed in [0,369,2026]{let h=schedule(seed);for a in [0.,0.001,0.005]{for i in 0..48{for j in 0..36{let z=[i as f64*T/48.,j as f64*T/36.];let q=h.iter().fold(z,|v,&p|f(v,a,p));let r=h.iter().rev().fold(q,|v,&p|inv(v,a,p));assert!(err(z,r)<1e-9);}}}}}
#[test]fn wrong_chronology(){let h=schedule(369);let z=[0.4,0.7];let q=h.iter().fold(z,|v,&p|f(v,0.005,p));let r=h.iter().fold(q,|v,&p|inv(v,0.005,p));assert!(err(z,r)>1e-5);}
#[test]fn zero_amplitude(){let z=[0.4,0.7];let h=schedule(369);let q=h.iter().fold(z,|v,&p|f(v,0.,p));assert!(err(z,q)<1e-12);}
#[test]fn seed_reproducibility(){assert_eq!(schedule(369),schedule(369));assert_ne!(schedule(369),schedule(370));assert_eq!(schedule(369).len(),360);}
