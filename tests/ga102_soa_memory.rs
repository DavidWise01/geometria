use akashic_geometry::soa_memory::*;
#[test]fn restart(){let mut m=Memory::default();for _ in 0..3{m.step().unwrap();}let b=m.snapshot();let mut r=Memory::restore(&b).unwrap();assert_eq!(m.records(),r.records());assert_eq!(m.step(),r.step());}
#[test]fn proposals(){for k in 0..3{let p=propose(k).unwrap();assert!(p.bits<=p.baseline);assert!(source(&p).unwrap().contains(&format!("= {};",p.width)));}assert!(propose(3).is_none());}
#[test]fn corrupt(){let mut m=Memory::default();m.step();let b=m.snapshot();for i in 0..b.len(){let mut q=b.clone();q[i]^=1;assert!(Memory::restore(&q).is_none());}for i in 0..b.len(){assert!(Memory::restore(&b[..i]).is_none());}}
#[test]fn forged_rehash(){use sha2::{Digest,Sha256};let mut m=Memory::default();m.step();let mut b=m.snapshot();b[9]=12;let n=b.len()-32;let h=Sha256::digest(&b[..n]);b[n..].copy_from_slice(&h);assert!(Memory::restore(&b).is_none());}
