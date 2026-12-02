// GA-066: bounded exact modular words.
type M=[i64;4];const I:M=[1,0,0,1];const S:M=[0,-1,1,0];const T:M=[1,1,0,1];const U:M=[1,-1,0,1];
fn mul([a,b,c,d]:M,[e,f,g,h]:M)->Option<M>{let dot=|a:i64,b:i64,c:i64,d:i64|a.checked_mul(b)?.checked_add(c.checked_mul(d)?);Some([dot(a,e,b,g)?,dot(a,f,b,h)?,dot(c,e,d,g)?,dot(c,f,d,h)?])}
fn admit(m:M,n:M,count:usize)->Option<M>{if count>=1024{return None}let q=mul(n,m)?;if q.iter().any(|v|!(-1_000_000..=1_000_000).contains(v)){return None}if q[0]*q[3]-q[1]*q[2]!=1{return None}Some(q)}
#[test]fn relations(){let minus=[-1,0,0,-1];assert_eq!(mul(S,S),Some(minus));let st=mul(S,T).unwrap();assert_eq!(mul(mul(st,st).unwrap(),st),Some(minus));assert_eq!(mul(T,U),Some(I));}
#[test]fn exhaustive_words(){for code in 0..6561{let mut x=code;let mut m=I;for n in 0..8{m=admit(m,[S,T,U][x%3],n).unwrap();x/=3;assert_eq!(m[0]*m[3]-m[1]*m[2],1);}}}
#[test]fn boundaries(){assert!(admit(I,S,1024).is_none());assert!(admit([1,1_000_000,0,1],T,1).is_none());assert!(mul([i64::MAX,0,0,1],[2,0,0,1]).is_none());}
