type Cell=(usize,usize);
fn push(out:&mut Vec<u8>,x:usize,n:usize){for j in (0..n).rev(){out.push(((x>>j)&1)as u8);}}
fn encode(cells:&[Cell])->Option<Vec<u8>>{let mut out=Vec::new();for &(i,j)in cells{if i>=48||j>=36{return None;}let a=i.min(48-i);let b=j.min(36-j);push(&mut out,19*a+b,9);if a>0&&a<24{push(&mut out,usize::from(i>24),1);}if b>0&&b<18{push(&mut out,usize::from(j>18),1);}}Some(out)}
fn take(bits:&[u8],pos:&mut usize,n:usize)->Option<usize>{let mut x=0;for _ in 0..n{let b=*bits.get(*pos)?;if b>1{return None;}x=x*2+b as usize;*pos+=1;}Some(x)}
fn decode(bits:&[u8],count:usize)->Option<Vec<Cell>>{if count>bits.len()/9{return None;}let mut pos=0;let mut out=Vec::new();for _ in 0..count{let r=take(bits,&mut pos,9)?;if r>=475{return None;}let(mut a,mut b)=(r/19,r%19);if a>0&&a<24&&take(bits,&mut pos,1)?==1{a=48-a;}if b>0&&b<18&&take(bits,&mut pos,1)?==1{b=36-b;}out.push((a,b));}if pos==bits.len(){Some(out)}else{None}}

use sha2::{Digest,Sha256};
const HEAD:usize=12;
fn frame(cells:&[Cell])->Option<Vec<u8>>{if cells.len()>65536{return None;}let bits=encode(cells)?;let mut out=b"GA88".to_vec();out.extend((cells.len()as u32).to_be_bytes());out.extend((bits.len()as u32).to_be_bytes());for chunk in bits.chunks(8){let mut x=0;for(i,&b)in chunk.iter().enumerate(){x|=b<<(7-i);}out.push(x);}let digest=Sha256::digest(&out);out.extend(digest);Some(out)}
fn verify(b:&[u8])->Option<Vec<Cell>>{if b.len()<HEAD+32||&b[..4]!=b"GA88"{return None;}let count=u32::from_be_bytes(b[4..8].try_into().ok()?)as usize;let len=u32::from_be_bytes(b[8..12].try_into().ok()?)as usize;if count>65536||len<count*9||len>count*11{return None;}let end=HEAD+(len+7)/8;if b.len()!=end+32||Sha256::digest(&b[..end])[..]!=b[end..]{return None;}if len%8!=0&&b[end-1]&((1u8<<(8-len%8))-1)!=0{return None;}let bits:Vec<_>=(0..len).map(|i|(b[HEAD+i/8]>>(7-i%8))&1).collect();decode(&bits,count)}

type Hash=[u8;32];
#[derive(Clone,Debug,PartialEq,Eq)]struct Receipt{tick:u32,prev:Hash,body:Vec<u8>,digest:Hash}
fn commit(tick:u32,prev:Hash,body:&[u8])->Hash{let mut h=Sha256::new();h.update(b"GA89");h.update(tick.to_be_bytes());h.update(prev);h.update((body.len()as u32).to_be_bytes());h.update(body);h.finalize().into()}
const LIMIT:usize=1024;
fn audit(r:&[Receipt],checkpoint:Option<(usize,Hash)>)->bool{if r.len()>LIMIT{return false;}let mut prev=[0;32];for(i,x)in r.iter().enumerate(){if x.tick!=i as u32+1||x.prev!=prev||verify(&x.body).is_none()||commit(x.tick,prev,&x.body)!=x.digest{return false;}prev=x.digest;}if let Some((n,h))=checkpoint{if n==0{return h==[0;32];}if r.get(n-1).map(|x|x.digest)!=Some(h){return false;}}true}
fn append(r:&mut Vec<Receipt>,tick:u32,body:Vec<u8>)->bool{if r.len()>=LIMIT||tick!=r.len()as u32+1||!audit(r,None)||verify(&body).is_none(){return false;}let prev=r.last().map_or([0;32],|x|x.digest);let digest=commit(tick,prev,&body);r.push(Receipt{tick,prev,body,digest});true}
fn sample(n:usize)->Vec<Receipt>{let mut r=Vec::new();for i in 0..n{assert!(append(&mut r,i as u32+1,frame(&[(i%48,i%36)]).unwrap()));}r}

