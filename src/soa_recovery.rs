//! GA117: Linux process identity and conservative recovery evidence.
use crate::{soa_witnesses::Hash,soa_finality::{self,State}};
use sha2::{Digest,Sha256};
use std::{fs,path::Path};
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Owner{pub boot:String,pub pid:u32,pub start:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Liveness{Active,Inactive,Unknown}
fn boot()->Option<String>{let b=fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;let b=b.trim();if b.len()!=36{return None}Some(b.to_owned())}
fn start(s:&str)->Option<u64>{s.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()}
pub fn current()->Option<Owner>{let pid=std::process::id();Some(Owner{boot:boot()?,pid,start:start(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)?})}
pub fn liveness(o:&Owner)->Liveness{if o.pid==0||o.start==0||boot().as_deref()!=Some(&o.boot){return Liveness::Unknown}match fs::read_to_string(format!("/proc/{}/stat",o.pid)){Ok(s)=>match start(&s){Some(t)if t==o.start=>Liveness::Active,Some(_)=>Liveness::Inactive,None=>Liveness::Unknown},Err(e)if e.kind()==std::io::ErrorKind::NotFound=>Liveness::Inactive,Err(_)=>Liveness::Unknown}}
fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
pub fn owner_bytes(o:&Owner)->Vec<u8>{format!("SOA117\\n{}\\n{}\\n{}\\n",o.boot,o.pid,o.start).into_bytes()}
pub fn evidence(dir:&Path,intent:&[u8],anchor:Hash,enrollment:Hash,owner:&Owner,owner_anchor:Hash)->Option<Hash>{if hash(&owner_bytes(owner))!=owner_anchor||liveness(owner)!=Liveness::Inactive{return None}if !dir.join("lock").is_dir(){return None}let registry=fs::read(dir.join("registry")).ok()?;if registry.len()>140362{return None}let pending=match fs::read(dir.join("pending")){Ok(b)if b.len()<=140362=>Some(b),Err(e)if e.kind()==std::io::ErrorKind::NotFound=>None,_=>return None};let state=soa_finality::reconcile(dir,intent,anchor,enrollment);if state!=State::Committed{return None}let mut h=Sha256::new();h.update(b"SOA117E");h.update(owner_anchor);h.update(anchor);h.update(enrollment);h.update(hash(&registry));match pending{Some(b)=>{h.update([1]);h.update(hash(&b));},None=>h.update([0])}Some(h.finalize().into())}
