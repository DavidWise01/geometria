// GA-057 dimensionless Voigt midpoint quadrature.
fn voigt(x:f64,r:f64,n:usize)->Option<f64>{
 if !x.is_finite() || !(0.25..=4.0).contains(&r) || !(256..=8192).contains(&n) {return None}
 let h=18.0/n as f64; let pi=std::f64::consts::PI;
 Some((0..n).map(|i|{let z=-9.0+(i as f64+0.5)*h;(-z*z/2.0).exp()/(2.0*pi).sqrt()*r/(pi*((x-z).powi(2)+r*r))*h}).sum())
}
#[test]fn symmetry_and_positive(){for r in [0.25,1.0,4.0]{for i in 0..=64{let x=i as f64/4.0;let a=voigt(x,r,2048).unwrap();assert!(a>0.0);assert!((a-voigt(-x,r,2048).unwrap()).abs()<1e-12);}}}
#[test]fn refinement(){for r in [0.25,1.0,4.0]{for i in 0..=64{let x=i as f64/4.0;assert!((voigt(x,r,1024).unwrap()-voigt(x,r,2048).unwrap()).abs()<1e-10);}}}
#[test]fn reference_center(){assert!((voigt(0.0,1.0,2048).unwrap()-0.2087092805203677).abs()<1e-12);}
#[test]fn reject(){assert!(voigt(f64::NAN,1.0,2048).is_none());assert!(voigt(0.0,0.0,2048).is_none());assert!(voigt(0.0,1.0,0).is_none());assert!(voigt(0.0,5.0,2048).is_none());}
