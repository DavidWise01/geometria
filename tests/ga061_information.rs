// GA-061: strict discrete probability diagnostics.
const N:usize=256;
fn valid(p:&[f64])->bool{p.len()==N&&p.iter().all(|x|x.is_finite()&&*x>=0.)&&(p.iter().sum::<f64>()-1.).abs()<=1e-10}
fn entropy(p:&[f64])->Option<f64>{if !valid(p){return None}Some(-p.iter().filter(|x|**x>0.).map(|x|x*x.log2()).sum::<f64>())}
fn js(p:&[f64],q:&[f64])->Option<f64>{let hp=entropy(p)?;let hq=entropy(q)?;let m:Vec<_>=p.iter().zip(q).map(|(a,b)|(a+b)/2.).collect();Some(entropy(&m)?-(hp+hq)/2.)}
fn smooth(p:&[f64],a:f64)->Option<Vec<f64>>{if !valid(p)||!(0.0..=1.0).contains(&a){return None}Some((0..N).map(|i|(1.-a)*p[i]+a/2.*(p[(i+N-1)%N]+p[(i+1)%N])).collect())}
#[test]fn entropy_extrema(){let mut p=vec![0.;N];p[0]=1.;assert_eq!(entropy(&p),Some(0.));assert_eq!(entropy(&vec![1./N as f64;N]),Some(8.));}
#[test]fn js_extrema(){let mut p=vec![0.;N];let mut q=p.clone();p[0]=1.;q[1]=1.;assert_eq!(js(&p,&p),Some(0.));assert_eq!(js(&p,&q),Some(1.));}
#[test]fn smoothing_grid(){for width in 1..=16{let raw:Vec<f64>=(0..N).map(|i|(-0.5*((i as f64-128.)/width as f64).powi(2)).exp()).collect();let z=raw.iter().sum::<f64>();let p:Vec<_>=raw.iter().map(|x|x/z).collect();for step in 0..=20{let a=step as f64/20.;let mut q=p.clone();for _ in 0..16{let next=smooth(&q,a).unwrap();assert!(entropy(&next).unwrap()+1e-12>=entropy(&q).unwrap());q=next;}let d=js(&p,&q).unwrap();assert!((-1e-12..=1.+1e-12).contains(&d));assert!((d-js(&q,&p).unwrap()).abs()<1e-12);}}}
#[test]fn rejects_signed(){let mut p=vec![0.;N];p[0]=-0.01;p[1]=1.01;assert!(entropy(&p).is_none());assert!(js(&p,&p).is_none());assert!(smooth(&p,0.5).is_none());}
#[test]fn rejects_invalid(){assert!(entropy(&[1.]).is_none());assert!(entropy(&vec![0.;N]).is_none());assert!(entropy(&vec![f64::NAN;N]).is_none());assert!(smooth(&vec![1./N as f64;N],1.1).is_none());}
