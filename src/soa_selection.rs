//! GA107: bounded inherited mutation and conservative selection.
use crate::{anton::Cell,soa_lab::{encode,decode}};
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Selection{pub parent:u8,pub winner:u8,pub parent_bits:usize,pub winner_bits:usize,pub trials:usize}
pub fn score(s:&[Cell],w:u8)->Option<usize>{if s.is_empty(){return None}let b=encode(s,w)?;if decode(&b,s.len(),w).as_deref()!=Some(s){return None}Some(b.len())}
pub fn select(s:&[Cell],parent:u8)->Option<Selection>{let p=score(s,parent)?;let mut best=(p,parent);let mut trials=0;for w in parent.saturating_sub(1).max(1)..=(parent+1).min(12){let n=score(s,w)?;trials+=1;if n<best.0{best=(n,w)}}Some(Selection{parent,winner:best.1,parent_bits:p,winner_bits:best.0,trials})}
pub fn evolve(s:&[Cell],initial:u8)->Option<Vec<Selection>>{let mut v=vec![];let mut w=initial;for _ in 0..12{let r=select(s,w)?;let done=r.winner==w;w=r.winner;v.push(r);if done{return Some(v)}}None}
