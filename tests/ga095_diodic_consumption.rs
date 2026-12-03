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

use std::sync::Mutex;
const LIMIT:usize=1024;
type Record=(H,H);
struct Registry{e:H,used:Mutex<Vec<Record>>}
impl Registry{
fn consume(&self,k:&[Vec<u8>],s:&[Vec<u8>],c:H,r:H)->bool{if !check(k,s,self.e,c,r){return false;}let mut u=self.used.lock().unwrap();if u.len()>=LIMIT||u.iter().any(|x|x.0==r){return false;}u.push((r,c));true}
fn snapshot(&self)->Vec<u8>{let u=self.used.lock().unwrap();let mut b=b"GA95".to_vec();b.extend(self.e);b.extend((u.len()as u32).to_be_bytes());for(r,c)in u.iter(){b.extend(r);b.extend(c);}let h=Sha256::digest(&b);b.extend(h);b}
fn restore(b:&[u8],e:H)->Option<Self>{if b.len()<72||&b[..4]!=b"GA95"||b[4..36]!=e{return None;}let n=u32::from_be_bytes(b[36..40].try_into().ok()?)as usize;if n>LIMIT||b.len()!=72+64*n||Sha256::digest(&b[..b.len()-32])[..]!=b[b.len()-32..]{return None;}let mut u:Vec<Record>=Vec::new();for x in b[40..b.len()-32].chunks_exact(64){let r=x[..32].try_into().ok()?;let c=x[32..].try_into().ok()?;if u.iter().any(|y|y.0==r){return None;}u.push((r,c));}Some(Self{e,used:Mutex::new(u)})}
}
#[test]fn restart_replay(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let u=Registry{e,used:Mutex::new(vec![])};assert!(u.consume(&k,&s,c,r));let b=u.snapshot();let v=Registry::restore(&b,e).unwrap();assert!(!v.consume(&k,&s,c,r));assert_eq!(v.snapshot(),b);assert!(check(&k,&s,e,c,r));for i in 0..b.len(){assert!(Registry::restore(&b[..i],e).is_none());}}
#[test]fn concurrent_consumption(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let u=Registry{e,used:Mutex::new(vec![])};let(x,y)=std::thread::scope(|t|{let a=t.spawn(||u.consume(&k,&s,c,r));let b=t.spawn(||u.consume(&k,&s,c,r));(a.join().unwrap(),b.join().unwrap())});assert_ne!(x,y);assert_eq!(u.used.lock().unwrap().len(),1);}
#[test]fn invalid_signature_and_capacity(){let c=[7;32];let r=[9;32];let(k,mut s,e)=fixture(c,r);let u=Registry{e,used:Mutex::new(vec![])};s[0][0]^=1;assert!(!u.consume(&k,&s,c,r));assert!(u.used.lock().unwrap().is_empty());s[0][0]^=1;for i in 0..LIMIT{let mut id=[0;32];id[..4].copy_from_slice(&(i as u32).to_be_bytes());u.used.lock().unwrap().push((id,c));}let b=u.snapshot();assert!(!u.consume(&k,&s,c,r));assert_eq!(u.snapshot(),b);assert!(Registry::restore(&b,e).is_some());}
