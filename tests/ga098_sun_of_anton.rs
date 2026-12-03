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

#[derive(Clone)]struct Finality{n:u32,head:H,prev:H,sig:Vec<u8>}
fn final_message(e:H,f:&Finality)->Vec<u8>{[b"GA97F".as_slice(),&e,&f.n.to_be_bytes(),&f.head,&f.prev].concat()}
fn final_hash(e:H,f:&Finality)->H{let mut h=Sha256::new();h.update(final_message(e,f));h.update(&f.sig);h.finalize().into()}
fn final_verify(key:&[u8],e:H,f:&Finality)->bool{if key.len()!=44||key[..12]!=[0x30,0x2a,0x30,0x05,0x06,0x03,0x2b,0x65,0x70,0x03,0x21,0]||f.sig.len()!=64{return false;}let d=Dir::new();let p=d.0.join("pub");let m=d.0.join("msg");let s=d.0.join("sig");fs::write(&p,key).unwrap();fs::write(&m,final_message(e,f)).unwrap();fs::write(&s,&f.sig).unwrap();cmd(&["pkeyutl","-verify","-pubin","-keyform","DER","-inkey",path(&p),"-rawin","-in",path(&m),"-sigfile",path(&s)])}
fn qualify(k:&[Vec<u8>],e:H,v:&[Admission],key:&[u8],chain:&[Finality],retained:(usize,H))->bool{if k.iter().any(|x|x==key)||chain.len()>LIMIT||retained.0>chain.len()||!audit(k,e,v,(0,[0;32])){return false;}let mut prev=[0;32];let mut n=0;if retained.0==0&&retained.1!=prev{return false;}for(i,f)in chain.iter().enumerate(){if f.n<=n||f.n as usize>v.len()||f.prev!=prev||v[f.n as usize-1].head!=f.head||!final_verify(key,e,f){return false;}n=f.n;prev=final_hash(e,f);if i+1==retained.0&&prev!=retained.1{return false;}}!chain.is_empty()&&n as usize==v.len()}
fn keypair(d:&Dir)->Vec<u8>{let k=d.0.join("external");let p=d.0.join("external.pub");assert!(cmd(&["genpkey","-algorithm","ED25519","-out",path(&k)]));assert!(cmd(&["pkey","-in",path(&k),"-pubout","-outform","DER","-out",path(&p)]));fs::read(p).unwrap()}
fn sign(d:&Dir,e:H,n:u32,head:H,prev:H)->Finality{let mut f=Finality{n,head,prev,sig:vec![]};let m=d.0.join("final.msg");let s=d.0.join("final.sig");fs::write(&m,final_message(e,&f)).unwrap();assert!(cmd(&["pkeyutl","-sign","-inkey",path(&d.0.join("external")),"-rawin","-in",path(&m),"-out",path(&s)]));f.sig=fs::read(s).unwrap();f}

fn series()->(Vec<Vec<u8>>,H,Vec<Admission>){
let d=Dir::new();let mut keys=Vec::new();
for i in 0..3{let k=d.0.join(format!("key{i}"));let p=d.0.join(format!("pub{i}"));assert!(cmd(&["genpkey","-algorithm","ED25519","-out",path(&k)]));assert!(cmd(&["pkey","-in",path(&k),"-pubout","-outform","DER","-out",path(&p)]));keys.push(fs::read(p).unwrap());}
let e=enroll(&keys).unwrap();let mut v=vec![];
for j in 1..=9u8{let c=[j;32];let r=[j+32;32];let mut sigs=Vec::new();for i in 0..3{let m=d.0.join(format!("msg{i}"));let s=d.0.join(format!("sig{i}"));fs::write(&m,message(e,c,r,i as u8)).unwrap();assert!(cmd(&["pkeyutl","-sign","-inkey",path(&d.0.join(format!("key{i}"))),"-rawin","-in",path(&m),"-out",path(&s)]));sigs.push(fs::read(s).unwrap());}assert!(append(&keys,e,&mut v,(0,[0;32]),c,r,sigs));}
(keys,e,v)}
#[test]fn sun_of_anton_succession(){let(k,e,v)=series();let d=Dir::new();let p=keypair(&d);let mut f=vec![];let mut prev=[0;32];for n in [3,6,9]{let x=sign(&d,e,n,v[n as usize-1].head,prev);prev=final_hash(e,&x);f.push(x);}let anchor=(1,final_hash(e,&f[0]));assert!(qualify(&k,e,&v[..3],&p,&f[..1],anchor));assert!(qualify(&k,e,&v[..6],&p,&f[..2],anchor));assert!(qualify(&k,e,&v,&p,&f,anchor));let tip=(3,prev);assert!(!qualify(&k,e,&v[..6],&p,&f[..2],tip));assert!(!qualify(&k,e,&v,&p,&f[..2],anchor));let mut q=f.clone();q.swap(1,2);assert!(!qualify(&k,e,&v,&p,&q,anchor));let mut q=f.clone();q[1]=sign(&d,e,6,v[5].head,[0;32]);assert!(!qualify(&k,e,&v,&p,&q,anchor));let mut q=f.clone();q[2]=sign(&d,e,9,[42;32],final_hash(e,&f[1]));assert!(!qualify(&k,e,&v,&p,&q,anchor));}
#[test]fn signed_branch_retention(){let(k,e,v)=series();let d=Dir::new();let p=keypair(&d);let a=sign(&d,e,3,v[2].head,[0;32]);let b=sign(&d,e,9,v[8].head,final_hash(e,&a));let alt=sign(&d,e,6,v[5].head,[0;32]);let last=sign(&d,e,9,v[8].head,final_hash(e,&alt));let anchor=(1,final_hash(e,&a));assert!(qualify(&k,e,&v,&p,&[a,b],anchor));assert!(qualify(&k,e,&v,&p,&[alt.clone(),last.clone()],(0,[0;32])));assert!(!qualify(&k,e,&v,&p,&[alt,last],anchor));}
