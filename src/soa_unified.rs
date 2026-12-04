//! GA122: unified signed intent and authenticated acquisition.
use crate::{anton::Cell,soa_swarm::Strategy,soa_witnesses::Hash,soa_finality as f,soa_consumption as c,soa_sovereign_embassy as a,soa_lock_owner as o};
use std::{fs,path::Path};
#[derive(Debug,PartialEq,Eq)]pub struct Finality{pub snapshot:Hash,pub intent:Hash,pub owner:Hash,pub acknowledgment:Hash}
pub fn execute(dir:&Path,intent_path:&Path,external:&Path,old:Hash,e:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],challenge:Hash,ack:&mut impl FnMut(Hash)->Option<Vec<Vec<u8>>>)->Option<Finality>{
let intent=f::prepare(dir,old,e,s,p,bits,keys,sigs,challenge)?;
let h=f::retain(intent_path,&intent)?;
if fs::read(intent_path).ok()?!=intent||f::reconcile(dir,&intent,h,e)!=f::State::Before{return None}
let mut acquisition=None;
let snapshot=c::consume_signed_owner(dir,external,e,old,s,p,bits,keys,sigs,challenge,&mut |owner|{let signatures=ack(owner)?;acquisition=Some(owner);Some(signatures)})?;
let owner=acquisition?;
let raw=fs::read(external.join("owner-receipt")).ok()?;
let record=o::decode(&raw)?;
if (record.enrollment,record.prior,record.challenge)!=(e,old,challenge)||o::hash(&raw)!=owner{return None}
let acknowledgment=o::hash(&fs::read(external.join("signed-owner")).ok()?);
if !a::inspect(external,acknowledgment,e,owner)||fs::read(intent_path).ok()?!=intent||f::reconcile(dir,&intent,h,e)!=f::State::Committed{return None}
Some(Finality{snapshot,intent:h,owner,acknowledgment})}
