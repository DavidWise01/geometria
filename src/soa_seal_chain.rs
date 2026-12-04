//! GA124: append-only chronological seal index; caller anchors the frontier.
use crate::{soa_witnesses::Hash,soa_lock_owner as o,soa_seal as s};
use std::{fs,io::{Read,Write},path::Path};
pub const LIMIT:usize=1024;
pub const SIZE:usize=244;
#[derive(Debug,PartialEq,Eq)]pub struct Link{pub index:u64,pub prior:Hash,pub seal:Hash}
fn encode(index:u64,prior:Hash,seal:&[u8])->Option<Vec<u8>>{let h=o::hash(seal);s::decode(seal,h)?;let mut b=b"SOA124".to_vec();b.extend(index.to_be_bytes());b.extend(prior);b.extend(seal);let h=o::hash(&b);b.extend(h);Some(b)}
fn decode(b:&[u8],index:u64,prior:Hash)->Option<Link>{if b.len()!=SIZE||&b[..6]!=b"SOA124"||b[6..14]!=index.to_be_bytes()||b[14..46]!=prior||o::hash(&b[..212])!=b[212..]{return None}let seal=o::hash(&b[46..212]);s::decode(&b[46..212],seal)?;Some(Link{index,prior,seal})}
fn read_bounded(path:&Path)->Option<Vec<u8>>{let mut b=Vec::new();fs::File::open(path).ok()?.take((SIZE+1)as u64).read_to_end(&mut b).ok()?;if b.len()!=SIZE{return None}Some(b)}
fn name(dir:&Path,i:usize)->std::path::PathBuf{dir.join(format!("{i:04}.seal"))}
pub fn verify(dir:&Path,count:usize,expected:Hash)->Option<Vec<Link>>{if count>LIMIT{return None}let mut links=Vec::new();let mut prior=[0;32];let mut seen=std::collections::BTreeSet::new();let mut snapshots=std::collections::BTreeSet::new();for i in 1..=count{let b=read_bounded(&name(dir,i))?;let x=decode(&b,i as u64,prior)?;let f=s::decode(&b[46..212],x.seal)?;if !seen.insert(x.seal)||!snapshots.insert(f.snapshot){return None}prior=o::hash(&b);links.push(x);}if prior!=expected{return None}let n=fs::read_dir(dir).ok()?.count();if n!=count{return None}Some(links)}
/// The caller must supply a previously verified GA123 seal anchor.
/// This index verifies structure, not historical transaction authorization.
pub fn append(dir:&Path,count:usize,expected:Hash,seal:&[u8],seal_anchor:Hash)->Option<Hash>{if count>=LIMIT{return None}let links=verify(dir,count,expected)?;let f=s::decode(seal,seal_anchor)?;for (i,x) in links.iter().enumerate(){if x.seal==seal_anchor{return None}let b=read_bounded(&name(dir,i+1))?;if s::decode(&b[46..212],x.seal)?.snapshot==f.snapshot{return None}}let b=encode((count+1)as u64,expected,seal)?;let p=name(dir,count+1);let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&p).ok()?;file.write_all(&b).ok()?;file.sync_all().ok()?;fs::File::open(dir).ok()?.sync_all().ok()?;if read_bounded(&p)?!=b{return None}let h=o::hash(&b);verify(dir,count+1,h)?;Some(h)}
