type Cell=(usize,usize);
fn push(out:&mut Vec<u8>,x:usize,n:usize){for j in (0..n).rev(){out.push(((x>>j)&1)as u8);}}
fn encode(cells:&[Cell])->Option<Vec<u8>>{let mut out=Vec::new();for &(i,j)in cells{if i>=48||j>=36{return None;}let a=i.min(48-i);let b=j.min(36-j);push(&mut out,19*a+b,9);if a>0&&a<24{push(&mut out,usize::from(i>24),1);}if b>0&&b<18{push(&mut out,usize::from(j>18),1);}}Some(out)}
fn take(bits:&[u8],pos:&mut usize,n:usize)->Option<usize>{let mut x=0;for _ in 0..n{let b=*bits.get(*pos)?;if b>1{return None;}x=x*2+b as usize;*pos+=1;}Some(x)}
fn decode(bits:&[u8],count:usize)->Option<Vec<Cell>>{if count>bits.len()/9{return None;}let mut pos=0;let mut out=Vec::new();for _ in 0..count{let r=take(bits,&mut pos,9)?;if r>=475{return None;}let(mut a,mut b)=(r/19,r%19);if a>0&&a<24&&take(bits,&mut pos,1)?==1{a=48-a;}if b>0&&b<18&&take(bits,&mut pos,1)?==1{b=36-b;}out.push((a,b));}if pos==bits.len(){Some(out)}else{None}}

use sha2::{Digest,Sha256};
const HEAD:usize=12;
fn frame(cells:&[Cell])->Option<Vec<u8>>{if cells.len()>65536{return None;}let bits=encode(cells)?;let mut out=b"GA88".to_vec();out.extend((cells.len()as u32).to_be_bytes());out.extend((bits.len()as u32).to_be_bytes());for chunk in bits.chunks(8){let mut x=0;for(i,&b)in chunk.iter().enumerate(){x|=b<<(7-i);}out.push(x);}let digest=Sha256::digest(&out);out.extend(digest);Some(out)}
fn verify(b:&[u8])->Option<Vec<Cell>>{if b.len()<HEAD+32||&b[..4]!=b"GA88"{return None;}let count=u32::from_be_bytes(b[4..8].try_into().ok()?)as usize;let len=u32::from_be_bytes(b[8..12].try_into().ok()?)as usize;if count>65536||len<count*9||len>count*11{return None;}let end=HEAD+(len+7)/8;if b.len()!=end+32||Sha256::digest(&b[..end])[..]!=b[end..]{return None;}if len%8!=0&&b[end-1]&((1u8<<(8-len%8))-1)!=0{return None;}let bits:Vec<_>=(0..len).map(|i|(b[HEAD+i/8]>>(7-i%8))&1).collect();decode(&bits,count)}
#[test]fn full_lattice(){let p:Vec<_>=(0..48).flat_map(|i|(0..36).map(move|j|(i,j))).collect();let b=frame(&p).unwrap();assert_eq!(b.len(),2399);assert_eq!(verify(&b),Some(p));}
#[test]fn single_cells(){for i in 0..48{for j in 0..36{let p=[(i,j)];assert_eq!(verify(&frame(&p).unwrap()),Some(p.to_vec()));}}}
#[test]fn all_single_bit_mutations(){let p:Vec<_>=(0..48).flat_map(|i|(0..36).map(move|j|(i,j))).collect();let b=frame(&p).unwrap();for i in 0..b.len()*8{let mut c=b.clone();c[i/8]^=1<<(i%8);assert_eq!(verify(&c),None);}}
#[test]fn padding_with_rehashed_digest(){let mut b=frame(&[(0,0)]).unwrap();b[13]|=1;let end=b.len()-32;let d=Sha256::digest(&b[..end]);b[end..].copy_from_slice(&d);assert_eq!(verify(&b),None);}
#[test]fn malformed_frames(){let b=frame(&[(41,24),(0,0)]).unwrap();for n in 0..b.len(){assert_eq!(verify(&b[..n]),None);}let mut c=b.clone();c.push(0);assert_eq!(verify(&c),None);assert_eq!(verify(&frame(&[]).unwrap()),Some(vec![]));}
#[test]fn replacement_is_not_authentication(){let a=frame(&[(0,0)]).unwrap();let b=frame(&[(1,1)]).unwrap();assert_ne!(a,b);assert!(verify(&a).is_some()&&verify(&b).is_some());}
