use akashic_geometry::{soa::*,anton::Policy};
#[test]fn source_scopes(){for t in [Task::Compress,Task::Index,Task::Diagnose]{assert_eq!(scope(t),Scope::Allow)}for t in [Task::Purchase,Task::SourceWrite]{assert_eq!(scope(t),Scope::Review)}for t in [Task::PrivateData,Task::Unknown]{assert_eq!(scope(t),Scope::Deny)}}
#[test]fn inference_memory(){let mut a=Soa::default();let v=vec![(41,24);600];for _ in 0..9{let d=a.infer(&v).unwrap();assert_eq!((d.policy,d.bits,d.trials),(Policy::Runs,57,3));}assert_eq!(a.records().len(),9)}
#[test]fn exact_index(){let s=[(1,2),(3,4),(1,2)];assert_eq!(index(&s).unwrap(),vec![((1,2),vec![0,2]),((3,4),vec![1])]);assert!(index(&[(48,0)]).is_none());}
#[test]fn diagnostic_guard(){assert_eq!(diagnose(&[(0,0)],Policy::Erase),Some((0,false)));assert_eq!(diagnose(&[(0,0)],Policy::Quotient),Some((9,true)));}
#[test]fn bounds(){let mut a=Soa::default();assert!(a.infer(&[]).is_none());assert!(a.infer(&[(48,0)]).is_none());for _ in 0..LIMIT{assert!(a.infer(&[(0,0)]).is_some())}assert!(a.infer(&[(0,0)]).is_none())}
