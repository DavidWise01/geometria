//! GA110: bounded scoped-thread specialists and deterministic reconciliation.
use crate::{anton::Cell,soa_swarm::{self,Strategy}};
use std::sync::mpsc;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct Claim{pub worker:u8,pub strategy:Strategy,pub bits:usize}
fn strategies(w:u8)->Option<Vec<Strategy>>{match w{0=>Some(vec![Strategy::Fixed]),1=>Some(vec![Strategy::Quotient]),2..=8=>Some((1..=12).filter(|n|(n-1)%7==w-2).map(Strategy::Run).collect()),_=>None}}
fn rank(p:Strategy)->u8{match p{Strategy::Fixed=>0,Strategy::Quotient=>1,Strategy::Run(w)=>w+1}}
pub fn reconcile(s:&[Cell],claims:&[Claim])->Option<(Strategy,usize)>{if s.is_empty()||s.len()>65536||claims.len()!=14{return None}let mut seen=[false;14];let mut best=None;for c in claims{if !strategies(c.worker)?.contains(&c.strategy){return None}let k=rank(c.strategy)as usize;if seen[k]||soa_swarm::score(s,c.strategy)?!=c.bits{return None}seen[k]=true;let r=(c.bits,rank(c.strategy));if best.as_ref().map_or(true,|(b,_)|r<*b){best=Some((r,c.strategy));}}if !seen.iter().all(|x|*x){return None}best.map(|(r,p)|(p,r.0))}
pub fn collect(s:&[Cell])->Option<Vec<Claim>>{if s.is_empty()||s.len()>65536||s.iter().any(|&(i,j)|i>=48||j>=36){return None}std::thread::scope(|scope|{let(tx,rx)=mpsc::sync_channel(14);let mut handles=vec![];for worker in 0..9{let tx=tx.clone();handles.push(std::thread::Builder::new().spawn_scoped(scope,move||->Option<()>{for strategy in strategies(worker)?{let bits=soa_swarm::score(s,strategy)?;tx.send(Claim{worker,strategy,bits}).ok()?;}Some(())}).ok()?);}drop(tx);let claims:Vec<_>=rx.into_iter().collect();for h in handles{h.join().ok()??;}if claims.len()==14{Some(claims)}else{None}})}
pub fn route(s:&[Cell])->Option<(Strategy,usize)>{reconcile(s,&collect(s)?)}
