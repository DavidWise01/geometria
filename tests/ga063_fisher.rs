// GA-063: normalized discrete Gaussian Fisher covariance.
const N:usize=256;
fn model(mu:f64,s:f64)->Option<Vec<f64>>{
 if !mu.is_finite()||!s.is_finite()||s<=0.{return None}
 let mut p:Vec<_>=(0..N).map(|i|(-0.5*((((i as f64-128.)/16.)-mu)/s).powi(2)).exp()).collect();
 let z=p.iter().sum::<f64>();for v in &mut p{*v/=z;}if p.iter().all(|v|v.is_finite()&&*v>0.){Some(p)}else{None}
}
fn fisher(mu:f64,s:f64)->Option<[f64;3]>{
 let p=model(mu,s)?;let a:Vec<_>=(0..N).map(|i|(((i as f64-128.)/16.)-mu)/s.powi(2)).collect();let b:Vec<_>=a.iter().map(|v|(v*s).powi(2)).collect();
 let e=|v:&[f64]|p.iter().zip(v).map(|(w,x)|w*x).sum::<f64>();let ma=e(&a);let mb=e(&b);
 let mut g=[0.;3];for i in 0..N{let x=a[i]-ma;let y=b[i]-mb;g[0]+=p[i]*x*x;g[1]+=p[i]*x*y;g[2]+=p[i]*y*y;}Some(g)
}
fn kl(p:&[f64],q:&[f64])->f64{p.iter().zip(q).map(|(a,b)|a*(a.ln()-b.ln())/std::f64::consts::LN_2).sum()}
#[test]fn positive_grid(){for i in -16..=16{for j in 4..=24{let [a,b,c]=fisher(i as f64/16.,j as f64/8.).unwrap();assert!(a>=0.&&c>=0.&&a*c-b*b>=-1e-12);}}}
#[test]fn continuous_limit(){let [a,b,c]=fisher(0.,0.5).unwrap();assert!((a-4.).abs()<1e-12);assert!(b.abs()<1e-12);assert!((c-2.).abs()<1e-12);}
#[test]fn score_derivative(){let h=1e-5;for s in [0.5,1.,2.]{let p=model(0.3,s).unwrap();let q=model(0.3+h,s).unwrap();let r=model(0.3-h,s).unwrap();let g:f64=p.iter().zip(q.iter().zip(r)).map(|(w,(a,b))|w*((a.ln()-b.ln())/(2.*h)).powi(2)).sum();assert!((g-fisher(0.3,s).unwrap()[0]).abs()<1e-8);}}
#[test]fn local_kl(){for mu in [-1.,0.,1.]{for s in [0.5,1.,2.]{let p=model(mu,s).unwrap();let [a,b,c]=fisher(mu,s).unwrap();for sign in [-1.,1.]{let d=sign*1e-3;let q=model(mu+d*s,s*d.exp()).unwrap();let exact=kl(&p,&q);let approx=d*d*(a*s*s+2.*b*s+c)/(2.*std::f64::consts::LN_2);assert!((exact-approx).abs()<approx*0.005);}}}}
#[test]fn rejection(){assert!(model(0.,0.).is_none());assert!(model(f64::NAN,1.).is_none());assert!(model(0.,1e-8).is_none());}
