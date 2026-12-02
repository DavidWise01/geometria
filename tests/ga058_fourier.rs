// GA-058: dimensionless Fourier coherence and independent quadrature checks.
fn coherence(u:f64,r:f64)->Option<f64>{
 if !u.is_finite()||!(0.0..=4.0).contains(&r){return None}
 Some((-u*u/2.0-r*u.abs()).exp())
}
fn crossing(r:f64)->Option<f64>{
 if !(0.0..=4.0).contains(&r){return None}
 Some(2.0/((r*r+2.0).sqrt()+r))
}
#[test]fn symmetry_and_origin(){for j in 0..=16{let r=j as f64/4.0;assert_eq!(coherence(0.0,r),Some(1.0));for i in 0..=64{let u=i as f64/16.0;assert_eq!(coherence(u,r),coherence(-u,r));}}}
#[test]fn product_and_crossing(){for j in 0..=16{let r=j as f64/4.0;let u=crossing(r).unwrap();assert!((coherence(u,r).unwrap()-(-1.0f64).exp()).abs()<1e-14);for i in 0..=64{let x=i as f64/16.0;assert!((coherence(x,r).unwrap()-(-x*x/2.0).exp()*(-r*x).exp()).abs()<1e-14);}}}
#[test]fn gaussian_fourier_quadrature(){let n=4096;let h=18.0/n as f64;for i in 0..=64{let u=i as f64/16.0;let sum:f64=(0..n).map(|j|{let z=-9.0+(j as f64+0.5)*h;(-z*z/2.0).exp()*(u*z).cos()*h/(2.0*std::f64::consts::PI).sqrt()}).sum();assert!((sum-coherence(u,0.0).unwrap()).abs()<1e-12);}}
#[test]fn monotonicity(){for j in 0..=16{let r=j as f64/4.0;let mut prev=1.0;for i in 1..=64{let c=coherence(i as f64/16.0,r).unwrap();assert!(c<prev);prev=c;}}}
#[test]fn rejects(){for r in [-1.0,5.0,f64::NAN,f64::INFINITY]{assert!(coherence(0.0,r).is_none());assert!(crossing(r).is_none());}assert!(coherence(f64::NAN,1.0).is_none());}
