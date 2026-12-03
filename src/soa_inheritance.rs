//! GA106: parent-linked read-only archive reconciliation.
use sha2::{Digest,Sha256};
use std::{fs,path::Path};
use crate::{soa_genome,soa_evolution::Hash};
pub const LIMIT:usize=85;
pub fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
pub fn hex(h:Hash)->String{h.iter().map(|x|format!("{x:02x}")).collect()}
pub fn parse(s:&str)->Option<Hash>{if s.len()!=64||!s.is_ascii(){return None}let mut h=[0;32];for i in 0..32{h[i]=u8::from_str_radix(&s[i*2..i*2+2],16).ok()?;}Some(h)}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Generation{pub number:u32,pub parent:Hash,pub archive:Hash,pub digest:Hash}
pub fn digest(r:&Generation)->Hash{let mut h=Sha256::new();h.update(b"SOA106");h.update(r.number.to_be_bytes());h.update(r.parent);h.update(r.archive);h.finalize().into()}
pub fn audit(v:&[Generation],anchor:(usize,Hash))->bool{if v.len()>LIMIT||anchor.0>v.len()||(anchor.0==0&&anchor.1!=[0;32]){return false}let mut prev=[0;32];for(i,r)in v.iter().enumerate(){if r.number!=i as u32+1||r.parent!=prev||r.digest!=digest(r){return false}prev=r.digest;if i+1==anchor.0&&prev!=anchor.1{return false}}true}
pub fn append(v:&mut Vec<Generation>,dir:&Path,archive:Hash,anchor:(usize,Hash))->bool{if v.len()>=LIMIT||!audit(v,anchor)||!soa_genome::verify(dir,archive){return false}let mut r=Generation{number:v.len()as u32+1,parent:v.last().map_or([0;32],|r|r.digest),archive,digest:[0;32]};r.digest=digest(&r);v.push(r);true}
pub fn reconcile(v:&[Generation],dirs:&[&Path],anchor:(usize,Hash))->bool{audit(v,anchor)&&v.len()==dirs.len()&&v.iter().zip(dirs).all(|(r,p)|soa_genome::verify(p,r.archive))}
pub fn read_checkpoint(p:&Path)->Option<Hash>{let s=fs::read_to_string(p).ok()?;parse(s.trim())}
pub fn manifest(v:&[Generation])->String{let mut s=String::from("SOA106\n");for r in v{s.push_str(&format!("{} {} {} {}\n",r.number,hex(r.parent),hex(r.archive),hex(r.digest)));}s}
pub fn restore(s:&str,anchor:(usize,Hash))->Option<Vec<Generation>>{let mut l=s.lines();if l.next()? !="SOA106"{return None}let mut v=vec![];for line in l{if v.len()>=LIMIT{return None}let x:Vec<_>=line.split(' ').collect();if x.len()!=4{return None}v.push(Generation{number:x[0].parse().ok()?,parent:parse(x[1])?,archive:parse(x[2])?,digest:parse(x[3])?});}if audit(&v,anchor)&&manifest(&v)==s{Some(v)}else{None}}
