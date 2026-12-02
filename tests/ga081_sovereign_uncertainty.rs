fn quantile(scores:&[f64],alpha:f64)->f64{assert!(!scores.is_empty()&&alpha>0.&&alpha<1.);let k=((scores.len()+1)as f64*(1.-alpha)).ceil()as usize;if k>scores.len(){return f64::INFINITY;}let mut s=scores.to_vec();s.sort_by(f64::total_cmp);s[k-1]}
fn set(p:&[f64],q:f64)->Vec<usize>{p.iter().enumerate().filter_map(|(i,&v)|(1.-v<=q).then_some(i)).collect()}
#[test]fn rank_grid(){for n in 1..=216{let s:Vec<_>=(1..=n).map(|x|x as f64).collect();for j in 1..100{let a=j as f64/100.;let k=((n+1)as f64*(1.-a)).ceil()as usize;let q=quantile(&s,a);if k>n{assert!(q.is_infinite());}else{assert_eq!(q,k as f64);}}}}
#[test]fn ties_and_fallback(){assert_eq!(set(&[0.5,0.5,0.],0.5),vec![0,1]);assert_eq!(set(&[0.5,0.5,0.],f64::INFINITY),vec![0,1,2]);assert!(set(&[0.5,0.5,0.],0.1).is_empty());}
#[test]fn nested_sets(){let p=[0.1,0.2,0.7];let a=set(&p,0.4);let b=set(&p,0.9);assert!(a.iter().all(|x|b.contains(x)));}
#[test]fn partition(){let ranges=[0..864,864..1080,1080..1296,1296..1728];let mut seen=[false;1728];for r in ranges{for i in r{assert!(!seen[i]);seen[i]=true;}}assert!(seen.iter().all(|&x|x));}
