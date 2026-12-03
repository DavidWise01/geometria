//! GA102: reproducible proposals and bounded, verifiable strategy snapshots.
use sha2::{Digest,Sha256};
use crate::{anton::Cell,soa_lab::search};
pub const LIMIT:usize=1024;
#[derive(Clone,Debug,PartialEq,Eq)]pub struct Proposal{pub workload:u8,pub width:u8,pub bits:u32,pub baseline:u32}
pub fn population(k:u8)->Option<Vec<Cell>>{let ids:Vec<usize>=match k{0=>vec![1500;600],1=>(0..1728).collect(),2=>(0..900).map(|i|i/30).collect(),_=>return None};Some(ids.into_iter().map(|i|(i/36,i%36)).collect())}
pub fn propose(k:u8)->Option<Proposal>{let r=search(&population(k)?)?;Some(Proposal{workload:k,width:r.width,bits:r.bits.try_into().ok()?,baseline:r.baseline.try_into().ok()?})}
pub fn source(p:&Proposal)->Option<String>{if propose(p.workload).as_ref()!=Some(p){return None}Some(format!("pub const RUN_WIDTH: u8 = {};\n",p.width))}
#[derive(Default)]pub struct Memory{records:Vec<Proposal>}
impl Memory{pub fn records(&self)->&[Proposal]{&self.records}pub fn step(&mut self)->Option<&Proposal>{if self.records.len()>=LIMIT{return None}self.records.push(propose((self.records.len()%3)as u8)?);self.records.last()}
pub fn snapshot(&self)->Vec<u8>{let mut b=b"SOA2".to_vec();b.extend((self.records.len()as u32).to_be_bytes());for p in &self.records{b.extend([p.workload,p.width]);b.extend(p.bits.to_be_bytes());b.extend(p.baseline.to_be_bytes());}let h=Sha256::digest(&b);b.extend(h);b}
pub fn restore(b:&[u8])->Option<Self>{if b.len()<40||&b[..4]!=b"SOA2"{return None}let n=u32::from_be_bytes(b[4..8].try_into().ok()?)as usize;if n>LIMIT||b.len()!=40+10*n||Sha256::digest(&b[..b.len()-32])[..]!=b[b.len()-32..]{return None}let mut records=vec![];let cache=[propose(0)?,propose(1)?,propose(2)?];for(i,x)in b[8..b.len()-32].chunks_exact(10).enumerate(){let p=Proposal{workload:x[0],width:x[1],bits:u32::from_be_bytes(x[2..6].try_into().ok()?),baseline:u32::from_be_bytes(x[6..10].try_into().ok()?)};if p!=cache[i%3]{return None}records.push(p)}Some(Self{records})}}
