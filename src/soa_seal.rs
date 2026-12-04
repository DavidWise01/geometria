//! GA123: canonical finality seal and read-only reconciliation.
use crate::{soa_unified::Finality,soa_witnesses::Hash,soa_lock_owner as o,soa_finality as f,soa_sovereign_embassy as a,soa_consumption as c};
use std::{fs,io::Write,path::Path};
pub const SIZE:usize=166;
pub fn encode(x:&Finality)->Vec<u8>{let mut b=b"SOA123".to_vec();b.extend(x.snapshot);b.extend(x.intent);b.extend(x.owner);b.extend(x.acknowledgment);let h=o::hash(&b);b.extend(h);b}
pub fn decode(b:&[u8],expected:Hash)->Option<Finality>{if b.len()!=SIZE||&b[..6]!=b"SOA123"||o::hash(b)!=expected||o::hash(&b[..134])!=b[134..]{return None}Some(Finality{snapshot:b[6..38].try_into().ok()?,intent:b[38..70].try_into().ok()?,owner:b[70..102].try_into().ok()?,acknowledgment:b[102..134].try_into().ok()?})}
pub fn verify(x:&Finality,dir:&Path,intent_path:&Path,external:&Path,e:Hash)->bool{
let Some(entries)=c::read(dir,e,x.snapshot)else{return false};let Some(last)=entries.last()else{return false};
let Ok(intent)=fs::read(intent_path)else{return false};let Ok(raw)=fs::read(external.join("owner-receipt"))else{return false};
let Some(owner)=o::decode(&raw)else{return false};if intent.len()<74||owner.enrollment!=e||owner.challenge!=last.challenge||owner.prior!=intent[6..38]||o::hash(&raw)!=x.owner{return false}
f::reconcile(dir,&intent,x.intent,e)==f::State::Committed&&a::inspect(external,x.acknowledgment,e,x.owner)}
pub fn retain(path:&Path,x:&Finality,dir:&Path,intent:&Path,external:&Path,e:Hash)->Option<Hash>{if !verify(x,dir,intent,external,e){return None}let b=encode(x);let mut file=fs::OpenOptions::new().write(true).create_new(true).open(path).ok()?;file.write_all(&b).ok()?;file.sync_all().ok()?;fs::File::open(path.parent()?).ok()?.sync_all().ok()?;if fs::read(path).ok()?!=b{return None}Some(o::hash(&b))}
pub fn inspect(path:&Path,expected:Hash,dir:&Path,intent:&Path,external:&Path,e:Hash)->bool{fs::read(path).ok().and_then(|b|decode(&b,expected)).is_some_and(|x|verify(&x,dir,intent,external,e))}
