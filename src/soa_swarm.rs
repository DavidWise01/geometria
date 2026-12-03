//! GA109: three specialist families, conservative routing, shared evidence.
use crate::{anton::{self,Cell,Policy},soa_lab};
use sha2::{Digest,Sha256};
pub const LIMIT:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Strategy{Fixed,Quotient,Run(u8)}
fn code(s:Strategy)->u8{match s{Strategy::Fixed=>0,Strategy::Quotient=>1,Strategy::Run(w)=>w+1}}
pub fn score(s:&[Cell],p:Strategy)->Option<usize>{if s.is_empty(){return None}let (b,d)=match p{Strategy::Fixed|Strategy::Quotient=>{let m=if p==Strategy::Fixed{Policy::Fixed}else{Policy::Quotient};let b=anton::encode(s,m)?;let d=anton::decode(&b,s.len(),m)?;(b,d)},Strategy::Run(w)=>{let b=soa_lab::encode(s,w)?;let d=soa_lab::decode(&b,s.len(),w)?;(b,d)}};if d==s{Some(b.len())}else{None}}
pub fn route(s:&[Cell])->Option<(Strategy,usize)>{let mut best=(Strategy::Fixed,score(s,Strategy::Fixed)?);for p in std::iter::once(Strategy::Quotient).chain((1..=12).map(Strategy::Run)){let n=score(s,p)?;if (n,code(p))<(best.1,code(best.0)){best=(p,n)}}Some(best)}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Receipt{pub tick:u32,pub strategy:Strategy,pub bits:u32,pub input:[u8;32],pub previous:[u8;32],pub digest:[u8;32]}
fn input(s:&[Cell])->[u8;32]{let mut h=Sha256::new();h.update(b"SOA109X");h.update((s.len() as u32).to_be_bytes());for &(i,j)in s{h.update([i as u8,j as u8]);}h.finalize().into()}
fn digest(r:&Receipt)->[u8;32]{let mut h=Sha256::new();h.update(b"SOA109");h.update(r.tick.to_be_bytes());h.update([code(r.strategy)]);h.update(r.bits.to_be_bytes());h.update(r.input);h.update(r.previous);h.finalize().into()}
#[derive(Default)]pub struct Swarm{log:Vec<Receipt>}
impl Swarm{pub fn records(&self)->&[Receipt]{&self.log}pub fn step(&mut self,s:&[Cell])->Option<Receipt>{if self.log.len()>=LIMIT{return None}let (strategy,bits)=route(s)?;let mut r=Receipt{tick:self.log.len()as u32+1,strategy,bits:bits.try_into().ok()?,input:input(s),previous:self.log.last().map_or([0;32],|r|r.digest),digest:[0;32]};r.digest=digest(&r);self.log.push(r.clone());Some(r)}}
pub fn reconcile(v:&[Receipt],inputs:&[Vec<Cell>])->bool{if v.len()!=inputs.len()||v.len()>LIMIT{return false}let mut s=Swarm::default();for(r,x)in v.iter().zip(inputs){if s.step(x).as_ref()!=Some(r){return false}}true}
