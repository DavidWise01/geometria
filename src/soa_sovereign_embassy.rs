//! GA120: role-specific Ed25519 acknowledgment of acquisition evidence.
use crate::{soa_lock_owner as o,soa_embassy as e,soa_external_owner as x,soa_witnesses::Hash};
use std::{fs,io::Write,path::Path,process::Command,sync::atomic::{AtomicU64,Ordering}};
static NEXT:AtomicU64=AtomicU64::new(0);
pub fn message(enrollment:Hash,owner:Hash,role:u8)->Vec<u8>{[b"SOA120".as_slice(),&enrollment,&owner,&[role]].concat()}
pub fn verify(keys:&[Vec<u8>],sigs:&[Vec<u8>],enrollment:Hash,owner:Hash)->bool{
if e::enroll(keys)!=Some(enrollment)||sigs.len()!=3||sigs.iter().any(|s|s.len()!=64){return false}
let dir=std::env::temp_dir().join(format!("soa120-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));if fs::create_dir(&dir).is_err(){return false}
let ok=(||->Option<()>{for i in 0..3{let p=dir.join("pub");let s=dir.join("sig");let m=dir.join("msg");fs::write(&p,&keys[i]).ok()?;fs::write(&s,&sigs[i]).ok()?;fs::write(&m,message(enrollment,owner,i as u8)).ok()?;if !Command::new("openssl").args(["pkeyutl","-verify","-pubin","-keyform","DER","-inkey"]).arg(p).args(["-rawin","-in"]).arg(m).arg("-sigfile").arg(s).output().ok()?.status.success(){return None}}Some(())})();let _=fs::remove_dir_all(dir);ok.is_some()}
pub fn retain(lock:&Path,external:&Path,owner:Hash,enrollment:Hash,keys:&[Vec<u8>],sigs:&[Vec<u8>])->Option<Hash>{
let bytes=fs::read(lock.join("owner")).ok()?;let observed=o::decode(&bytes)?;if observed.enrollment!=enrollment||o::hash(&bytes)!=owner||!verify(keys,sigs,enrollment,owner){return None}
x::retain(lock,external,owner)?;let mut b=b"SOA120".to_vec();b.extend(enrollment);b.extend(owner);for k in keys{b.extend(k)}for s in sigs{b.extend(s)}let p=external.join("signed-owner");let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&p).ok()?;f.write_all(&b).ok()?;f.sync_all().ok()?;fs::File::open(external).ok()?.sync_all().ok()?;if fs::read(p).ok()?!=b{return None}Some(o::hash(&b))}
pub fn inspect(external:&Path,expected:Hash,enrollment:Hash,owner:Hash)->bool{
let Ok(b)=fs::read(external.join("signed-owner"))else{return false};let Ok(raw)=fs::read(external.join("owner-receipt"))else{return false};if b.len()!=394||&b[..6]!=b"SOA120"||b[6..38]!=enrollment||b[38..70]!=owner||o::hash(&b)!=expected||o::hash(&raw)!=owner||o::decode(&raw).map(|x|x.enrollment)!=Some(enrollment){return false}let keys:Vec<_>=b[70..202].chunks_exact(44).map(|x|x.to_vec()).collect();let sigs:Vec<_>=b[202..].chunks_exact(64).map(|x|x.to_vec()).collect();verify(&keys,&sigs,enrollment,owner)}
