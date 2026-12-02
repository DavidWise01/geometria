fn scores(c:&[u32])->Vec<f64>{let n=c.len();assert!(n>0);let total:u64=c.iter().map(|&v|u64::from(v)).sum();c.iter().map(|&v|{let mut sum=0u64;let mut k=0usize;for &w in c{if w>=v{sum+=u64::from(w);k+=1;}}(sum as f64+k as f64/n as f64)/(total as f64+1.)}).collect()}
fn admitted(s:&[f64],q:f64)->Vec<bool>{s.iter().map(|&x|x<=q).collect()}
#[test]fn tied_groups(){let s=scores(&[5,5,0,0]);assert_eq!(s[0],s[1]);assert_eq!(s[2],s[3]);assert_eq!(s[2],1.);assert_eq!(admitted(&s,s[0]),vec![true,true,false,false]);}
#[test]fn uniform(){assert_eq!(scores(&[0;81]),vec![1.;81]);assert_eq!(scores(&[7;81]),vec![1.;81]);}
#[test]fn permutation_grid(){let perms=[[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]];for a in 0..=9{for b in 0..=9{for c in 0..=9{let v=[a,b,c];let s=scores(&v);for p in perms{let t=scores(&p.map(|i|v[i]));assert_eq!(t,p.map(|i|s[i]).to_vec());for k in 0..=10{let q=k as f64/10.;let x=admitted(&s,q);assert_eq!(admitted(&t,q),p.map(|i|x[i]).to_vec());}}}}}}
#[test]fn score_order(){for a in 0..=9{for b in 0..=9{for c in 0..=9{let v=[a,b,c];let s=scores(&v);for i in 0..3{for j in 0..3{if v[i]>=v[j]{assert!(s[i]<=s[j]);}}}assert!(s.iter().all(|&x|(0.0..=1.0).contains(&x)));}}}}
