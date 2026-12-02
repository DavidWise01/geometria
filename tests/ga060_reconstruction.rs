// GA-060: centered discrete spectral reconstruction, synthetic complex samples.
const N:usize=256;
fn phase(i:usize,j:usize)->f64{std::f64::consts::TAU*(i as f64-N as f64/2.)*(j as f64-N as f64/2.)/N as f64}
fn forward(p:&[f64])->Option<Vec<(f64,f64)>>{
 if p.len()!=N||p.iter().any(|v|!v.is_finite()||*v<0.)||(p.iter().sum::<f64>()-1.).abs()>1e-12{return None}
 Some((0..N).map(|j|p.iter().enumerate().fold((0.,0.),|(r,m),(i,v)|{let x=phase(i,j);(r+v*x.cos(),m+v*x.sin())})).collect())
}
fn inverse(s:&[(f64,f64)],k:usize,hann:bool)->Option<Vec<f64>>{
 if s.len()!=N||k==0||k>N/2||s.iter().any(|(r,m)|!r.is_finite()||!m.is_finite()){return None}
 Some((0..N).map(|i|s.iter().enumerate().map(|(j,(r,m))|{let d=j.abs_diff(N/2);let w=if d>k{0.}else if hann{0.5*(1.+(std::f64::consts::PI*d as f64/k as f64).cos())}else{1.};let x=phase(i,j);w*(r*x.cos()+m*x.sin())}).sum::<f64>()/N as f64).collect())
}
#[test]fn exact_discrete_roundtrip(){for bin in [0,1,63,128,193,255]{let mut p=vec![0.;N];p[bin]=1.;let q=inverse(&forward(&p).unwrap(),128,false).unwrap();for (a,b) in p.iter().zip(q){assert!((a-b).abs()<1e-12);}}}
#[test]fn normalized_profiles(){for mode in 0..3{let mut p:Vec<f64>=(0..N).map(|i|{let x=(i as f64-128.)/16.;let g=(-x*x/2.).exp();let l=1./(1.+x*x);match mode{0=>g,1=>l,_=>(g+l)/2.}}).collect();let z=p.iter().sum::<f64>();for x in &mut p{*x/=z;}let s=forward(&p).unwrap();for k in [4,16,64,128]{for hann in [false,true]{let q=inverse(&s,k,hann).unwrap();assert!((q.iter().sum::<f64>()-1.).abs()<1e-12);if k==128&&!hann{for (a,b) in p.iter().zip(q){assert!((a-b).abs()<1e-12);}}}}}}
#[test]fn alias_identity(){for j in 0..N{let x=std::f64::consts::TAU*j as f64*17./N as f64;let y=std::f64::consts::TAU*j as f64*(17.+N as f64)/N as f64;assert!((x.cos()-y.cos()).abs()<1e-12);assert!((x.sin()-y.sin()).abs()<1e-12);}}
#[test]fn truncation_not_exact(){let mut p=vec![0.;N];p[128]=1.;let q=inverse(&forward(&p).unwrap(),4,false).unwrap();assert!(q[128]<0.1);assert!(q.iter().any(|v|*v<0.));}
#[test]fn rejection(){assert!(forward(&[1.]).is_none());assert!(forward(&vec![f64::NAN;N]).is_none());assert!(forward(&vec![0.;N]).is_none());assert!(inverse(&vec![(0.,0.);N],0,false).is_none());assert!(inverse(&vec![(0.,0.);N],129,false).is_none());}
