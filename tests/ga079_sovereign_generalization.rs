use std::collections::BTreeMap;
const N:usize=1728;const T:f64=std::f64::consts::TAU;type P=[f64;2];
fn f([u,v]:P,a:f64,p:f64)->P{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn bin([x,y]:P)->usize{((x/T*48.).floor()as usize).min(47)*36+((y/T*36.).floor()as usize).min(35)}
struct Data{snap:Vec<Vec<usize>>,z:Vec<usize>}
fn data(seed:u32,a:f64)->Data{let mut p:Vec<P>=(0..N).map(|i|[T/2.+0.6*((i/36)as f64/48.+0.5/48.-0.5),T/2.+0.6*((i%36)as f64/36.+0.5/36.-0.5)]).collect();let s=seed.wrapping_mul(1664525).wrapping_add(1013904223)as f64/4294967296.*T;let mut snap=Vec::new();for k in 0..360{for z in &mut p{*z=f(*z,a,T*k as f64/360.+s);}if(k+1)%30==0&&k+1<=270{snap.push(p.iter().copied().map(bin).collect());}}Data{snap,z:p.into_iter().map(bin).collect()}}
fn key(d:&Data,i:usize,k:usize,u:usize)->Vec<usize>{let s=48/u;let v=u*3/4;d.snap[9-k..].iter().map(|p|(p[i]/36/s)*v+(p[i]%36/s)).collect()}
#[derive(Debug,PartialEq)]struct Model{k:usize,u:usize,m:BTreeMap<Vec<usize>,usize>,j:BTreeMap<(Vec<usize>,usize),usize>}
fn fit(d:&Data,k:usize,u:usize)->Model{let mut model=Model{k,u,m:BTreeMap::new(),j:BTreeMap::new()};for i in 0..864{let q=key(d,i,k,u);*model.m.entry(q.clone()).or_insert(0)+=1;*model.j.entry((q,d.z[i])).or_insert(0)+=1;}model}
fn score(m:&Model,d:&Data,start:usize,end:usize)->f64{(start..end).map(|i|{let q=key(d,i,m.k,m.u);let n=m.m.get(&q).copied().unwrap_or(0);let c=m.j.get(&(q,d.z[i])).copied().unwrap_or(0);-((c as f64+1./N as f64)/(n as f64+1.)).log2()}).sum::<f64>()/(end-start)as f64}
fn select(d:&Data)->Model{let mut best=None;let mut loss=f64::INFINITY;for u in [12,24,48]{for k in 1..=9{let m=fit(d,k,u);let v=score(&m,d,864,1296);if v<loss{loss=v;best=Some(m);}}}best.unwrap()}
#[test]fn partition(){assert_eq!(864/36,24);assert_eq!(1296/36,36);assert_eq!(N-1296,432);}
#[test]fn test_label_isolation(){let mut d=data(369,0.005);let m=select(&d);for z in &mut d.z[1296..]{*z=(*z+1)%N;}assert_eq!(m,select(&d));}
#[test]fn shifted_generalization(){let d=data(369,0.005);let m=select(&d);assert_eq!(m.m.values().sum::<usize>(),864);for q in [d,data(370,0.005),data(369,0.01)]{let l=score(&m,&q,1296,N);assert!(l.is_finite()&&l>=0.&&l<= (865.*N as f64).log2()+1e-12);}}
