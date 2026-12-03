//! GA114: retained signed intent and read-only interruption reconciliation.
use crate::{soa_consumption as c,soa_embassy as e,soa_witnesses::Hash,soa_swarm::Strategy,anton::Cell};
use sha2::{Digest,Sha256};
use std::{fs,io::Write,path::Path};
fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
#[derive(Debug,PartialEq,Eq)]pub enum State{Before,Committed,Hold}
pub fn prepare(dir:&Path,old:Hash,enrollment:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],challenge:Hash)->Option<Vec<u8>>{
let mut v=c::read(dir,enrollment,old)?;if v.len()>=c::LIMIT||v.iter().any(|x|x.challenge==challenge){return None}
let receipts:Vec<_>=v.iter().map(|x|x.receipt.clone()).collect();let anchor=(receipts.len(),receipts.last().map_or([0;32],|r|r.digest));let r=e::propose(&receipts,s,p,bits,anchor)?;if !e::verify(keys,sigs,enrollment,&r,challenge){return None}
v.push(c::Entry{challenge,receipt:r});let next=c::encode(enrollment,&v)?;let mut out=b"SOA114".to_vec();out.extend(old);out.extend(enrollment);out.extend((next.len()as u32).to_be_bytes());out.extend(next);for k in keys{out.extend(k)}for sig in sigs{out.extend(sig)}Some(out)}
pub fn retain(path:&Path,intent:&[u8])->Option<Hash>{let mut f=fs::OpenOptions::new().write(true).create_new(true).open(path).ok()?;f.write_all(intent).ok()?;f.sync_all().ok()?;fs::File::open(path.parent()?).ok()?.sync_all().ok()?;Some(hash(intent))}
fn inspect(intent:&[u8],expected:Hash,enrollment:Hash)->Option<(Hash,Hash)>{if intent.len()<74+324||hash(intent)!=expected||&intent[..6]!=b"SOA114"||intent[38..70]!=enrollment{return None}let old:Hash=intent[6..38].try_into().ok()?;let n=u32::from_be_bytes(intent[70..74].try_into().ok()?)as usize;if n>140362||intent.len()!=74+n+324{return None}let next=&intent[74..74+n];let mut v=c::decode(next,enrollment,(0,[0;32]))?;let last=v.pop()?;if hash(&c::encode(enrollment,&v)?)!=old{return None}let keys:Vec<_>=intent[74+n..74+n+132].chunks_exact(44).map(|x|x.to_vec()).collect();let sigs:Vec<_>=intent[74+n+132..].chunks_exact(64).map(|x|x.to_vec()).collect();if !e::verify(&keys,&sigs,enrollment,&last.receipt,last.challenge){return None}Some((old,hash(next)))}
pub fn reconcile(dir:&Path,intent:&[u8],expected:Hash,enrollment:Hash)->State{let Some((old,new))=inspect(intent,expected,enrollment)else{return State::Hold};let Ok(b)=fs::read(dir.join("registry"))else{return State::Hold};let observed=hash(&b);if observed==new{State::Committed}else if observed==old&&!dir.join("pending").exists()&&!dir.join("lock").exists(){State::Before}else{State::Hold}}
