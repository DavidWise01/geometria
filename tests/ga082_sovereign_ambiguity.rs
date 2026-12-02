fn cumulative(p:&[f64])->Vec<f64>{let mut ids:Vec<_>=(0..p.len()).collect();ids.sort_by(|&a,&b|p[b].total_cmp(&p[a]).then(a.cmp(&b)));let mut out=vec![0.;p.len()];let mut sum=0.;for i in ids{sum+=p[i];out[i]=sum.min(1.);}out}
fn set(s:&[f64],q:f64)->Vec<usize>{s.iter().enumerate().filter_map(|(i,&v)|(v<=q).then_some(i)).collect()}
#[test]fn known_order(){let s=cumulative(&[0.2,0.5,0.3]);for(a,b)in s.iter().zip([1.,0.5,0.8]){assert!((a-b).abs()<1e-12);}}
#[test]fn deterministic_ties(){assert_eq!(cumulative(&[0.25;4]),vec![0.25,0.5,0.75,1.]);}
#[test]fn full_and_empty(){let s=cumulative(&[0.5,0.5]);assert!(set(&s,0.).is_empty());assert_eq!(set(&s,f64::INFINITY),vec![0,1]);}
#[test]fn simplex_grid(){for a in 0..=100{for b in 0..=100-a{let p=[a as f64/100.,b as f64/100.,(100-a-b)as f64/100.];let s=cumulative(&p);assert!(s.iter().all(|&x|(0.0..=1.0).contains(&x)));assert!((s.iter().copied().fold(0.,f64::max)-1.).abs()<1e-12);let mut last=0;for q in 0..=100{let n=set(&s,q as f64/100.).len();assert!(n>=last);last=n;}}}}
