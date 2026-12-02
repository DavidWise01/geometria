use std::collections::{BTreeMap,BTreeSet};
type Cell=(i32,i32);
fn canon((i,j):Cell)->Cell{(i.min(48-i),j.min(36-j))}
fn act((i,j):Cell,e:i32,f:i32)->Cell{((e*i).rem_euclid(48),(f*j).rem_euclid(36))}
fn encode(p:Cell)->(Cell,bool,bool){(canon(p),p.0>24,p.1>18)}
fn decode((p,e,f):(Cell,bool,bool))->Cell{act(p,if e{-1}else{1},if f{-1}else{1})}
#[test]fn complete_partition(){let mut c=BTreeMap::new();for i in 0..48{for j in 0..36{*c.entry(canon((i,j))).or_insert(0usize)+=1;}}assert_eq!(c.len(),475);let mut h=BTreeMap::new();for n in c.values(){*h.entry(*n).or_insert(0usize)+=1;}assert_eq!(h,BTreeMap::from([(1,4),(2,80),(4,391)]));assert_eq!(c.values().sum::<usize>(),1728);}
#[test]fn orbit_equivalence(){for i in 0..48{for j in 0..36{let p=(i,j);let mut o=BTreeSet::new();for e in [-1,1]{for f in [-1,1]{let q=act(p,e,f);assert_eq!(canon(q),canon(p));o.insert(q);}}let r=canon(p);let n=(if r.0==0||r.0==24{1}else{2})*(if r.1==0||r.1==18{1}else{2});assert_eq!(o.len(),n);}}}
#[test]fn exact_reconstruction(){for i in 0..48{for j in 0..36{let p=(i,j);assert_eq!(decode(encode(p)),p);}}}
#[test]fn burnside(){let mut fixed=Vec::new();for e in [1,-1]{for f in [1,-1]{let mut n=0;for i in 0..48{for j in 0..36{if act((i,j),e,f)==(i,j){n+=1;}}}fixed.push(n);}}assert_eq!(fixed,vec![1728,96,72,4]);assert_eq!(fixed.iter().sum::<i32>()/4,475);}
