use akashic_geometry::soa_lab::*;
#[test]fn long_run(){let s=vec![(41,24);600];let r=search(&s).unwrap();assert_eq!((r.width,r.bits,r.baseline),(10,21,57));}
#[test]fn full_lattice(){let s:Vec<_>=(0..48).flat_map(|i|(0..36).map(move|j|(i,j))).collect();let r=search(&s).unwrap();assert_eq!((r.width,r.bits,r.baseline),(1,20736,32832));}
#[test]fn all_widths(){for n in [1,2,3,255,256,257,600,4096,4097]{let s=vec![(47,35);n];for w in 1..=12{let b=encode(&s,w).unwrap();assert_eq!(decode(&b,n,w),Some(s.clone()));let mut q=b.clone();q.push(0);assert!(decode(&q,n,w).is_none());}}}
#[test]fn invalid(){assert!(search(&[]).is_none());assert!(search(&[(48,0)]).is_none());assert!(encode(&[(0,0)],0).is_none());assert!(decode(&[2;12],1,1).is_none());}
