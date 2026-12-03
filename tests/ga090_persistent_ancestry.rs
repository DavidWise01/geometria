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
#[test]fn reload_exact(){let r=sample(36);let b=snapshot(&r).unwrap();assert_eq!(restore(&b,Some((36,r[35].digest))),Some(r.clone()));assert_eq!(snapshot(&restore(&b,None).unwrap()),Some(b));}
#[test]fn interrupted_snapshot(){let r=sample(9);let b=snapshot(&r).unwrap();for n in 0..b.len(){assert!(restore(&b[..n],None).is_none());}let mut c=b.clone();c.push(0);assert!(restore(&c,None).is_none());}
#[test]fn retained_checkpoint(){let r=sample(36);let p=Some((36,r[35].digest));for n in 0..36{let b=snapshot(&r[..n]).unwrap();assert!(restore(&b,p).is_none());assert!(restore(&b,None).is_some());}let mut r2=r.clone();assert!(append(&mut r2,37,frame(&[(0,0)]).unwrap()));assert_eq!(restore(&snapshot(&r2).unwrap(),p),Some(r2));}
#[test]fn capacity_reload(){let r=sample(LIMIT);let mut s=restore(&snapshot(&r).unwrap(),None).unwrap();assert_eq!(s,r);assert!(!append(&mut s,1025,frame(&[(0,0)]).unwrap()));assert_eq!(s,r);}
#[test]fn malformed_snapshot(){let b=snapshot(&sample(1)).unwrap();for i in [0,4,8,12,44,48,b.len()-1]{let mut c=b.clone();c[i]^=128;assert!(restore(&c,None).is_none());}assert!(restore(&snapshot(&[]).unwrap(),None).unwrap().is_empty());}
