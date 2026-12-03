use std::{fs,process::Command,path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
static NEXT:AtomicUsize=AtomicUsize::new(0);
struct Dir(PathBuf);
impl Dir{fn new()->Self{let p=std::env::temp_dir().join(format!("ga093-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Dir{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn cmd(args:&[&str])->bool{Command::new("openssl").args(args).output().unwrap().status.success()}
fn path(p:&Path)->&str{p.to_str().unwrap()}

use sha2::{Digest,Sha256};
type H=[u8;32];
fn enroll(keys:&[Vec<u8>])->Option<H>{if keys.len()!=3||keys.iter().any(|k|k.len()!=44||k[..12]!=[0x30,0x2a,0x30,0x05,0x06,0x03,0x2b,0x65,0x70,0x03,0x21,0])||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return None;}let mut h=Sha256::new();h.update(b"GA94E");for k in keys{h.update(&k[12..]);}Some(h.finalize().into())}
fn message(e:H,c:H,r:H,i:u8)->Vec<u8>{[b"GA94S".as_slice(),&e,&c,&r,&[i]].concat()}
fn check(keys:&[Vec<u8>],sigs:&[Vec<u8>],e:H,c:H,r:H)->bool{if enroll(keys)!=Some(e)||sigs.len()!=3||sigs.iter().any(|s|s.len()!=64){return false;}let d=Dir::new();for(i,(k,s))in keys.iter().zip(sigs).enumerate(){let p=d.0.join(format!("pub{i}"));let q=d.0.join(format!("sig{i}"));let m=d.0.join(format!("msg{i}"));fs::write(&p,k).unwrap();fs::write(&q,s).unwrap();fs::write(&m,message(e,c,r,i as u8)).unwrap();if !cmd(&["pkeyutl","-verify","-pubin","-keyform","DER","-inkey",path(&p),"-rawin","-in",path(&m),"-sigfile",path(&q)]){return false;}}true}
fn fixture(c:H,r:H)->(Vec<Vec<u8>>,Vec<Vec<u8>>,H){let d=Dir::new();let mut keys=Vec::new();for i in 0..3{let k=d.0.join(format!("key{i}"));let p=d.0.join(format!("pub{i}"));assert!(cmd(&["genpkey","-algorithm","ED25519","-out",path(&k)]));assert!(cmd(&["pkey","-in",path(&k),"-pubout","-outform","DER","-out",path(&p)]));keys.push(fs::read(p).unwrap());}let e=enroll(&keys).unwrap();let mut sigs=Vec::new();for i in 0..3{let k=d.0.join(format!("key{i}"));let m=d.0.join(format!("msg{i}"));let s=d.0.join(format!("sig{i}"));fs::write(&m,message(e,c,r,i as u8)).unwrap();assert!(cmd(&["pkeyutl","-sign","-inkey",path(&k),"-rawin","-in",path(&m),"-out",path(&s)]));sigs.push(fs::read(s).unwrap());}(keys,sigs,e)}
#[test]fn valid_challenge(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);assert!(check(&k,&s,e,c,r));assert_eq!(message(e,c,r,0).len(),102);}
#[test]fn replay_and_context_mutation(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);for i in 0..32{let mut v=r;v[i]^=1;assert!(!check(&k,&s,e,c,v));let mut v=c;v[i]^=1;assert!(!check(&k,&s,e,v,r));let mut v=e;v[i]^=1;assert!(!check(&k,&s,v,c,r));}}
#[test]fn role_and_enrollment(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let mut p=k.clone();p.swap(0,1);assert!(!check(&p,&s,e,c,r));let mut q=s.clone();q.swap(0,1);assert!(!check(&k,&q,e,c,r));let (p,q,f)=fixture(c,r);assert!(!check(&p,&q,e,c,r));assert!(check(&p,&q,f,c,r));}
