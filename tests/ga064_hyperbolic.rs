// GA-064: bounded continuous Gaussian Fisher–Rao distance.
fn distance(p:[f64;2],q:[f64;2])->Option<f64>{
 if [p,q].iter().any(|v|!v[0].is_finite()||v[0].abs()>1e6||!(1e-6..=1e6).contains(&v[1])){return None}
 let z=((p[0]-q[0])/2f64.sqrt()).hypot(p[1]-q[1])/(2.*(p[1]*q[1]).sqrt());
 Some(2.*2f64.sqrt()*z.asinh())
}
#[test]fn identity_symmetry(){for i in -8..=8{for j in 1..=16{let p=[i as f64/4.,j as f64/4.];let q=[1.,2.];assert_eq!(distance(p,p),Some(0.));assert_eq!(distance(p,q),distance(q,p));}}}
#[test]fn vertical(){for j in 1..=64{let y=j as f64/16.;assert!((distance([2.,1.],[2.,y]).unwrap()-2f64.sqrt()*y.ln().abs()).abs()<1e-12);}}
#[test]fn triangle_grid(){let pts:Vec<_>=(-3..=3).flat_map(|i|(1..=5).map(move|j|[i as f64/2.,j as f64/2.])).collect();for &p in &pts{for &q in &pts{for &r in &pts{assert!(distance(p,r).unwrap()<=distance(p,q).unwrap()+distance(q,r).unwrap()+1e-12);}}}}
#[test]fn isometries(){for i in -8..=8{for j in 1..=16{let p=[i as f64/4.,j as f64/4.];let q=[1.,2.];let d=distance(p,q).unwrap();assert!((d-distance([p[0]+7.,p[1]],[q[0]+7.,q[1]]).unwrap()).abs()<1e-12);assert!((d-distance([p[0]*3.,p[1]*3.],[q[0]*3.,q[1]*3.]).unwrap()).abs()<1e-12);}}}
#[test]fn local_metric(){let p=[0.,1.];for v in [[1.,0.],[0.,1.],[1.,1.]]{let h=1e-6;let d=distance(p,[h*v[0],1.+h*v[1]]).unwrap()/h;let expected=(v[0]*v[0]+2.*v[1]*v[1]).sqrt();assert!((d-expected).abs()<2e-6);}}
#[test]fn reject(){for p in [[0.,0.],[0.,-1.],[f64::NAN,1.],[0.,f64::INFINITY],[1e7,1.]]{assert!(distance(p,[0.,1.]).is_none());}}
