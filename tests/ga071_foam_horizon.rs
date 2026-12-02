const T:f64=std::f64::consts::TAU;type P=[f64;2];
fn f([u,v]:P,a:f64,p:f64)->P{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn inv([x,y]:P,a:f64,p:f64)->P{let v=(y-a*(6.*x-p).sin()).rem_euclid(T);[(x-a*(3.*v+p).sin()).rem_euclid(T),v]}
fn diff(a:f64,b:f64)->f64{(a-b).sin().atan2((a-b).cos())}
fn dist(a:P,b:P)->f64{diff(a[0],b[0]).hypot(diff(a[1],b[1]))}
fn rate(d:f64,d0:f64,n:usize)->Option<f64>{if n==0||!d.is_finite()||!d0.is_finite()||d<=0.||d0<=0.{None}else{Some((d.ln()-d0.ln())/n as f64)}}
#[test]fn wrapped_separation(){assert!((dist([T-1e-6,0.],[1e-6,0.])-2e-6).abs()<1e-12);}
#[test]fn invalid_rates(){assert!(rate(0.,1.,1).is_none());assert!(rate(1.,1.,0).is_none());assert!(rate(f64::NAN,1.,1).is_none());}
#[test]fn paired_histories(){for a in [0.,0.001,0.005]{for i in 0..48{for j in 0..36{let z=[i as f64*T/48.,j as f64*T/36.];let w=[(z[0]+1e-6).rem_euclid(T),z[1]];let h:Vec<_>=(0..360).map(|k|T*k as f64/360.+1.23).collect();let p=h.iter().fold(z,|v,&p|f(v,a,p));let q=h.iter().fold(w,|v,&p|f(v,a,p));let r=rate(dist(p,q),dist(z,w),360).unwrap();assert!(r.is_finite());if a==0.{assert!(r.abs()<1e-9);}assert!(dist(h.iter().rev().fold(p,|v,&p|inv(v,a,p)),z)<1e-9);assert!(dist(h.iter().rev().fold(q,|v,&p|inv(v,a,p)),w)<1e-9);}}}}
