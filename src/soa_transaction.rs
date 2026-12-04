//! GA115: signed intent retention before registry consumption.
use crate::{anton::Cell,soa_swarm::Strategy,soa_witnesses::Hash,soa_finality as f,soa_consumption as c};
use std::{fs,path::Path};
#[derive(Debug,PartialEq,Eq)]pub enum Outcome{Before,Committed{snapshot:Hash,intent:Hash},Hold}
pub fn execute(dir:&Path,path:&Path,old:Hash,enrollment:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],challenge:Hash)->Outcome{
let Some(intent)=f::prepare(dir,old,enrollment,s,p,bits,keys,sigs,challenge)else{return Outcome::Hold};
let Some(h)=f::retain(path,&intent)else{return Outcome::Hold};
let Ok(retained)=fs::read(path)else{return Outcome::Hold};
if retained!=intent||f::reconcile(dir,&retained,h,enrollment)!=f::State::Before{return Outcome::Hold}
let Some(snapshot)=c::consume(dir,enrollment,old,s,p,bits,keys,sigs,challenge)else{return Outcome::Hold};
if f::reconcile(dir,&retained,h,enrollment)!=f::State::Committed{return Outcome::Hold}
Outcome::Committed{snapshot,intent:h}}
pub fn recover(dir:&Path,path:&Path,h:Hash,enrollment:Hash)->f::State{let Ok(b)=fs::read(path)else{return f::State::Hold};f::reconcile(dir,&b,h,enrollment)}
