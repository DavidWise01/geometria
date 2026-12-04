//! GA113: durable one-use signed authorization registry, Linux/Unix filesystem.
use crate::{anton::Cell,soa_swarm::Strategy,soa_witnesses::{self,Hash,Receipt},soa_embassy};
use sha2::{Digest,Sha256};
use std::{fs,io::Write,path::Path};
pub const LIMIT:usize=1024;
const SIZE:usize=137;
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Entry{pub challenge:Hash,pub receipt:Receipt}
fn rank(p:Strategy)->Option<u8>{match p{Strategy::Fixed=>Some(0),Strategy::Quotient=>Some(1),Strategy::Run(w)if(1..=12).contains(&w)=>Some(w+1),_=>None}}
fn strategy(n:u8)->Option<Strategy>{match n{0=>Some(Strategy::Fixed),1=>Some(Strategy::Quotient),2..=13=>Some(Strategy::Run(n-1)),_=>None}}
fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
pub fn encode(e:Hash,v:&[Entry])->Option<Vec<u8>>{if v.len()>LIMIT{return None}let mut b=b"SOA113".to_vec();b.extend(e);b.extend((v.len()as u32).to_be_bytes());for x in v{let r=&x.receipt;b.extend(x.challenge);b.extend(r.tick.to_be_bytes());b.push(rank(r.strategy)?);b.extend(r.bits.to_be_bytes());b.extend(r.input);b.extend(r.prior);b.extend(r.digest);}let h=hash(&b);b.extend(h);Some(b)}
pub fn decode(b:&[u8],e:Hash,anchor:(usize,Hash))->Option<Vec<Entry>>{if b.len()<74||&b[..6]!=b"SOA113"||b[6..38]!=e{return None}let n=u32::from_be_bytes(b[38..42].try_into().ok()?)as usize;if n>LIMIT||b.len()!=74+n*SIZE||hash(&b[..b.len()-32])!=b[b.len()-32..]{return None}let mut v=vec![];let mut seen=std::collections::BTreeSet::new();for x in b[42..b.len()-32].chunks_exact(SIZE){let c:Hash=x[..32].try_into().ok()?;if !seen.insert(c){return None}v.push(Entry{challenge:c,receipt:Receipt{tick:u32::from_be_bytes(x[32..36].try_into().ok()?),strategy:strategy(x[36])?,bits:u32::from_be_bytes(x[37..41].try_into().ok()?),input:x[41..73].try_into().ok()?,prior:x[73..105].try_into().ok()?,digest:x[105..137].try_into().ok()?}})}let receipts:Vec<_>=v.iter().map(|x|x.receipt.clone()).collect();if !soa_witnesses::ancestry(&receipts,anchor){return None}Some(v)}
struct Lock<'a>(&'a Path);
impl Drop for Lock<'_>{fn drop(&mut self){let _=fs::remove_file(self.0.join("owner"));let _=fs::remove_dir(self.0);}}
fn write_observed(dir:&Path,b:&[u8],observe:&mut impl FnMut(u8))->Option<()>{let tmp=dir.join("pending");let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&tmp).ok()?;f.write_all(b).ok()?;f.sync_all().ok()?;observe(2);drop(f);fs::rename(tmp,dir.join("registry")).ok()?;observe(3);fs::File::open(dir).ok()?.sync_all().ok()?;observe(4);Some(())}
pub fn initialize(dir:&Path,e:Hash)->Option<Hash>{fs::create_dir(dir).ok()?;let b=encode(e,&[])?;write_observed(dir,&b,&mut |_|{})?;Some(hash(&b))}
pub fn read(dir:&Path,e:Hash,expected:Hash)->Option<Vec<Entry>>{let b=fs::read(dir.join("registry")).ok()?;if hash(&b)!=expected{return None}decode(&b,e,(0,[0;32]))}
fn consume_core(dir:&Path,e:Hash,expected:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],c:Hash,observe:&mut impl FnMut(u8),custody:&mut impl FnMut(&Path,Hash)->Option<()>)->Option<Hash>{let lp=dir.join("lock");fs::create_dir(&lp).ok()?;let _lock=Lock(&lp);let owner=crate::soa_lock_owner::record(&lp,e,expected,c)?;custody(&lp,owner)?;let mut v=read(dir,e,expected)?;if v.len()>=LIMIT||v.iter().any(|x|x.challenge==c){return None}let mut receipts:Vec<_>=v.iter().map(|x|x.receipt.clone()).collect();let anchor=(receipts.len(),receipts.last().map_or([0;32],|r|r.digest));let r=soa_embassy::admit(&mut receipts,s,p,bits,anchor,keys,sigs,e,c)?;v.push(Entry{challenge:c,receipt:r});let b=encode(e,&v)?;write_observed(dir,&b,observe)?;Some(hash(&b))}

pub fn consume(dir:&Path,e:Hash,expected:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],c:Hash)->Option<Hash>{consume_observed(dir,e,expected,s,p,bits,keys,sigs,c,&mut |_|{})}

pub(crate) fn consume_observed(dir:&Path,e:Hash,expected:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],c:Hash,observe:&mut impl FnMut(u8))->Option<Hash>{consume_core(dir,e,expected,s,p,bits,keys,sigs,c,observe,&mut |_,_|Some(()))}
pub fn consume_external(dir:&Path,external:&Path,e:Hash,expected:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],c:Hash)->Option<Hash>{consume_core(dir,e,expected,s,p,bits,keys,sigs,c,&mut |_|{},&mut |lock,h|crate::soa_external_owner::retain(lock,external,h))}

/// GA120 opt-in authenticated ownership path. The witness callback runs under the acquired lock.
pub fn consume_signed_owner(dir:&Path,external:&Path,e:Hash,expected:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],c:Hash,ack:&mut impl FnMut(Hash)->Option<Vec<Vec<u8>>>)->Option<Hash>{consume_core(dir,e,expected,s,p,bits,keys,sigs,c,&mut |_|{},&mut |lock,h|{let a=ack(h)?;crate::soa_sovereign_embassy::retain(lock,external,h,e,keys,&a)?;Some(())})}
