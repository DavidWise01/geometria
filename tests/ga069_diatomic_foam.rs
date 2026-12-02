const T:f64=std::f64::consts::TAU;
fn f([u,v]:[f64;2],a:f64,p:f64)->[f64;2]{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn inv([x,y]:[f64;2],a:f64,p:f64)->[f64;2]{let v=(y-a*(6.*x-p).sin()).rem_euclid(T);[(x-a*(3.*v+p).sin()).rem_euclid(T),v]}
fn err(a:[f64;2],b:[f64;2])->f64{a.into_iter().zip(b).map(|(x,y)|(x-y).sin().atan2((x-y).cos()).abs()).fold(0.,f64::max)}
#[test]fn both_orders(){for i in 0..48{for j in 0..36{let z=[i as f64*T/48.,j as f64*T/36.];for a in [0.,0.1,0.3,0.6]{for k in 0..9{let p=k as f64*T/9.;assert!(err(z,inv(f(z,a,p),a,p))<1e-12);assert!(err(z,f(inv(z,a,p),a,p))<1e-12);}}}}}
#[test]fn wrong_order(){let z=[0.4,0.7];let a=0.3;let p=0.2;assert!(err(z,f(f(z,a,p),-a,p))>0.01);}
#[test]fn periodicity(){for i in 0..48{let z=[i as f64*T/48.,0.7];for shift in [[T,0.],[0.,T],[-T,T]]{let w=[z[0]+shift[0],z[1]+shift[1]];assert!(err(f(z,0.6,0.3),f(w,0.6,0.3))<1e-12);assert!(err(inv(z,0.6,0.3),inv(w,0.6,0.3))<1e-12);}}}
#[test]fn reverse_history(){let z=[0.4,0.7];let mut q=z;for k in 0..64{q=f(q,0.05,k as f64*0.025);}for k in (0..64).rev(){q=inv(q,0.05,k as f64*0.025);}assert!(err(z,q)<1e-8);}
