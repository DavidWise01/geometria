//! GA108: frozen candidate evaluation on a separate synthetic population.
use crate::{anton::Cell,soa_selection::{evolve,score}};
use sha2::{Digest,Sha256};
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Evaluation{pub parent:u8,pub candidate:u8,pub train:[usize;2],pub holdout:[usize;2],pub admitted:bool,pub training_hash:[u8;32],pub evaluation_hash:[u8;32]}
fn hash(s:&[Cell])->[u8;32]{let mut h=Sha256::new();h.update(b"SOA108X");h.update((s.len() as u64).to_be_bytes());for &(i,j)in s{h.update((i as u64).to_be_bytes());h.update((j as u64).to_be_bytes());}h.finalize().into()}
pub fn qualify(training:&[Cell],evaluation:&[Cell],parent:u8)->Option<Evaluation>{let t=hash(training);let e=hash(evaluation);if t==e{return None}let candidate=evolve(training,parent)?.last()?.winner;let train=[score(training,parent)?,score(training,candidate)?];let holdout=[score(evaluation,parent)?,score(evaluation,candidate)?];Some(Evaluation{parent,candidate,train,holdout,admitted:train[1]<train[0]&&holdout[1]<holdout[0],training_hash:t,evaluation_hash:e})}
