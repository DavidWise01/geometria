//! GA111: distinct identity, analytic fitness and ancestry verification roles.
use crate::{anton::{self,Cell,Policy},soa_lab,soa_swarm::Strategy,soa_hive};
use sha2::{Digest,Sha256};
pub const LIMIT:usize=1024;
pub type Hash=[u8;32];
fn rank(p:Strategy)->Option<u8>{match p{Strategy::Fixed=>Some(0),Strategy::Quotient=>Some(1),Strategy::Run(w)if(1..=12).contains(&w)=>Some(w+1),_=>None}}
fn valid(s:&[Cell])->bool{!s.is_empty()&&s.len()<=65536&&s.iter().all(|&(i,j)|i<48&&j<36)}
pub fn identity(s:&[Cell],p:Strategy)->bool{if !valid(s){return false}match p{Strategy::Fixed|Strategy::Quotient=>{let m=if p==Strategy::Fixed{Policy::Fixed}else{Policy::Quotient};anton::encode(s,m).and_then(|b|anton::decode(&b,s.len(),m)).as_deref()==Some(s)},Strategy::Run(w)=>soa_lab::encode(s,w).and_then(|b|soa_lab::decode(&b,s.len(),w)).as_deref()==Some(s)}}
pub fn analytic(s:&[Cell],p:Strategy)->Option<usize>{if !valid(s){return None}rank(p)?;Some(match p{Strategy::Fixed=>11*s.len(),Strategy::Quotient=>s.iter().map(|&(i,j)|9+usize::from(i!=0&&i!=24)+usize::from(j!=0&&j!=18)).sum(),Strategy::Run(w)=>{let mut total=0;let mut start=0;while start<s.len(){let mut end=start+1;while end<s.len()&&s[end]==s[start]{end+=1}let cap=1usize<<w;total+=((end-start+cap-1)/cap)*(11+w as usize);start=end;}total}})}
pub fn fitness(s:&[Cell],p:Strategy,bits:usize)->bool{let mut best=None;for q in [Strategy::Fixed,Strategy::Quotient].into_iter().chain((1..=12).map(Strategy::Run)){let Some(n)=analytic(s,q)else{return false};let k=(n,rank(q).unwrap());if best.map_or(true,|b|k<b){best=Some(k)}}rank(p).is_some_and(|r|best==Some((bits,r)))}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Receipt{pub tick:u32,pub strategy:Strategy,pub bits:u32,pub input:Hash,pub prior:Hash,pub digest:Hash}
fn input(s:&[Cell])->Hash{let mut h=Sha256::new();h.update(b"SOA111X");h.update((s.len()as u32).to_be_bytes());for &(i,j)in s{h.update([i as u8,j as u8]);}h.finalize().into()}
fn digest(r:&Receipt)->Option<Hash>{let mut h=Sha256::new();h.update(b"SOA111");h.update(r.tick.to_be_bytes());h.update([rank(r.strategy)?]);h.update(r.bits.to_be_bytes());h.update(r.input);h.update(r.prior);Some(h.finalize().into())}
pub fn ancestry(v:&[Receipt],anchor:(usize,Hash))->bool{if v.len()>LIMIT||anchor.0>v.len()||(anchor.0==0&&anchor.1!=[0;32]){return false}let mut p=[0;32];for(i,r)in v.iter().enumerate(){if r.tick!=i as u32+1||r.prior!=p||digest(r)!=Some(r.digest){return false}p=r.digest;if i+1==anchor.0&&p!=anchor.1{return false}}true}
pub fn admit(v:&mut Vec<Receipt>,s:&[Cell],p:Strategy,bits:usize,anchor:(usize,Hash))->Option<Receipt>{if v.len()>=LIMIT||!identity(s,p)||!fitness(s,p,bits)||!ancestry(v,anchor){return None}let mut r=Receipt{tick:v.len()as u32+1,strategy:p,bits:bits.try_into().ok()?,input:input(s),prior:v.last().map_or([0;32],|r|r.digest),digest:[0;32]};r.digest=digest(&r)?;v.push(r.clone());Some(r)}
pub fn step(v:&mut Vec<Receipt>,s:&[Cell],anchor:(usize,Hash))->Option<Receipt>{let(p,b)=soa_hive::route(s)?;admit(v,s,p,b,anchor)}
