use akashic_geometry::soa_selection::*;
#[test]fn monotone(){for n in [1,3,30,255,256,257,600,4096]{let s=vec![(41,24);n];for w in 1..=12{let v=evolve(&s,w).unwrap();for r in &v{assert!(r.winner_bits<=r.parent_bits);assert!(r.winner.abs_diff(r.parent)<=1)}let last=v.last().unwrap();assert_eq!(last.parent,last.winner);}}}
#[test]fn local_plateau(){let s=vec![(41,24);600];let v=evolve(&s,8).unwrap();assert_eq!(v.last().unwrap().winner,10);assert_eq!(v.last().unwrap().winner_bits,21);}
#[test]fn rejects(){assert!(select(&[],8).is_none());assert!(select(&[(48,0)],8).is_none());assert!(select(&[(0,0)],255).is_none());}
