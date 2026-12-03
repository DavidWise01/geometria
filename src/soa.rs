//! SOA-100: scoped inference and bounded adaptive strategy memory.
use crate::anton::{encode,decode,Cell,Policy};
pub const LIMIT:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Task{Compress,Index,Diagnose,Purchase,PrivateData,SourceWrite,Unknown}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Scope{Allow,Review,Deny}
pub fn scope(t:Task)->Scope{match t{Task::Compress|Task::Index|Task::Diagnose=>Scope::Allow,Task::Purchase|Task::SourceWrite=>Scope::Review,_=>Scope::Deny}}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Decision{pub task:Task,pub class:usize,pub policy:Policy,pub bits:usize,pub trials:usize}
#[derive(Default)]pub struct Soa{memory:[Option<Policy>;3],log:Vec<Decision>}
pub fn class(s:&[Cell])->usize{if s.windows(2).filter(|w|w[0]==w[1]).count()*2>=s.len(){1}else if s.len()==1728{0}else{2}}
impl Soa{
pub fn records(&self)->&[Decision]{&self.log}
pub fn infer(&mut self,s:&[Cell])->Option<Decision>{if s.is_empty()||self.log.len()>=LIMIT{return None}let c=class(s);let mut order=vec![Policy::Fixed,Policy::Quotient,Policy::Runs];if let Some(p)=self.memory[c]{order.retain(|x|*x!=p);order.insert(0,p);}let mut best=None;for p in order{let b=encode(s,p)?;if decode(&b,s.len(),p).as_deref()!=Some(s){continue}let rank=(b.len(),p as u8);if best.as_ref().map_or(true,|(r,_)|rank<*r){best=Some((rank,p));}}let((bits,_),policy)=best?;self.memory[c]=Some(policy);let d=Decision{task:Task::Compress,class:c,policy,bits,trials:3};self.log.push(d.clone());Some(d)}
}
pub fn index(s:&[Cell])->Option<Vec<(Cell,Vec<usize>)>>{if s.len()>65536||s.iter().any(|&(i,j)|i>=48||j>=36){return None}let mut m=std::collections::BTreeMap::new();for(i,&p)in s.iter().enumerate(){m.entry(p).or_insert_with(Vec::new).push(i)}Some(m.into_iter().collect())}
pub fn diagnose(s:&[Cell],p:Policy)->Option<(usize,bool)>{let b=encode(s,p)?;Some((b.len(),p!=Policy::Erase&&decode(&b,s.len(),p).as_deref()==Some(s)))}
