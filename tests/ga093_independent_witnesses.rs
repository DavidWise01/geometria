use std::{fs,process::Command,path::{Path,PathBuf},sync::atomic::{AtomicUsize,Ordering}};
static NEXT:AtomicUsize=AtomicUsize::new(0);
struct Dir(PathBuf);
impl Dir{fn new()->Self{let p=std::env::temp_dir().join(format!("ga093-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Dir{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn cmd(args:&[&str])->bool{Command::new("openssl").args(args).output().unwrap().status.success()}
fn path(p:&Path)->&str{p.to_str().unwrap()}
fn message(d:[u8;32])->Vec<u8>{[b"GA93".as_slice(),&d].concat()}
fn verify(keys:&[Vec<u8>],sigs:&[Vec<u8>],retained:[u8;32],candidate:[u8;32])->bool{if retained!=candidate||keys.len()!=3||sigs.len()!=3||keys.iter().any(|k|k.len()!=44||k[..12]!=[0x30,0x2a,0x30,0x05,0x06,0x03,0x2b,0x65,0x70,0x03,0x21,0])||sigs.iter().any(|s|s.len()!=64)||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return false;}let d=Dir::new();let m=d.0.join("msg");fs::write(&m,message(candidate)).unwrap();for(i,(k,s))in keys.iter().zip(sigs).enumerate(){let p=d.0.join(format!("pub{i}"));let q=d.0.join(format!("sig{i}"));fs::write(&p,k).unwrap();fs::write(&q,s).unwrap();if !cmd(&["pkeyutl","-verify","-pubin","-keyform","DER","-inkey",path(&p),"-rawin","-in",path(&m),"-sigfile",path(&q)]){return false;}}true}
fn fixture(digest:[u8;32])->(Vec<Vec<u8>>,Vec<Vec<u8>>){let d=Dir::new();let m=d.0.join("msg");fs::write(&m,message(digest)).unwrap();let(mut keys,mut sigs)=(Vec::new(),Vec::new());for i in 0..3{let k=d.0.join(format!("key{i}"));let p=d.0.join(format!("pub{i}"));let s=d.0.join(format!("sig{i}"));assert!(cmd(&["genpkey","-algorithm","ED25519","-out",path(&k)]));assert!(cmd(&["pkey","-in",path(&k),"-pubout","-outform","DER","-out",path(&p)]));assert!(cmd(&["pkeyutl","-sign","-inkey",path(&k),"-rawin","-in",path(&m),"-out",path(&s)]));keys.push(fs::read(p).unwrap());sigs.push(fs::read(s).unwrap());}(keys,sigs)}
#[test]fn valid_quorum(){let d=[7;32];let(k,s)=fixture(d);assert!(verify(&k,&s,d,d));}
#[test]fn adversarial_quorum(){let d=[7;32];let(k,s)=fixture(d);assert!(!verify(&k,&s,d,[8;32]));assert!(!verify(&k,&s[..2],d,d));for i in 0..3{let mut q=s.clone();q[i][0]^=1;assert!(!verify(&k,&q,d,d));let mut p=k.clone();p[i]=k[(i+1)%3].clone();assert!(!verify(&p,&s,d,d));}let(mut p,_)=fixture(d);p[1]=k[1].clone();p[2]=k[2].clone();assert!(!verify(&p,&s,d,d));}
#[test]fn substituted_trust_limitation(){let d=[7;32];let e=[8;32];let(k,s)=fixture(d);let(p,q)=fixture(e);assert!(!verify(&k,&q,d,e));assert!(verify(&p,&q,e,e));assert!(verify(&k,&s,d,d));}
