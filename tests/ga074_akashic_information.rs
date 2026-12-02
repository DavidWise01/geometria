use std::collections::BTreeMap;
const T:f64=std::f64::consts::TAU;type P=[f64;2];
fn f([u,v]:P,a:f64,p:f64)->P{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn initial()->Vec<P>{(0..1728).map(|i|[T/2.+0.6*((i/36)as f64/48.+0.5/48.-0.5),T/2.+0.6*((i%36)as f64/36.+0.5/36.-0.5)]).collect()}
fn bin([x,y]:P,u:usize,v:usize)->usize{((x/T*u as f64).floor()as usize).min(u-1)*v+((y/T*v as f64).floor()as usize).min(v-1)}
fn entropy<'a>(c:impl Iterator<Item=&'a usize>,n:usize)->f64{-c.filter(|&&x|x>0).map(|&x|{let p=x as f64/n as f64;p*p.log2()}).sum::<f64>()}
fn info(x:&[usize],y:&[usize])->(f64,f64,f64){assert_eq!(x.len(),y.len());assert!(!x.is_empty());let(mut a,mut b,mut j)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new());for (&x,&y) in x.iter().zip(y){*a.entry(x).or_insert(0)+=1;*b.entry(y).or_insert(0)+=1;*j.entry((x,y)).or_insert(0)+=1;}let n=x.len();let hx=entropy(a.values(),n);let hy=entropy(b.values(),n);let mi=hx+hy-entropy(j.values(),n);(mi,hx,hy)}
#[test]fn controls(){let x=[0,0,1,1];let y=[0,1,0,1];assert_eq!(info(&x,&y).0,0.);assert_eq!(info(&x,&x).0,1.);assert_eq!(info(&x,&[0;4]).0,0.);}
#[test]fn nested_histories(){let orig=initial();let x:Vec<_>=orig.iter().map(|&z|bin(z,48,36)).collect();for seed in [0u32,369,2026]{let s=seed.wrapping_mul(1664525).wrapping_add(1013904223)as f64/4294967296.*T;for a in [0.,0.001,0.005]{let mut p=orig.clone();for k in 0..=360{let r=[(12,9),(24,18),(48,36)].map(|(u,v)|{let y:Vec<_>=p.iter().map(|&z|bin(z,u,v)).collect();let (mi,hx,hy)=info(&x,&y);assert!(mi>=-1e-12&&mi<=hx.min(hy)+1e-12);if k==0&&u==48{assert!((mi-hx).abs()<1e-12);}mi});assert!(r[0]<=r[1]+1e-12&&r[1]<=r[2]+1e-12);if k<360{for z in &mut p{*z=f(*z,a,T*k as f64/360.+s);}}}}}}
#[test]fn symmetry(){let x=[1,2,1,3,3,2];let y=[4,5,4,5,6,6];assert!((info(&x,&y).0-info(&y,&x).0).abs()<1e-12);}
