//! GA112: role-separated Ed25519 authorization using OpenSSL.
use crate::{anton::Cell,soa_swarm::Strategy,soa_witnesses::{self as w,Hash,Receipt}};
use sha2::{Digest,Sha256};
use std::{fs,process::Command,sync::atomic::{AtomicU64,Ordering}};
static NEXT:AtomicU64=AtomicU64::new(0);
const DER:[u8;12]=[48,42,48,5,6,3,43,101,112,3,33,0];
pub fn enroll(keys:&[Vec<u8>])->Option<Hash>{if keys.len()!=3||keys.iter().any(|k|k.len()!=44||k[..12]!=DER)||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return None}let mut h=Sha256::new();h.update(b"SOA112E");for k in keys{h.update(&k[12..]);}Some(h.finalize().into())}
pub fn message(e:Hash,r:&Receipt,challenge:Hash,role:u8)->Vec<u8>{[b"SOA112".as_slice(),&e,&r.input,&r.digest,&r.prior,&challenge,&[role]].concat()}
pub fn verify(keys:&[Vec<u8>],sigs:&[Vec<u8>],e:Hash,r:&Receipt,c:Hash)->bool{if enroll(keys)!=Some(e)||sigs.len()!=3||sigs.iter().any(|s|s.len()!=64){return false}let dir=std::env::temp_dir().join(format!("soa112-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));if fs::create_dir(&dir).is_err(){return false}let result=(||->Option<()>{for i in 0..3{let p=dir.join("pub");let s=dir.join("sig");let m=dir.join("msg");fs::write(&p,&keys[i]).ok()?;fs::write(&s,&sigs[i]).ok()?;fs::write(&m,message(e,r,c,i as u8)).ok()?;if !Command::new("openssl").args(["pkeyutl","-verify","-pubin","-keyform","DER","-inkey"]).arg(p).args(["-rawin","-in"]).arg(m).arg("-sigfile").arg(s).output().ok()?.status.success(){return None}}Some(())})();let _=fs::remove_dir_all(dir);result.is_some()}
pub fn propose(v:&[Receipt],s:&[Cell],p:Strategy,bits:usize,anchor:(usize,Hash))->Option<Receipt>{let mut copy=v.to_vec();w::admit(&mut copy,s,p,bits,anchor)}
pub fn admit(v:&mut Vec<Receipt>,s:&[Cell],p:Strategy,bits:usize,anchor:(usize,Hash),keys:&[Vec<u8>],sigs:&[Vec<u8>],e:Hash,c:Hash)->Option<Receipt>{let r=propose(v,s,p,bits,anchor)?;if !verify(keys,sigs,e,&r,c){return None}v.push(r.clone());Some(r)}
