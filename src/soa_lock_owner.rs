//! GA118: acquisition-time writer identity record.
use crate::{soa_recovery::{self,Owner,Liveness},soa_witnesses::Hash};
use sha2::{Digest,Sha256};
use std::{fs,io::Write,path::Path};
pub const SIZE:usize=150;
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Ownership{pub owner:Owner,pub enrollment:Hash,pub prior:Hash,pub challenge:Hash}
pub fn encode(x:&Ownership)->Option<Vec<u8>>{if x.owner.boot.len()!=36||!x.owner.boot.bytes().all(|b|b.is_ascii_hexdigit()||b==b'-')||x.owner.pid==0||x.owner.start==0{return None}let mut b=b"SOA118".to_vec();b.extend(x.owner.boot.as_bytes());b.extend(x.owner.pid.to_be_bytes());b.extend(x.owner.start.to_be_bytes());b.extend(x.enrollment);b.extend(x.prior);b.extend(x.challenge);Some(b)}
pub fn decode(b:&[u8])->Option<Ownership>{if b.len()!=SIZE||&b[..6]!=b"SOA118"{return None}let x=Ownership{owner:Owner{boot:std::str::from_utf8(&b[6..42]).ok()?.to_owned(),pid:u32::from_be_bytes(b[42..46].try_into().ok()?),start:u64::from_be_bytes(b[46..54].try_into().ok()?)},enrollment:b[54..86].try_into().ok()?,prior:b[86..118].try_into().ok()?,challenge:b[118..150].try_into().ok()?};if encode(&x)?.as_slice()!=b{return None}Some(x)}
pub fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
pub(crate) fn record(lock:&Path,e:Hash,p:Hash,c:Hash)->Option<Hash>{let x=Ownership{owner:soa_recovery::current()?,enrollment:e,prior:p,challenge:c};let b=encode(&x)?;let mut f=fs::OpenOptions::new().write(true).create_new(true).open(lock.join("owner")).ok()?;f.write_all(&b).ok()?;f.sync_all().ok()?;fs::File::open(lock).ok()?.sync_all().ok()?;fs::File::open(lock.parent()?).ok()?.sync_all().ok()?;Some(hash(&b))}
pub fn inspect(lock:&Path,expected:Hash,e:Hash,p:Hash,c:Hash)->Option<Liveness>{let b=fs::read(lock.join("owner")).ok()?;if hash(&b)!=expected{return None}let x=decode(&b)?;if (x.enrollment,x.prior,x.challenge)!=(e,p,c){return None}Some(soa_recovery::liveness(&x.owner))}
