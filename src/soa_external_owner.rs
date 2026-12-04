//! GA119: externally located acquisition evidence, fail-closed opt-in path.
use crate::{soa_lock_owner as o,soa_witnesses::Hash,soa_recovery::Liveness};
use std::{fs,io::Write,path::Path};
pub fn retain(lock:&Path,external:&Path,expected:Hash)->Option<()>{
let l=fs::canonicalize(lock).ok()?;let x=fs::canonicalize(external).ok()?;if x.starts_with(l.parent()?)||l.starts_with(&x){return None}
let b=fs::read(l.join("owner")).ok()?;o::decode(&b)?;if o::hash(&b)!=expected{return None}
let mut f=fs::OpenOptions::new().write(true).create_new(true).open(x.join("owner-receipt")).ok()?;f.write_all(&b).ok()?;f.sync_all().ok()?;fs::File::open(&x).ok()?.sync_all().ok()?;if fs::read(x.join("owner-receipt")).ok()?!=b{return None}Some(())}
pub fn inspect(lock:&Path,external:&Path,expected:Hash,e:Hash,p:Hash,c:Hash)->Option<Liveness>{let b=fs::read(external.join("owner-receipt")).ok()?;if o::hash(&b)!=expected||fs::read(lock.join("owner")).ok()?!=b{return None}o::inspect(lock,expected,e,p,c)}
