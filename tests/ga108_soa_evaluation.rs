use akashic_geometry::soa_evaluation::*;
#[test]fn shifted_holdout(){let t=vec![(41,24);600];let e=vec![(40,23);700];let r=qualify(&t,&e,8).unwrap();assert_eq!(r.candidate,10);assert_eq!(r.train,[57,21]);assert_eq!(r.holdout,[57,21]);assert!(r.admitted);}
#[test]fn adverse_shift(){let t=vec![(41,24);600];let e:Vec<_>=(0..1728).map(|i|(i/36,i%36)).collect();let r=qualify(&t,&e,8).unwrap();assert_eq!(r.holdout,[32832,36288]);assert!(!r.admitted);}
#[test]fn deny_reused_and_invalid(){let t=vec![(41,24);600];assert!(qualify(&t,&t,8).is_none());assert!(qualify(&t,&[],8).is_none());assert!(qualify(&t,&[(48,0)],8).is_none());}
#[test]fn stable_parent(){let t=vec![(41,24);600];let e=vec![(40,23);700];assert!(!qualify(&t,&e,10).unwrap().admitted);}
