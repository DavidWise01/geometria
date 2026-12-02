// GA-059: dimensionless coherence and ideal two-arm interference.
fn visibility(u:f64,r:f64,b:f64)->Option<f64>{
 if !u.is_finite()||!(0.0..=4.0).contains(&r)||!(0.0..=1.0).contains(&b){return None}
 Some(2.0*(b*(1.0-b)).sqrt()*(-u*u/2.0-r*u.abs()).exp())
}
fn intensity(u:f64,r:f64,b:f64,phase:f64)->Option<f64>{
 if !phase.is_finite(){return None}Some(1.0+visibility(u,r,b)?*phase.cos())
}
#[test]fn balanced_and_dark(){assert_eq!(visibility(0.,1.,0.5),Some(1.));for b in [0.,1.]{assert_eq!(visibility(0.,1.,b),Some(0.));assert_eq!(intensity(2.,1.,b,3.),Some(1.));}}
#[test]fn bounds_and_symmetry(){for j in 0..=16{let r=j as f64/4.;for k in 0..=20{let b=k as f64/20.;for i in 0..=64{let u=i as f64/16.;let v=visibility(u,r,b).unwrap();assert!((0.0..=1.0).contains(&v));assert_eq!(Some(v),visibility(-u,r,b));assert!((v-visibility(u,r,1.-b).unwrap()).abs()<1e-14);}}}}
#[test]fn phase_extrema(){for i in 0..=64{let u=i as f64/16.;let hi=intensity(u,1.,0.3,0.).unwrap();let lo=intensity(u,1.,0.3,std::f64::consts::PI).unwrap();assert!(((hi-lo)/(hi+lo)-visibility(u,1.,0.3).unwrap()).abs()<1e-14);}}
#[test]fn crossing(){for j in 0..=16{let r=j as f64/4.;let u=2./((r*r+2.).sqrt()+r);assert!((visibility(u,r,0.5).unwrap()-1./std::f64::consts::E).abs()<1e-14);}}
#[test]fn rejection(){assert!(visibility(f64::NAN,1.,0.5).is_none());assert!(visibility(0.,-1.,0.5).is_none());assert!(visibility(0.,1.,1.1).is_none());assert!(intensity(0.,1.,0.5,f64::INFINITY).is_none());}