fn snapshot(r:&[Receipt])->Option<Vec<u8>>{if !audit(r,None){return None;}let mut b=b"GA90".to_vec();b.extend((r.len()as u32).to_be_bytes());for x in r{b.extend(x.tick.to_be_bytes());b.extend(x.prev);b.extend((x.body.len()as u32).to_be_bytes());b.extend(&x.body);b.extend(x.digest);}Some(b)}
fn read<'a>(b:&'a[u8],p:&mut usize,n:usize)->Option<&'a[u8]>{let end=p.checked_add(n)?;let s=b.get(*p..end)?;*p=end;Some(s)}
fn restore(b:&[u8],checkpoint:Option<(usize,Hash)>)->Option<Vec<Receipt>>{let mut p=0;if read(b,&mut p,4)?!=b"GA90"{return None;}let n=u32::from_be_bytes(read(b,&mut p,4)?.try_into().ok()?)as usize;if n>LIMIT{return None;}let mut r=Vec::new();for _ in 0..n{let tick=u32::from_be_bytes(read(b,&mut p,4)?.try_into().ok()?);let prev=read(b,&mut p,32)?.try_into().ok()?;let len=u32::from_be_bytes(read(b,&mut p,4)?.try_into().ok()?)as usize;if len>90156{return None;}let body=read(b,&mut p,len)?.to_vec();let digest=read(b,&mut p,32)?.try_into().ok()?;r.push(Receipt{tick,prev,body,digest});}if p!=b.len()||!audit(&r,checkpoint){return None;}Some(r)}

use std::sync::Mutex;
struct Store(Mutex<Vec<u8>>);
impl Store{fn compare(&self,expected:&[u8],candidate:Vec<u8>,abort:bool)->bool{let mut s=self.0.lock().unwrap();if *s!=expected||abort{return false;}let Some(old)=restore(&s,None)else{return false;};let Some(new)=restore(&candidate,None)else{return false;};if new.len()!=old.len()+1||!new.starts_with(&old){return false;}*s=candidate;true}}
fn successor(b:&[u8],p:Cell)->Vec<u8>{let mut r=restore(b,None).unwrap();let t=r.len()as u32+1;assert!(append(&mut r,t,frame(&[p]).unwrap()));snapshot(&r).unwrap()}

#[derive(Clone,Debug,PartialEq,Eq)]struct Witness{id:[u8;16],prev:Hash,next:Hash,digest:Hash}
fn witness(id:[u8;16],prev:Hash,next:Hash)->Witness{let mut h=Sha256::new();h.update(b"GA92");h.update(prev);h.update(next);h.update(id);Witness{id,prev,next,digest:h.finalize().into()}}
#[derive(Default)]struct Registry{r:Vec<Receipt>,w:Vec<Witness>}
impl Registry{fn apply(&mut self,id:[u8;16],expected:Hash,body:Vec<u8>)->Option<Witness>{if self.w.iter().any(|w|w.id==id){return None;}let prev=self.r.last().map_or([0;32],|r|r.digest);if prev!=expected{return None;}let tick=self.r.len()as u32+1;if !append(&mut self.r,tick,body){return None;}let w=witness(id,prev,self.r.last()?.digest);self.w.push(w.clone());Some(w)}
fn reconcile(&self,w:&Witness)->bool{if !audit(&self.r,None)||self.w.len()!=self.r.len(){return false;}let mut ids=std::collections::BTreeSet::new();for (r,x) in self.r.iter().zip(&self.w){if !ids.insert(x.id)||*x!=witness(x.id,r.prev,r.digest){return false;}}self.w.iter().any(|x|x==w)}}
#[test]fn lost_acknowledgment(){for i in 0..36{let mut s=Registry::default();let mut id=[0;16];id[0]=i;let b=frame(&[(i as usize,0)]).unwrap();let w=s.apply(id,[0;32],b.clone()).unwrap();assert!(s.reconcile(&w));assert!(s.apply(id,[0;32],b).is_none());assert_eq!(s.r.len(),1);}}
#[test]fn stale_and_duplicate(){let mut s=Registry::default();let b=frame(&[(0,0)]).unwrap();let w=s.apply([1;16],[0;32],b.clone()).unwrap();assert!(s.apply([2;16],[0;32],b.clone()).is_none());assert!(s.apply([1;16],w.next,b.clone()).is_none());let x=s.apply([2;16],w.next,b).unwrap();assert!(s.reconcile(&w)&&s.reconcile(&x));}
#[test]fn witness_mutation(){let mut s=Registry::default();let w=s.apply([1;16],[0;32],frame(&[(0,0)]).unwrap()).unwrap();for i in 0..32{let mut x=w.clone();x.digest[i]^=1;assert!(!s.reconcile(&x));let mut x=w.clone();x.prev[i]^=1;assert!(!s.reconcile(&x));let mut x=w.clone();x.next[i]^=1;assert!(!s.reconcile(&x));}for i in 0..16{let mut x=w.clone();x.id[i]^=1;assert!(!s.reconcile(&x));}}
#[test]fn rewritten_registry(){let mut a=Registry::default();let mut b=Registry::default();let w=a.apply([1;16],[0;32],frame(&[(0,0)]).unwrap()).unwrap();let x=b.apply([1;16],[0;32],frame(&[(1,0)]).unwrap()).unwrap();assert!(!b.reconcile(&w));assert!(b.reconcile(&x));}
