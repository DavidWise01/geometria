//! GA115: signed intent retention before registry consumption.
use crate::{anton::Cell,soa_swarm::Strategy,soa_witnesses::Hash,soa_finality as f,soa_consumption as c};
use std::{fs,path::Path};
#[derive(Debug,PartialEq,Eq)]pub enum Outcome{Before,Committed{snapshot:Hash,intent:Hash},Hold}
pub fn execute_observed(dir:&Path,path:&Path,old:Hash,enrollment:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],challenge:Hash,observe:&mut impl FnMut(u8))->Outcome{
let Some(intent)=f::prepare(dir,old,enrollment,s,p,bits,keys,sigs,challenge)else{return Outcome::Hold};
let Some(h)=f::retain(path,&intent)else{return Outcome::Hold};
observe(1);
let Ok(retained)=fs::read(path)else{return Outcome::Hold};
if retained!=intent||f::reconcile(dir,&retained,h,enrollment)!=f::State::Before{return Outcome::Hold}
let Some(snapshot)=c::consume_observed(dir,enrollment,old,s,p,bits,keys,sigs,challenge,observe)else{return Outcome::Hold};
observe(5);
if f::reconcile(dir,&retained,h,enrollment)!=f::State::Committed{return Outcome::Hold}
Outcome::Committed{snapshot,intent:h}}
pub fn recover(dir:&Path,path:&Path,h:Hash,enrollment:Hash)->f::State{let Ok(b)=fs::read(path)else{return f::State::Hold};f::reconcile(dir,&b,h,enrollment)}

pub fn execute(dir:&Path,path:&Path,old:Hash,enrollment:Hash,s:&[Cell],p:Strategy,bits:usize,keys:&[Vec<u8>],sigs:&[Vec<u8>],challenge:Hash)->Outcome{execute_observed(dir,path,old,enrollment,s,p,bits,keys,sigs,challenge,&mut |_|{})}
