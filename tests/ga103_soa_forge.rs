use akashic_geometry::{soa_forge::candidate,soa_memory::population,soa_lab::encode};
use std::{fs,process::Command,path::PathBuf};
struct Temp(PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test]fn compiled_candidates(){
 let dir=Temp(std::env::temp_dir().join(format!("soa103-{}",std::process::id())));fs::create_dir(&dir.0).unwrap();
 for w in 1..=12{let src=dir.0.join("candidate.rs");let exe=dir.0.join("candidate");fs::write(&src,candidate(w).unwrap()).unwrap();
 let c=Command::new("rustc").arg("--edition=2021").arg(&src).arg("-o").arg(&exe).output().unwrap();assert!(c.status.success(),"{}",String::from_utf8_lossy(&c.stderr));
 let o=Command::new(&exe).output().unwrap();assert!(o.status.success());
 let got:Vec<usize>=String::from_utf8(o.stdout).unwrap().lines().map(|s|s.parse().unwrap()).collect();
 let expected:Vec<usize>=(0..3).map(|k|encode(&population(k).unwrap(),w).unwrap().len()).collect();assert_eq!(got,expected);}
}
#[test]fn bounded_generation(){assert!(candidate(0).is_none());assert!(candidate(13).is_none());assert!(candidate(255).is_none());for w in 1..=12{assert_eq!(candidate(w),candidate(w));}}
