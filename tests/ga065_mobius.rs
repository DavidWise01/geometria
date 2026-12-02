// GA-065: real determinant-one action in a bounded numerical test domain.
fn map(m:[f64;4],z:[f64;2])->Option<[f64;2]>{let [a,b,c,d]=m;let [x,y]=z;if !m.iter().chain(z.iter()).all(|v|v.is_finite())||y<=0.||(a*d-b*c-1.).abs()>1e-12{return None}let den=(c*x+d).powi(2)+(c*y).powi(2);let p=[((a*x+b)*(c*x+d)+a*c*y*y)/den,y/den];if p[0].is_finite()&&p[1].is_finite()&&p[1]>0.{Some(p)}else{None}}
fn dist(p:[f64;2],q:[f64;2])->f64{2.*2f64.sqrt()*((p[0]-q[0]).hypot(p[1]-q[1])/(2.*(p[1]*q[1]).sqrt())).asinh()}
#[test]fn isometry_grid(){for a in -4..=4{for b in 1..=8{let p=[a as f64/2.,b as f64/4.];for c in -4..=4{for d in 1..=8{let q=[c as f64/2.,d as f64/4.];for m in [[0.,-1.,1.,0.],[1.,2.,0.,1.],[2.,0.,0.,0.5],[1.,0.,2.,1.]]{assert!((dist(p,q)-dist(map(m,p).unwrap(),map(m,q).unwrap())).abs()<1e-11);}}}}}}
#[test]fn inverse(){for z in [[0.,1.],[2.,0.5],[-1.,4.]]{let p=map([0.,-1.,1.,0.],map([0.,-1.,1.,0.],z).unwrap()).unwrap();assert!((p[0]-z[0]).abs()<1e-12&&(p[1]-z[1]).abs()<1e-12);}}
#[test]fn rejection(){assert!(map([1.,0.,0.,2.],[0.,1.]).is_none());assert!(map([1.,0.,0.,1.],[0.,0.]).is_none());}
