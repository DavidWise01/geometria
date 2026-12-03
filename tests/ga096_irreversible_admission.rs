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


const LIMIT:usize=1024;
#[derive(Clone,Debug,PartialEq,Eq)]struct Admission{r:H,c:H,s:Vec<Vec<u8>>,head:H}
fn link(prev:H,e:H,c:H,r:H)->H{let mut h=Sha256::new();h.update(b"GA96");h.update(prev);h.update(e);h.update(c);h.update(r);h.finalize().into()}
fn audit(k:&[Vec<u8>],e:H,v:&[Admission],p:(usize,H))->bool{if enroll(k)!=Some(e)||v.len()>LIMIT||p.0>v.len(){return false;}let mut prev=[0;32];let mut seen=std::collections::BTreeSet::new();if p.0==0&&p.1!=prev{return false;}for(i,x)in v.iter().enumerate(){if !seen.insert(x.r)||!check(k,&x.s,e,x.c,x.r)||x.head!=link(prev,e,x.c,x.r){return false;}prev=x.head;if i+1==p.0&&prev!=p.1{return false;}}true}
fn append(k:&[Vec<u8>],e:H,v:&mut Vec<Admission>,p:(usize,H),c:H,r:H,s:Vec<Vec<u8>>)->bool{if v.len()>=LIMIT||v.iter().any(|x|x.r==r)||!audit(k,e,v,p)||!check(k,&s,e,c,r){return false;}let head=link(v.last().map_or([0;32],|x|x.head),e,c,r);v.push(Admission{r,c,s,head});true}
#[test]fn retained_prefix(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let mut v=vec![];assert!(append(&k,e,&mut v,(0,[0;32]),c,r,s.clone()));let p=(1,v[0].head);assert!(audit(&k,e,&v,p));assert!(!audit(&k,e,&[],p));assert!(audit(&k,e,&[],(0,[0;32])));assert!(!append(&k,e,&mut v,p,c,r,s));}
#[test]fn mutations(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let mut v=vec![];assert!(append(&k,e,&mut v,(0,[0;32]),c,r,s));let p=(1,v[0].head);for i in 0..32{let mut q=v.clone();q[0].head[i]^=1;assert!(!audit(&k,e,&q,p));let mut h=p.1;h[i]^=1;assert!(!audit(&k,e,&v,(1,h)));}let mut q=v.clone();q[0].s[0][0]^=1;assert!(!audit(&k,e,&q,p));let mut q=v.clone();q.push(q[0].clone());assert!(!audit(&k,e,&q,p));}
#[test]fn replacement_boundary(){let c=[7;32];let r=[9;32];let(k,s,e)=fixture(c,r);let mut v=vec![];assert!(append(&k,e,&mut v,(0,[0;32]),c,r,s));let p=(1,v[0].head);let(k2,s2,e2)=fixture(c,r);let mut q=vec![];assert!(append(&k2,e2,&mut q,(0,[0;32]),c,r,s2));assert!(!audit(&k2,e2,&q,p));assert!(audit(&k2,e2,&q,(1,q[0].head)));}
