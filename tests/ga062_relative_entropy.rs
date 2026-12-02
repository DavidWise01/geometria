// GA-062: directional relative entropy, explicit infinite support mismatch.
const N:usize=256;
fn valid(p:&[f64])->bool{p.len()==N&&p.iter().all(|x|x.is_finite()&&*x>=0.)&&(p.iter().sum::<f64>()-1.).abs()<=1e-10}
fn kl(p:&[f64],q:&[f64])->Option<f64>{
 if !valid(p)||!valid(q){return None}
 let mut d=0.;for (&a,&b) in p.iter().zip(q){if a==0.{continue}if b==0.{return Some(f64::INFINITY)}d+=a*(a.log2()-b.log2());}Some(d)
}
fn smooth(p:&[f64],a:f64)->Vec<f64>{(0..N).map(|i|(1.-a)*p[i]+a/2.*(p[(i+N-1)%N]+p[(i+1)%N])).collect()}
fn gaussian(w:f64,s:f64)->Vec<f64>{let p:Vec<f64>=(0..N).map(|i|(-0.5*((i as f64-128.-s)/w).powi(2)).exp()).collect();let z=p.iter().sum::<f64>();p.iter().map(|v|v/z).collect()}
#[test]fn identity(){for w in 4..=20{let p=gaussian(w as f64,0.);assert_eq!(kl(&p,&p),Some(0.));}}
#[test]fn support_asymmetry(){let mut p=vec![0.;N];let mut q=p.clone();p[128]=0.5;p[129]=0.5;q[128]=1.;assert_eq!(kl(&p,&q),Some(f64::INFINITY));assert_eq!(kl(&q,&p),Some(1.));}
#[test]fn finite_asymmetry(){let p=gaussian(8.,0.);let q=gaussian(16.,8.);let a=kl(&p,&q).unwrap();let b=kl(&q,&p).unwrap();assert!(a.is_finite()&&b.is_finite()&&a>=0.&&b>=0.&&(a-b).abs()>0.1);}
#[test]fn shared_channel_grid(){for w in [8.,10.,12.,16.]{for r in [0.75,1.,1.5,2.]{for s in [-16.,-8.,0.,8.,16.]{for j in 0..=10{let a=j as f64/10.;let mut p=gaussian(w,0.);let mut q=gaussian(w*r,s);for _ in 0..16{let pp=smooth(&p,a);let qq=smooth(&q,a);for (x,y,z,t) in [(&p,&q,&pp,&qq),(&q,&p,&qq,&pp)]{let before=kl(x,y).unwrap();let after=kl(z,t).unwrap();assert!(after<=before+1e-10);assert!(after>=-1e-10);}p=pp;q=qq;}}}}}}
#[test]fn invalid(){let p=vec![1./N as f64;N];let mut q=p.clone();q[0]=-1.;assert!(kl(&p,&q).is_none());assert!(kl(&p,&[1.]).is_none());assert!(kl(&p,&vec![f64::NAN;N]).is_none());assert!(kl(&p,&vec![0.;N]).is_none());}
