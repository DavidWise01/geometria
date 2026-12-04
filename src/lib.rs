//! GA-001 / GA-002: deterministic integer geometry and temporal commitments.
use sha2::{Digest,Sha256};
pub const MAX_INDEX: usize = 93;
pub const CAPACITY: usize = 1024;
pub fn fibonacci(n: usize)->Option<Vec<u64>> {
    if n>MAX_INDEX {return None}
    let mut v:Vec<u64>=vec![0];
    if n>=1 {v.push(1);}
    for i in 2..=n {v.push(v[i-2].checked_add(v[i-1])?);}
    Some(v)
}
pub fn fulcrum(a:i64)->(i128,u128) {
    let a=i128::from(a);(-a+a,2*a.unsigned_abs())
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Receipt { pub index:u64,pub n:u64,pub value:u64,pub previous:[u8;32],pub digest:[u8;32] }
fn hash(index:u64,n:u64,value:u64,previous:[u8;32])->[u8;32] {
    let mut h=Sha256::new(); h.update(b"GA002\\0");h.update(index.to_be_bytes());h.update(n.to_be_bytes());h.update(value.to_be_bytes());h.update(previous);h.finalize().into()
}
#[derive(Default)]
pub struct Ledger {records:Vec<Receipt>}
impl Ledger {
    pub fn records(&self)->&[Receipt]{&self.records}
    pub fn append(&mut self,n:usize)->Option<&Receipt>{
        if self.records.len()>=CAPACITY{return None}
        let value=*fibonacci(n)?.last()?;
        let index=self.records.len() as u64;
        let previous=self.records.last().map_or([0;32],|r|r.digest);
        let n=n as u64;
        self.records.push(Receipt{index,n,value,previous,digest:hash(index,n,value,previous)});
        self.records.last()
    }
    pub fn verify(records:&[Receipt])->bool {
        if records.len()>CAPACITY{return false}
        let mut prev=[0;32];
        for (i,r) in records.iter().enumerate(){
            if r.index!=i as u64 || r.previous!=prev || r.n>MAX_INDEX as u64 ||
            fibonacci(r.n as usize).and_then(|v|v.last().copied())!=Some(r.value) ||
            r.digest!=hash(r.index,r.n,r.value,r.previous){return false}
            prev=r.digest;
        } true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn seeds(){assert_eq!(fibonacci(2),Some(vec![0,1,1]));}
    #[test] fn limit(){assert_eq!(fibonacci(93).unwrap()[93],12200160415121876738);assert!(fibonacci(94).is_none());}
    #[test] fn independent_recurrence(){let v=fibonacci(93).unwrap();for i in 2..=93{assert_eq!(u128::from(v[i]),u128::from(v[i-1])+u128::from(v[i-2]));}}
    #[test] fn opposite_values(){for a in [i64::MIN,-1,0,1,i64::MAX]{assert_eq!(fulcrum(a),(0,2*i128::from(a).unsigned_abs()));}}
    #[test] fn distinct_ones(){let mut l=Ledger::default();l.append(1);l.append(2);assert_eq!(l.records()[0].value,l.records()[1].value);assert_ne!(l.records()[0].digest,l.records()[1].digest);assert!(Ledger::verify(l.records()));}
    #[test] fn tamper(){let mut l=Ledger::default();l.append(1);l.append(2);let mut a=l.records().to_vec();a[0].value=2;assert!(!Ledger::verify(&a));}
    #[test] fn reorder(){let mut l=Ledger::default();l.append(1);l.append(2);let mut a=l.records().to_vec();a.swap(0,1);assert!(!Ledger::verify(&a));}
    #[test] fn capacity(){let mut l=Ledger::default();for _ in 0..CAPACITY{assert!(l.append(1).is_some());}assert!(l.append(1).is_none());assert!(Ledger::verify(l.records()));}
}

// GA-003: checked forward / inverse recurrence and Cassini witness.
pub fn forward(a:u64,b:u64)->Option<(u64,u64)>{Some((b,a.checked_add(b)?))}
pub fn inverse(c:u64,d:u64)->Option<(u64,u64)>{Some((d.checked_sub(c)?,c))}
pub fn cassini(n:usize)->Option<i8>{
    if !(1..MAX_INDEX).contains(&n){return None}
    let f=fibonacci(n+1)?;
    let p=u128::from(f[n+1])*u128::from(f[n-1]);
    let q=u128::from(f[n])*u128::from(f[n]);
    if p.checked_sub(q)==Some(1){Some(1)}
    else if q.checked_sub(p)==Some(1){Some(-1)}
    else{None}
}
// GA-004: exact oriented area, with checked subtraction at the signed boundary.
pub fn oriented_area(a:i64,b:i64,c:i64,d:i64)->Option<i128>{
    (i128::from(a)*i128::from(d)).checked_sub(i128::from(b)*i128::from(c))
}
#[cfg(test)]
mod geometry_tests{
    use super::*;
    #[test] fn cassini_all(){for n in 1..93{assert_eq!(cassini(n),Some(if n%2==0{1}else{-1}));}assert_eq!(cassini(0),None);assert_eq!(cassini(93),None);}
    #[test] fn reversible(){let f=fibonacci(93).unwrap();for n in 0..92{let p=(f[n],f[n+1]);let q=forward(p.0,p.1).unwrap();assert_eq!(inverse(q.0,q.1),Some(p));}assert_eq!(forward(u64::MAX,1),None);assert_eq!(inverse(2,1),None);}
    #[test] fn area_grid(){for a in -4..=4{for b in -4..=4{for c in -4..=4{for d in -4..=4{
        let z=oriented_area(a,b,c,d).unwrap();
        let points=[(0i128,0i128),(a as i128,b as i128),((a+c) as i128,(b+d) as i128),(c as i128,d as i128)];
        let twice:i128=(0..4).map(|i|{let (x,y)=points[i];let (u,v)=points[(i+1)%4];x*v-y*u}).sum();
        assert_eq!(twice,2*z);assert_eq!(oriented_area(c,d,a,b),Some(-z));assert_eq!(oriented_area(a,b,a,b),Some(0));
    }}}}}
    #[test] fn unit_basis(){assert_eq!(oriented_area(1,0,0,1),Some(1));assert_eq!(oriented_area(0,1,1,0),Some(-1));}
    #[test] fn large_inputs(){let m=i64::MIN;let x=i64::MAX;assert_eq!(oriented_area(m,m,x,m),Some((m as i128)*(m as i128)-(m as i128)*(x as i128)));}
}

pub type Vector3=[i32;3];
pub fn volume(u:Vector3,v:Vector3,w:Vector3)->i128 {
    let [a,b,c]=u.map(i128::from); let [d,e,f]=v.map(i128::from); let [g,h,i]=w.map(i128::from);
    a*(e*i-f*h)-b*(d*i-f*g)+c*(d*h-e*g)
}
pub fn cube_vertices(u:Vector3,v:Vector3,w:Vector3)->[[i64;3];8] {
    std::array::from_fn(|k|std::array::from_fn(|j| {
        (if k&1!=0{i64::from(u[j])}else{0})+
        (if k&2!=0{i64::from(v[j])}else{0})+
        (if k&4!=0{i64::from(w[j])}else{0})
    }))
}
pub fn cube_edges()->Vec<(usize,usize)> {
    (0usize..8).flat_map(|k|(0..3).filter_map(move |j|if k&(1<<j)==0{Some((k,k|(1<<j)))}else{None})).collect()
}
#[cfg(test)]
mod volume_tests {
 use super::*;
 #[test] fn exhaustive_ternary() {
    let vectors:Vec<Vector3>=(-1..=1).flat_map(|a|(-1..=1).flat_map(move|b|(-1..=1).map(move|c|[a,b,c]))).collect();
    for &u in &vectors {for &v in &vectors {for &w in &vectors {
       let z=volume(u,v,w);
       let [a,b,c]=u.map(i128::from);let [d,e,f]=v.map(i128::from);let [g,h,i]=w.map(i128::from);
       assert_eq!(z,a*e*i+b*f*g+c*d*h-c*e*g-b*d*i-a*f*h);
       assert_eq!(volume(v,u,w),-z);
       assert_eq!(volume(v,w,u),z);
       assert_eq!(volume(u,u,w),0);
    }}}
 }
 #[test] fn cube_topology(){let p=cube_vertices([1,0,0],[0,1,0],[0,0,1]);let e=cube_edges();assert_eq!(e.len(),12);for k in 0..8{assert_eq!(e.iter().filter(|&&(a,b)|a==k||b==k).count(),3);}for (a,b) in e{assert_eq!((0..3).map(|j|(p[a][j]-p[b][j]).abs()).sum::<i64>(),1);}}
 #[test] fn boundaries(){let m=i32::MIN;assert_eq!(volume([m,0,0],[0,m,0],[0,0,m]),i128::from(m).pow(3));assert_eq!(volume([1,0,0],[0,1,0],[0,0,1]),1);}
}

pub const PLANES4:[(usize,usize);6]=[(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)];
pub fn tesseract_vertices()->[[f64;4];16]{std::array::from_fn(|k|std::array::from_fn(|j|if k&(1<<j)==0{-1.0}else{1.0}))}
pub fn tesseract_edges()->Vec<(usize,usize)>{(0usize..16).flat_map(|k|(0..4).filter_map(move|j|if k&(1<<j)==0{Some((k,k|(1<<j)))}else{None})).collect()}
pub fn rotate4(mut p:[f64;4],plane:usize,theta:f64)->Option<[f64;4]>{
 let &(a,b)=PLANES4.get(plane)?;if !theta.is_finite()||p.iter().any(|x|!x.is_finite()){return None}
 let (s,c)=theta.sin_cos();let (x,y)=(p[a],p[b]);p[a]=c*x-s*y;p[b]=s*x+c*y;Some(p)
}
pub fn project4(p:[f64;4])->Option<[f64;3]>{
 if p.iter().any(|x|!x.is_finite())||p[3]>=4.0{return None}
 let k=4.0/(4.0-p[3]);Some([p[0]*k,p[1]*k,p[2]*k])
}
pub fn faces4(k:u32)->Option<usize>{if k>4{return None}let c=[1,4,6,4,1];Some(c[k as usize]*(1usize<<(4-k)))}
#[cfg(test)]
mod tesseract_tests{
 use super::*;
 #[test]fn topology(){let p=tesseract_vertices();let e=tesseract_edges();assert_eq!(e.len(),32);for i in 0..16{assert_eq!(e.iter().filter(|&&(a,b)|a==i||b==i).count(),4);}for(a,b)in e{assert_eq!((a^b).count_ones(),1);assert_eq!((0..4).map(|j|(p[a][j]-p[b][j]).powi(2)).sum::<f64>(),4.0);}assert_eq!((0..=4).map(|k|faces4(k).unwrap()).collect::<Vec<_>>(),vec![16,32,24,8,1]);}
 #[test]fn rotations(){for p in tesseract_vertices(){for plane in 0..6{for step in 0..360{let t=f64::from(step).to_radians();let q=rotate4(p,plane,t).unwrap();let back=rotate4(q,plane,-t).unwrap();assert!((q.iter().map(|x|x*x).sum::<f64>()-4.0).abs()<1e-12);assert!((0..4).all(|j|(back[j]-p[j]).abs()<1e-12));assert!(project4(q).unwrap().iter().all(|x|x.is_finite()));}}}}
 #[test]fn rejection(){assert!(rotate4([0.;4],6,0.).is_none());assert!(rotate4([0.;4],0,f64::NAN).is_none());assert!(project4([0.,0.,0.,4.]).is_none());assert!(faces4(5).is_none());}
}

pub fn torus_point(major:f64,minor:f64,u:f64,v:f64)->Option<[f64;3]>{
 if ![major,minor,u,v].iter().all(|x|x.is_finite())||minor<=0.||major<=minor||major>1e6{return None}
 let (su,cu)=u.sin_cos();let(sv,cv)=v.sin_cos();let rho=major+minor*cv;Some([rho*cu,rho*su,minor*sv])
}
pub fn torus_measures(major:f64,minor:f64)->Option<(f64,f64)>{
 torus_point(major,minor,0.,0.)?;
 let pi=std::f64::consts::PI;Some((4.*pi*pi*major*minor,2.*pi*pi*major*minor*minor))
}
#[cfg(test)]
mod torus_tests{
 use super::*;
 #[test]fn periodic_surface(){let tau=std::f64::consts::TAU;for major in [2.,3.,5.]{for minor in [0.5,1.,1.5]{for i in 0..48{for j in 0..36{
 let u=tau*f64::from(i)/48.;let v=tau*f64::from(j)/36.;let p=torus_point(major,minor,u,v).unwrap();
 let q=torus_point(major,minor,u+tau,v).unwrap();let s=torus_point(major,minor,u,v+tau).unwrap();
 assert!((0..3).all(|k|(p[k]-q[k]).abs()<1e-12));
 assert!((0..3).all(|k|(p[k]-s[k]).abs()<1e-12));
 assert!(((p[0].hypot(p[1])-major).powi(2)+p[2].powi(2)-minor*minor).abs()<1e-12);
 }}}}}
 #[test]fn area_quadrature(){let tau=std::f64::consts::TAU;for major in [2.,3.,5.]{for minor in [0.5,1.,1.5]{let n=360;let area:f64=(0..n).map(|j|tau*minor*(major+minor*(tau*(f64::from(j)+0.5)/f64::from(n)).cos())*tau/f64::from(n)).sum();assert!((area-torus_measures(major,minor).unwrap().0).abs()<1e-10);}}}
 #[test]fn reject(){for (a,b) in [(1.,1.),(1.,2.),(2.,0.),(2.,-1.),(f64::NAN,1.),(f64::INFINITY,1.),(1e7,1.)]{assert!(torus_point(a,b,0.,0.).is_none());assert!(torus_measures(a,b).is_none());}assert!(torus_point(2.,1.,f64::INFINITY,0.).is_none());}
}

 // GA-011: Clifford torus in the unit three-sphere.
pub fn clifford_point(u:f64,v:f64)->Option<[f64;4]>{
 if !u.is_finite()||!v.is_finite(){return None}
 let s=std::f64::consts::FRAC_1_SQRT_2;
 Some([s*u.cos(),s*u.sin(),s*v.cos(),s*v.sin()])
}
#[cfg(test)]
mod clifford_tests{
 use super::*;
 #[test]fn invariant_and_periodicity(){
 let tau=std::f64::consts::TAU;
 for i in 0..48{for j in 0..36{
 let u=tau*f64::from(i)/48.;let v=tau*f64::from(j)/36.;
 let p=clifford_point(u,v).unwrap();
 assert!((p.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);
 for q in [clifford_point(u+tau,v).unwrap(),clifford_point(u,v+tau).unwrap()]{
 assert!((0..4).all(|k|(p[k]-q[k]).abs()<1e-12));}
 for plane in 0..6{
 let q=rotate4(p,plane,0.73).unwrap();
 assert!((q.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);}
 }}}
 #[test]fn nonfinite_rejection(){
 assert!(clifford_point(f64::NAN,0.).is_none());
 assert!(clifford_point(0.,f64::INFINITY).is_none());
 }
}

 // GA-012: unit S3 to unit S2, with common phase fibers.
pub fn hopf_map(p:[f64;4])->Option<[f64;3]>{
 if p.iter().any(|x|!x.is_finite()||x.abs()>1.000000000001){return None}
 if (p.iter().map(|x|x*x).sum::<f64>()-1.).abs()>1e-12{return None}
 let [a,b,c,d]=p;
 Some([2.*(a*c+b*d),2.*(b*c-a*d),a*a+b*b-c*c-d*d])
}
pub fn hopf_fiber(theta:f64,longitude:f64,phase:f64)->Option<[f64;4]>{
 if !theta.is_finite()||!(0.0..=std::f64::consts::PI).contains(&theta)||!longitude.is_finite()||!phase.is_finite(){return None}
 let a=(theta/2.).cos();let b=(theta/2.).sin();
 let u=longitude.rem_euclid(std::f64::consts::TAU)+phase.rem_euclid(std::f64::consts::TAU);
 Some([a*u.cos(),a*u.sin(),b*phase.rem_euclid(std::f64::consts::TAU).cos(),b*phase.rem_euclid(std::f64::consts::TAU).sin()])
}
#[cfg(test)]
mod hopf_tests{
 use super::*;
 #[test]fn phase_invariance(){
 let pi=std::f64::consts::PI;let tau=2.*pi;
 for i in 0..=18{for j in 0..36{for k in 0..48{
 let theta=pi*f64::from(i)/18.;let l=tau*f64::from(j)/36.;let t=tau*f64::from(k)/48.;
 let p=hopf_fiber(theta,l,t).unwrap();let q=hopf_map(p).unwrap();
 let target=[theta.sin()*l.cos(),theta.sin()*l.sin(),theta.cos()];
 assert!((0..3).all(|a|(q[a]-target[a]).abs()<1e-12));
 assert!((q.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);
 }}}
 }
 #[test]fn equatorial_clifford(){let p=hopf_fiber(std::f64::consts::FRAC_PI_2,0.7,0.3).unwrap();assert!(hopf_map(p).unwrap()[2].abs()<1e-12);assert!((p[0].hypot(p[1])-std::f64::consts::FRAC_1_SQRT_2).abs()<1e-12);}
 #[test]fn reject_invalid(){assert!(hopf_map([0.;4]).is_none());assert!(hopf_map([f64::MAX;4]).is_none());assert!(hopf_map([f64::NAN;4]).is_none());assert!(hopf_fiber(-1.,0.,0.).is_none());assert!(hopf_fiber(0.,0.,f64::INFINITY).is_none());}
}

 // GA-013: ordered quaternion algebra and unit rotation.
pub type Quaternion=[f64;4];
pub fn quaternion_mul(p:Quaternion,q:Quaternion)->Quaternion{
 let [a,b,c,d]=p;let [e,f,g,h]=q;
 [a*e-b*f-c*g-d*h,a*f+b*e+c*h-d*g,a*g-b*h+c*e+d*f,a*h+b*g-c*f+d*e]
}
pub fn quaternion_conj([a,b,c,d]:Quaternion)->Quaternion{[a,-b,-c,-d]}
pub fn quaternion_rotate(q:Quaternion,v:[f64;3])->Option<[f64;3]>{
 if q.iter().any(|x|!x.is_finite()||x.abs()>1.000000000001)||v.iter().any(|x|!x.is_finite()){return None}
 if (q.iter().map(|x|x*x).sum::<f64>()-1.).abs()>1e-12{return None}
 let r=quaternion_mul(quaternion_mul(q,[0.,v[0],v[1],v[2]]),quaternion_conj(q));
 if r.iter().any(|x|!x.is_finite()){return None}Some([r[1],r[2],r[3]])
}
#[cfg(test)]
mod quaternion_tests{
 use super::*;
 #[test]fn basis_order(){
 let i=[0.,1.,0.,0.];let j=[0.,0.,1.,0.];let k=[0.,0.,0.,1.];
 assert_eq!(quaternion_mul(i,j),k);assert_eq!(quaternion_mul(j,i),k.map(|x|-x));
 for q in [i,j,k]{assert_eq!(quaternion_mul(q,q),[-1.,0.,0.,0.]);}
 }
 #[test]fn double_cover_and_norm(){
 for axis in 0..3{for step in 0..=720{
 let t=f64::from(step).to_radians()/2.;let mut q=[t.cos(),0.,0.,0.];q[axis+1]=t.sin();
 let v=[1.,2.,3.];let a=quaternion_rotate(q,v).unwrap();let b=quaternion_rotate(q.map(|x|-x),v).unwrap();
 assert!((0..3).all(|i|(a[i]-b[i]).abs()<1e-12));
 assert!((a.iter().map(|x|x*x).sum::<f64>()-14.).abs()<1e-12);
 }}}
 #[test]fn hopf_convention(){
 let tau=std::f64::consts::TAU;
 for i in 0..=18{for j in 0..36{for k in 0..12{
 let q=hopf_fiber(std::f64::consts::PI*f64::from(i)/18.,tau*f64::from(j)/36.,tau*f64::from(k)/12.).unwrap();
 let h=hopf_map(q).unwrap();let v=quaternion_rotate(quaternion_conj(q),[1.,0.,0.]).unwrap();
 assert!((v[0]-h[2]).abs()<1e-12);assert!((v[1]-h[1]).abs()<1e-12);assert!((v[2]-h[0]).abs()<1e-12);
 }}}
 }
 #[test]fn rejection(){assert!(quaternion_rotate([0.;4],[1.,0.,0.]).is_none());assert!(quaternion_rotate([1.,0.,0.,0.],[f64::NAN,0.,0.]).is_none());}
}

 // GA-014: complex spinor [Re alpha, Im alpha, Re beta, Im beta].
pub fn bloch_vector(p:[f64;4])->Option<[f64;3]>{
 let [x,y,z]=hopf_map(p)?;Some([x,-y,z])
}
pub fn spinor_apply(q:Quaternion,p:[f64;4])->Option<[f64;4]>{
 bloch_vector(p)?;
 quaternion_rotate(q,[1.,0.,0.])?;
 let [w,x,y,z]=q;let [a,b,c,d]=p;
 Some([w*a+z*b-y*c+x*d,w*b-z*a-y*d-x*c,
 y*a+x*b+w*c-z*d,y*b-x*a+w*d+z*c])
}
#[cfg(test)]
mod spinor_tests{
 use super::*;
 #[test]fn quaternion_matrix_parity(){
 let tau=std::f64::consts::TAU;
 for polar in 0..=12{for longitude in 0..24{
 let p=hopf_fiber(std::f64::consts::PI*f64::from(polar)/12.,tau*f64::from(longitude)/24.,0.3).unwrap();
 let b=bloch_vector(p).unwrap();
 for axis in 0..3{for step in 0..=24{
 let t=tau*f64::from(step)/24.;let mut q=[t.cos(),0.,0.,0.];q[axis+1]=t.sin();
 let s=spinor_apply(q,p).unwrap();let v=bloch_vector(s).unwrap();
 let r=quaternion_rotate(q,b).unwrap();
 assert!((0..3).all(|i|(v[i]-r[i]).abs()<1e-12));
 let neg=spinor_apply(q.map(|x|-x),p).unwrap();
 assert!((0..4).all(|i|(s[i]+neg[i]).abs()<1e-12));
 }}}}
 }
 #[test]fn phase_invariance(){
 for j in 0..360{
 let t=f64::from(j).to_radians();
 let a=bloch_vector(hopf_fiber(1.2,0.7,t).unwrap()).unwrap();
 let b=bloch_vector(hopf_fiber(1.2,0.7,0.).unwrap()).unwrap();
 assert!((0..3).all(|i|(a[i]-b[i]).abs()<1e-12));
 }}
 #[test]fn reject_invalid(){assert!(spinor_apply([0.;4],[1.,0.,0.,0.]).is_none());assert!(bloch_vector([0.;4]).is_none());assert!(spinor_apply([1.,0.,0.,0.],[f64::NAN;4]).is_none());}
}

 // GA-015: pure two-qubit amplitudes, each [real,imaginary].
pub type TwoQubit=[[f64;2];4];
pub fn entanglement(p:TwoQubit)->Option<(f64,f64)>{
 if p.iter().flatten().any(|x|!x.is_finite()||x.abs()>1.000000000001){return None}
 let norm=p.iter().flatten().map(|x|x*x).sum::<f64>();
 if (norm-1.).abs()>1e-12{return None}
 let [a,b,c,d]=p;
 let mul=|x:[f64;2],y:[f64;2]|[x[0]*y[0]-x[1]*y[1],x[0]*y[1]+x[1]*y[0]];
 let ad=mul(a,d);let bc=mul(b,c);
 let concurrence=2.*(ad[0]-bc[0]).hypot(ad[1]-bc[1])/norm;
 let na=a[0]*a[0]+a[1]*a[1]+b[0]*b[0]+b[1]*b[1];
 let nb=c[0]*c[0]+c[1]*c[1]+d[0]*d[0]+d[1]*d[1];
 let re=a[0]*c[0]+a[1]*c[1]+b[0]*d[0]+b[1]*d[1];
 let im=a[1]*c[0]-a[0]*c[1]+b[1]*d[0]-b[0]*d[1];
 Some((concurrence,(na*na+nb*nb+2.*(re*re+im*im))/(norm*norm)))
}
#[cfg(test)]
mod entanglement_tests{
 use super::*;
 #[test]fn schmidt_grid(){
 for i in 0..=90{for j in 0..360{
 let t=f64::from(i).to_radians();let p=f64::from(j).to_radians();
 let (c,r)=entanglement([[t.cos(),0.],[0.;2],[0.;2],[t.sin()*p.cos(),t.sin()*p.sin()]]).unwrap();
 assert!((c-(2.*t).sin()).abs()<1e-12);assert!((r-(1.-c*c/2.)).abs()<1e-12);
 }}}
 #[test]fn bell_states(){let s=std::f64::consts::FRAC_1_SQRT_2;for sign in [-1.,1.]{for p in [[[s,0.],[0.;2],[0.;2],[sign*s,0.]],[[0.;2],[s,0.],[sign*s,0.],[0.;2]]]{let(c,r)=entanglement(p).unwrap();assert!((c-1.).abs()<1e-12);assert!((r-0.5).abs()<1e-12);}}}
 #[test]fn product_states(){for i in 0..=18{for j in 0..=18{let a=f64::from(i)*0.1;let b=f64::from(j)*0.1;let p=[[a.cos()*b.cos(),0.],[a.cos()*b.sin(),0.],[a.sin()*b.cos(),0.],[a.sin()*b.sin(),0.]];let(c,r)=entanglement(p).unwrap();assert!(c.abs()<1e-12);assert!((r-1.).abs()<1e-12);}}}
 #[test]fn rejection(){assert!(entanglement([[0.;2];4]).is_none());assert!(entanglement([[f64::NAN;2];4]).is_none());assert!(entanglement([[f64::MAX;2];4]).is_none());}
}

 // GA-016: bounded qubit density geometry.
pub fn density_metrics(b:[f64;3])->Option<(f64,f64,[f64;2])>{
 if b.iter().any(|x|!x.is_finite()||x.abs()>1.000000000001){return None}
 let r2=b.iter().map(|x|x*x).sum::<f64>();
 if r2>1.+1e-12{return None}
 let r=r2.min(1.).sqrt();let l=[(1.+r)/2.,(1.-r)/2.];
 let entropy=-l.iter().filter(|&&x|x>0.).map(|&x|x*x.log2()).sum::<f64>();
 Some(((1.+r*r)/2.,entropy,l))
}
pub fn density_channel(b:[f64;3],k:f64,m:f64)->Option<[f64;3]>{
 density_metrics(b)?;
 if !(0. ..=1.).contains(&k)||!(0. ..=1.).contains(&m){return None}
 Some([m*k*b[0],m*k*b[1],m*b[2]])
}
#[cfg(test)]
mod density_tests{
 use super::*;
 #[test]fn channel_grid(){
 for i in 0..=18{for j in 0..36{
 let t=std::f64::consts::PI*f64::from(i)/18.;
 let p=std::f64::consts::TAU*f64::from(j)/36.;
 let b=[t.sin()*p.cos(),t.sin()*p.sin(),t.cos()];
 for k in 0..=10{for m in 0..=10{
 let k=f64::from(k)/10.;let m=f64::from(m)/10.;
 let q=density_channel(b,k,m).unwrap();let (purity,s,l)=density_metrics(q).unwrap();
 let expected=m*m*(k*k*t.sin().powi(2)+t.cos().powi(2));
 assert!((purity-(1.+expected)/2.).abs()<1e-12);
 assert!((l[0]+l[1]-1.).abs()<1e-12);
 assert!((-1e-12..=1.+1e-12).contains(&s));
 assert!((q[2]-m*b[2]).abs()<1e-12);
 }}}}
 }
 #[test]fn endpoints(){let(p,s,_)=density_metrics([0.,0.,1.]).unwrap();assert_eq!((p,s),(1.,0.));let(p,s,_)=density_metrics([0.;3]).unwrap();assert_eq!((p,s),(0.5,1.));}
 #[test]fn reduced_parity(){for i in 0..=90{
 let t=f64::from(i).to_radians();
 let (_,p)=entanglement([[t.cos(),0.],[0.;2],[0.;2],[t.sin(),0.]]).unwrap();
 let (q,_,_)=density_metrics([0.,0.,(2.*t).cos()]).unwrap();assert!((p-q).abs()<1e-12);
 }}
 #[test]fn invalid(){assert!(density_metrics([1.,1.,0.]).is_none());assert!(density_metrics([f64::NAN;3]).is_none());assert!(density_channel([0.;3],-1.,1.).is_none());assert!(density_channel([0.;3],1.,f64::NAN).is_none());}
}

 // GA-017: exact solution of the commuting Z Hamiltonian/dephasing model.
pub fn temporal_evolve(b:[f64;3],omega:f64,gamma:f64,t:f64)->Option<[f64;3]>{
 density_metrics(b)?;
 if !omega.is_finite()||!gamma.is_finite()||gamma<0.||!t.is_finite()||t<0.{return None}
 let angle=omega*t;let decay=gamma*t;
 if !angle.is_finite()||!decay.is_finite(){return None}
 let (s,c)=angle.sin_cos();let k=(-decay).exp();
 Some([k*(c*b[0]-s*b[1]),k*(s*b[0]+c*b[1]),b[2]])
}
#[cfg(test)]
mod temporal_tests{
 use super::*;
 #[test]fn semigroup_and_invariants(){
 for i in 0..=12{for j in 0..24{
 let a=std::f64::consts::PI*f64::from(i)/12.;let p=std::f64::consts::TAU*f64::from(j)/24.;
 let b=[a.sin()*p.cos(),a.sin()*p.sin(),a.cos()];
 for omega in [-2.,0.,2.]{for gamma in [0.,0.1,1.]{for step in 0..=20{
 let t=f64::from(step)/10.;let q=temporal_evolve(b,omega,gamma,t).unwrap();
 let r=temporal_evolve(q,omega,gamma,0.25).unwrap();
 let direct=temporal_evolve(b,omega,gamma,t+0.25).unwrap();
 assert!((0..3).all(|k|(r[k]-direct[k]).abs()<1e-12));
 assert_eq!(q[2],b[2]);
 let (purity,entropy,_)=density_metrics(q).unwrap();
 let (p0,s0,_)=density_metrics(b).unwrap();
 assert!(purity<=p0+1e-12);assert!(entropy+1e-12>=s0);
 }}}}}
 }
 #[test]fn reversible_limit(){
 let b=[0.3,0.4,0.5];
 let q=temporal_evolve(b,2.,0.,3.).unwrap();
 let r=temporal_evolve(q,-2.,0.,3.).unwrap();
 assert!((0..3).all(|k|(r[k]-b[k]).abs()<1e-12));
 }
 #[test]fn rejection(){
 assert!(temporal_evolve([0.;3],1.,-1.,1.).is_none());
 assert!(temporal_evolve([0.;3],1.,0.,-1.).is_none());
 assert!(temporal_evolve([0.;3],f64::NAN,0.,1.).is_none());
 assert!(temporal_evolve([0.;3],f64::MAX,0.,2.).is_none());
 }
}

 // GA-018: canonical tick-only observation receipts.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TemporalReceipt{pub seq:u64,pub tick:u64,pub digest:[u8;32]}
pub fn temporal_digest(prev:[u8;32],seq:u64,tick:u64)->[u8;32]{
 use sha2::{Digest,Sha256};
 let mut h=Sha256::new();h.update(b"GA018");h.update(prev);h.update(seq.to_be_bytes());h.update(tick.to_be_bytes());h.finalize().into()
}
#[derive(Default)]
pub struct TemporalLedger{records:Vec<TemporalReceipt>}
impl TemporalLedger{
 pub fn records(&self)->&[TemporalReceipt]{&self.records}
 pub fn append(&mut self,tick:u64)->Option<&TemporalReceipt>{
 if self.records.len()>=1024||self.records.last().is_some_and(|r|tick<=r.tick){return None}
 let seq=self.records.len() as u64+1;
 let prev=self.records.last().map_or([0;32],|r|r.digest);
 self.records.push(TemporalReceipt{seq,tick,digest:temporal_digest(prev,seq,tick)});
 self.records.last()
 }
}
pub fn verify_temporal(records:&[TemporalReceipt],expected:[u8;32])->bool{
 if records.len()>1024{return false}
 let mut prev=[0;32];let mut last=None;
 for (i,r) in records.iter().enumerate(){
 if r.seq!=i as u64+1||last.is_some_and(|t|r.tick<=t)||r.digest!=temporal_digest(prev,r.seq,r.tick){return false}
 prev=r.digest;last=Some(r.tick);
 }
 prev==expected
}
#[cfg(test)]
mod memory_tests{
 use super::*;
 #[test]fn capacity_and_order(){
 let mut l=TemporalLedger::default();
 for t in 0..1024{assert!(l.append(t).is_some());}
 let head=l.records()[1023].digest;assert!(l.append(1024).is_none());assert!(verify_temporal(l.records(),head));
 let mut l=TemporalLedger::default();l.append(5).unwrap();assert!(l.append(5).is_none());assert!(l.append(4).is_none());assert_eq!(l.records().len(),1);
 }
 #[test]fn mutation_and_truncation(){
 let mut l=TemporalLedger::default();for t in 0..16{l.append(t).unwrap();}
 let head=l.records()[15].digest;let mut r=l.records().to_vec();
 r[3].tick=99;assert!(!verify_temporal(&r,head));assert!(!verify_temporal(&l.records()[..15],head));
 r=l.records().to_vec();r.swap(2,3);assert!(!verify_temporal(&r,head));
 }
 #[test]fn deterministic_replay(){
 let mut a=TemporalLedger::default();let mut b=TemporalLedger::default();
 for t in [0,1,9,360,u64::MAX]{a.append(t).unwrap();b.append(t).unwrap();}
 assert_eq!(a.records(),b.records());assert!(verify_temporal(a.records(),b.records()[4].digest));
 }
}

#[cfg(test)]
mod witness_tests {
 use super::*;
 #[test] fn frozen_fixture_parity(){
 let mut ledger=TemporalLedger::default();
 for line in include_str!("../witness-fixtures.txt").lines(){
 let fields:Vec<_>=line.split_whitespace().collect();
 let seq:u64=fields[0].parse().unwrap();let tick:u64=fields[1].parse().unwrap();
 let r=ledger.append(tick).unwrap();assert_eq!(r.seq,seq);
 let hex=r.digest.iter().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join("");
 assert_eq!(hex,fields[2]);
 }}
 #[test] fn coordinated_repin(){
 let mut a=TemporalLedger::default();let mut b=TemporalLedger::default();
 for t in [0,1,9]{a.append(t).unwrap();}
 for t in [0,2,9]{b.append(t).unwrap();}
 let head=a.records()[2].digest;let changed=b.records()[2].digest;
 assert!(verify_temporal(a.records(),head));
 assert!(!verify_temporal(b.records(),head));
 assert!(verify_temporal(b.records(),changed));
 }
}

 // GA-020: strict read-only canonical receipt import.
fn custody_u64(s:&str)->Option<u64>{
 let n=s.parse::<u64>().ok()?;
 if n.to_string()!=s{return None}Some(n)
}
fn custody_hex(s:&str)->Option<[u8;32]>{
 if s.len()!=64||!s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return None}
 let mut out=[0;32];for (i,b) in out.iter_mut().enumerate(){*b=u8::from_str_radix(&s[i*2..i*2+2],16).ok()?;}Some(out)
}
pub fn verify_custody(input:&str,head:&str)->bool{
 if input.len()>131072{return false}
 let Some(expected)=custody_hex(head) else{return false};
 let mut records=Vec::new();
 let body=input.strip_suffix('\n').unwrap_or(input);
 if !body.is_empty(){for line in body.split('\n'){
 if records.len()>=1024{return false}
 let fields:Vec<_>=line.split(' ').collect();if fields.len()!=3{return false}
 let (Some(seq),Some(tick),Some(digest))=(custody_u64(fields[0]),custody_u64(fields[1]),custody_hex(fields[2])) else{return false};
 records.push(TemporalReceipt{seq,tick,digest});
 }}
 verify_temporal(&records,expected)
}
#[cfg(test)]
mod custody_tests{
 use super::*;
 const FIX:&str=include_str!("../witness-fixtures.txt");
 const HEAD:&str="88630bf9e44789cb7407f9fa6ed1f2c6ffb3d5f74ccdad4fcb30c6d241edf786";
 #[test]fn canonical_import(){assert!(verify_custody(FIX,HEAD));assert!(verify_custody(FIX.trim_end(),HEAD));assert!(verify_custody("",&"00".repeat(32)));}
 #[test]fn malformed(){for s in [FIX.replacen("1 0 ","01 0 ",1),FIX.replacen("1 0 ","1 +0 ",1),FIX.replacen("1 0 ","1  0 ",1),FIX.replacen("1 0 ","1 1 ",1),FIX.to_uppercase(),format!("{FIX}\n"),"x".repeat(131073)]{assert!(!verify_custody(&s,HEAD));}}
 #[test]fn external_head(){assert!(!verify_custody(FIX,&"00".repeat(32)));assert!(!verify_custody(FIX.lines().take(5).collect::<Vec<_>>().join("\n").as_str(),HEAD));assert!(!verify_custody(FIX,"invalid"));}
}

 // GA-021R: stable-isotope noble gas reference data.
pub const NOBLE_GAS_CORE:[(&str,u8,[u8;5]);5]=[
 ("He",2,[2,0,0,0,0]),("Ne",10,[2,8,0,0,0]),
 ("Ar",18,[2,8,8,0,0]),("Kr",36,[2,8,18,8,0]),
 ("Xe",54,[2,8,18,18,8])];
#[cfg(test)]
mod noble_tests{
 use super::*;
 #[test]fn neutral_counts_and_valence(){
 for (symbol,z,shells) in NOBLE_GAS_CORE{
 assert_eq!(shells.iter().sum::<u8>(),z);
 assert_eq!(*shells.iter().rev().find(|&&n|n!=0).unwrap(),if symbol=="He"{2}else{8});
 for (i,n) in shells.iter().enumerate(){assert!(usize::from(*n)<=2*(i+1)*(i+1));}
 }}
 #[test]fn recurrence(){assert_eq!(NOBLE_GAS_CORE.windows(2).map(|w|w[1].1-w[0].1).collect::<Vec<_>>(),vec![8,8,18,18]);}
}

// GA-022R: selected NIST neutral atomic air wavelengths (nm).
pub const NOBLE_SPECTRA:[(&str,[f64;3]);5]=[
 ("He",[501.5678,587.56148,667.81517]),
 ("Ne",[585.24879,640.2248,692.94673]),
 ("Ar",[696.5431,706.7218,750.3869]),
 ("Kr",[557.02894,587.0916,760.15457]),
 ("Xe",[823.1635,828.0117,881.9411]),
];
pub fn photon_vacuum_nm(nm:f64)->Option<(f64,f64)>{
 if !nm.is_finite()||nm<=0.{return None}
 let f=299792.458/nm;let e=1239.841984/nm;
 if !f.is_finite()||!e.is_finite()||f<=0.||e<=0.{return None}
 Some((f,e))
}
#[cfg(test)]
mod spectral_tests{
 use super::*;
 #[test]fn reference_lines(){
 for (i,(s,w)) in NOBLE_SPECTRA.iter().enumerate(){
 assert_eq!(*s,NOBLE_GAS_CORE[i].0);
 assert!(w.windows(2).all(|p|p[0]<p[1]));
 for &nm in w{let(f,e)=photon_vacuum_nm(nm).unwrap();assert!((f*nm-299792.458).abs()<1e-8);assert!((e*nm-1239.841984).abs()<1e-10);}
 }}
 #[test]fn invalid_wavelengths(){for nm in [0.,-1.,f64::NAN,f64::INFINITY,f64::from_bits(1)]{assert!(photon_vacuum_nm(nm).is_none());}}
}

// GA-023R: (Z,A,2I,reported rare decay); selected natural abundance register.
pub const NOBLE_ISOTOPES:[(u8,u8,u8,bool);23]=[
 (2,3,1,false),
 (2,4,0,false),
 (10,20,0,false),
 (10,21,3,false),
 (10,22,0,false),
 (18,36,0,false),
 (18,38,0,false),
 (18,40,0,false),
 (36,78,0,true),
 (36,80,0,false),
 (36,82,0,false),
 (36,83,9,false),
 (36,84,0,false),
 (36,86,0,false),
 (54,124,0,true),
 (54,126,0,false),
 (54,128,0,false),
 (54,129,1,false),
 (54,130,0,false),
 (54,131,3,false),
 (54,132,0,false),
 (54,134,0,false),
 (54,136,0,true),
];
pub fn noble_isotope(z:u8,a:u8)->Option<(u8,u8,bool)>{
 NOBLE_ISOTOPES.iter().find(|r|r.0==z&&r.1==a).map(|r|(a-z,r.2,r.3))
}
#[cfg(test)]
mod isotope_tests{
 use super::*;
 #[test]fn register(){assert_eq!(NOBLE_ISOTOPES.iter().filter(|r|!r.3).count(),20);assert_eq!(NOBLE_ISOTOPES.iter().filter(|r|r.2>0).count(),5);for (z,a,s,d) in NOBLE_ISOTOPES{assert_eq!(noble_isotope(z,a),Some((a-z,s,d)));assert_eq!(a%2,s%2);assert!(NOBLE_GAS_CORE.iter().any(|r|r.1==z));}}
 #[test]fn exclusions(){for (z,a) in [(36,78),(54,124),(54,136)]{assert!(noble_isotope(z,a).unwrap().2);}assert!(noble_isotope(86,222).is_none());assert!(noble_isotope(10,19).is_none());}
}

// GA-024R: dimensionless angular momentum, twice-spin integer encoding.
pub fn spin_levels(two_i:u8)->Option<Vec<i16>>{
 if two_i>9{return None}let j=i16::from(two_i);
 Some((-j..=j).step_by(2).collect())
}
pub fn spin_raise(two_i:u8,two_m:i16)->Option<f64>{
 if !spin_levels(two_i)?.contains(&two_m){return None}
 let i=f64::from(two_i)/2.;let m=f64::from(two_m)/2.;
 Some(((i-m)*(i+m+1.)).sqrt())
}
#[cfg(test)]
mod nuclear_spin_tests{
 use super::*;
 #[test]fn direct_sum(){assert_eq!(NOBLE_ISOTOPES.iter().filter(|r|r.2>0&&!r.3).map(|r|usize::from(r.2)+1).sum::<usize>(),22);}
 #[test]fn casimir_and_commutator(){
 for j in [0,1,3,9]{let levels=spin_levels(j).unwrap();let i=f64::from(j)/2.;
 for (k,&n) in levels.iter().enumerate(){let m=f64::from(n)/2.;let up=spin_raise(j,n).unwrap().powi(2);let down=if k==0{0.}else{spin_raise(j,levels[k-1]).unwrap().powi(2)};
 assert!((down-up-2.*m).abs()<1e-12);
 assert!((m*m+(up+down)/2.-i*(i+1.)).abs()<1e-12);
 }}}
 #[test]fn rejection(){assert!(spin_levels(10).is_none());assert!(spin_raise(1,0).is_none());assert!(spin_raise(3,5).is_none());}
}

// GA-025R: rounded bare-nucleus gamma/(2 pi), MHz/T.
pub const NOBLE_RESONANCE:[(&str,f64);5]=[("He-3",-32.436),("Ne-21",-3.363),("Kr-83",-1.644),("Xe-129",-11.860),("Xe-131",3.516)];
pub fn noble_resonance(index:usize,field:f64)->Option<f64>{
 if !field.is_finite()||field<0.||field>100.{return None}
 Some(NOBLE_RESONANCE.get(index)?.1.abs()*field)
}
#[cfg(test)]
mod resonance_tests{
 use super::*;
 #[test]fn field_grid(){for i in 0..5{for tick in 0..=1000{let b=f64::from(tick)/100.;let f=noble_resonance(i,b).unwrap();assert!((f-NOBLE_RESONANCE[i].1.abs()*b).abs()<1e-12);assert!((noble_resonance(i,b/2.).unwrap()*2.-f).abs()<1e-12);}}}
 #[test]fn boundaries(){assert_eq!(noble_resonance(0,0.),Some(0.));for b in [-1.,101.,f64::NAN,f64::INFINITY]{assert!(noble_resonance(0,b).is_none());}assert!(noble_resonance(5,1.).is_none());}
}

// GA-026R: spin-half Bloch relaxation, SI seconds and tesla.
pub fn noble_relax(b:[f64;3],index:usize,field:f64,t:f64,t1:f64,t2:f64,eq:f64)->Option<[f64;3]>{
 density_metrics(b)?;
 if ![0,3].contains(&index)||!t.is_finite()||t<0.||!t1.is_finite()||!t2.is_finite()||t1<=0.||t2<=0.||t2/2.>t1||!(-1. ..=1.).contains(&eq){return None}
 let freq=noble_resonance(index,field)?;
 let phase=-std::f64::consts::TAU*freq*1e6*t*NOBLE_RESONANCE[index].1.signum();
 if !phase.is_finite(){return None}
 let (s,c)=phase.sin_cos();let k=(-t/t2).exp();let l=(-t/t1).exp();
 let q=[k*(c*b[0]-s*b[1]),k*(s*b[0]+c*b[1]),l*b[2]+(1.-l)*eq];
 density_metrics(q)?;Some(q)
}
#[cfg(test)]
mod relaxation_tests{
 use super::*;
 #[test]fn semigroup(){for i in [0,3]{for field in [0.,0.000001,0.0001]{for t1 in [0.5,1.,2.]{for t2 in [t1/2.,t1,2.*t1]{for eq in [-1.,0.,1.]{for b in [[1.,0.,0.],[0.,0.,1.],[0.,0.,-1.],[0.3,0.4,0.5]]{for j in 0..=20{
 let t=f64::from(j)/20.;let q=noble_relax(b,i,field,t,t1,t2,eq).unwrap();
 let a=noble_relax(q,i,field,0.25,t1,t2,eq).unwrap();let d=noble_relax(b,i,field,t+0.25,t1,t2,eq).unwrap();
 assert!((0..3).all(|k|(a[k]-d[k]).abs()<1e-11));
 assert!((q[0].hypot(q[1])-b[0].hypot(b[1])*(-t/t2).exp()).abs()<1e-12);
 }}}}}}}}
 #[test]fn rejection(){assert!(noble_relax([1.,0.,0.],1,1.,1.,1.,1.,0.).is_none());assert!(noble_relax([1.,0.,0.],0,1.,1.,1.,3.,0.).is_none());assert!(noble_relax([1.,0.,0.],0,1.,1.,1.,1.,2.).is_none());}
}

// GA-027R: axial quadrupole eigenvalues in exact quarter units.
pub fn quadrupole_levels(two_i:u8)->Option<Vec<(i16,i32)>>{
 if ![1,3,9].contains(&two_i){return None}
 let j=i32::from(two_i);
 Some(spin_levels(two_i)?.into_iter().map(|m|{let n=i32::from(m);(m,3*n*n-j*(j+2))}).collect())
}
#[cfg(test)]
mod quadrupole_tests{
 use super::*;
 #[test]fn exact_spectra(){
 for (j,expected) in [(1,vec![0,0]),(3,vec![12,-12,-12,12]),(9,vec![144,48,-24,-72,-96,-96,-72,-24,48,144])]{let q=quadrupole_levels(j).unwrap();assert_eq!(q.iter().map(|r|r.1).collect::<Vec<_>>(),expected);assert_eq!(q.iter().map(|r|r.1).sum::<i32>(),0);for (a,b) in q.iter().zip(q.iter().rev()){assert_eq!(a.0,-b.0);assert_eq!(a.1,b.1);}}
 }
 #[test]fn combined_splitting(){for j in [1,3,9]{let q=quadrupole_levels(j).unwrap();for b in -20..=20{for k in -10..=10{let e:Vec<i32>=q.iter().map(|&(m,v)|-2*b*i32::from(m)+k*v).collect();assert_eq!(e.iter().sum::<i32>(),0);for (i,w) in e.windows(2).enumerate(){let m=i32::from(q[i].0);assert_eq!(w[1]-w[0],-4*b+12*k*(m+1));}}}}}
 #[test]fn rejection(){assert!(quadrupole_levels(0).is_none());assert!(quadrupole_levels(5).is_none());}
}

// GA-028R: bounded symmetric traceless tensors and planar rotations.
pub type EfgTensor=[[f64;3];3];
pub fn efg_tensor(p:[f64;5])->Option<EfgTensor>{
 if p.iter().any(|v|!v.is_finite()||v.abs()>100.){return None}
 let [a,b,c,d,e]=p;Some([[a,c,d],[c,b,e],[d,e,-a-b]])
}
pub fn efg_rotate(v:EfgTensor,axis:usize,theta:f64)->Option<EfgTensor>{
 if axis>2||!theta.is_finite()||v.iter().flatten().any(|x|!x.is_finite()||x.abs()>1000.){return None}
 let(s,c)=theta.sin_cos();let mut r=[[0.;3];3];let i=(axis+1)%3;let j=(axis+2)%3;r[axis][axis]=1.;r[i][i]=c;r[j][j]=c;r[i][j]=-s;r[j][i]=s;
 let mut q=[[0.;3];3];for a in 0..3{for b in 0..3{for k in 0..3{for l in 0..3{q[a][b]+=r[a][k]*v[k][l]*r[b][l];}}}}Some(q)
}
pub fn efg_invariants(v:EfgTensor)->[f64;3]{
 [v[0][0]+v[1][1]+v[2][2],v.iter().flatten().map(|x|x*x).sum(),v[0][0]*(v[1][1]*v[2][2]-v[1][2]*v[2][1])-v[0][1]*(v[1][0]*v[2][2]-v[1][2]*v[2][0])+v[0][2]*(v[1][0]*v[2][1]-v[1][1]*v[2][0])]
}
#[cfg(test)]
mod efg_tests{
 use super::*;
 #[test]fn rotation_grid(){for a in -2..=2{for b in -2..=2{for c in -2..=2{for d in -2..=2{for e in -2..=2{
 let v=efg_tensor([a as f64,b as f64,c as f64,d as f64,e as f64]).unwrap();let p=efg_invariants(v);
 for axis in 0..3{for k in 0..=12{let t=k as f64*std::f64::consts::TAU/12.;let q=efg_rotate(v,axis,t).unwrap();let z=efg_invariants(q);for i in 0..3{assert!((p[i]-z[i]).abs()<1e-10);for j in 0..3{assert!((q[i][j]-q[j][i]).abs()<1e-12);}}let back=efg_rotate(q,axis,-t).unwrap();for i in 0..3{for j in 0..3{assert!((back[i][j]-v[i][j]).abs()<1e-12);}}}
 }
 }}}}}}
 #[test]fn rejection(){assert!(efg_tensor([f64::NAN,0.,0.,0.,0.]).is_none());assert!(efg_tensor([101.,0.,0.,0.,0.]).is_none());let v=efg_tensor([0.;5]).unwrap();assert!(efg_rotate(v,3,0.).is_none());assert!(efg_rotate(v,0,f64::INFINITY).is_none());}
}

// GA-029R: complex Hermitian quadrupole Hamiltonian, [real, imaginary].
pub type HComplex=[f64;2];
pub type HMatrix=Vec<Vec<HComplex>>;
fn h_mul(a:&HMatrix,b:&HMatrix)->HMatrix{
 let n=a.len();let mut c=vec![vec![[0.;2];n];n];
 for i in 0..n{for k in 0..n{for j in 0..n{
 let [x,y]=a[i][k];let [u,v]=b[k][j];c[i][j][0]+=x*u-y*v;c[i][j][1]+=x*v+y*u;
 }}}c
}
pub fn noble_hamiltonian(two_i:u8,v:EfgTensor)->Option<HMatrix>{
 if ![0,1,3,9].contains(&two_i)||v.iter().flatten().any(|x|!x.is_finite()||x.abs()>1000.){return None}
 if (v[0][0]+v[1][1]+v[2][2]).abs()>1e-10{return None}
 for i in 0..3{for j in 0..3{if (v[i][j]-v[j][i]).abs()>1e-10{return None}}}
 let levels=spin_levels(two_i)?;let n=levels.len();let mut j=vec![vec![vec![[0.;2];n];n];3];
 for (k,&m) in levels.iter().enumerate(){j[2][k][k][0]=f64::from(m)/2.;if k+1<n{let a=spin_raise(two_i,m)?/2.;j[0][k+1][k][0]=a;j[0][k][k+1][0]=a;j[1][k+1][k][1]=-a;j[1][k][k+1][1]=a;}}
 let mut h=vec![vec![[0.;2];n];n];
 for a in 0..3{for b in 0..3{let p=h_mul(&j[a],&j[b]);let q=h_mul(&j[b],&j[a]);for x in 0..n{for y in 0..n{for k in 0..2{h[x][y][k]+=v[a][b]*(p[x][y][k]+q[x][y][k])/2.;}}}}}
 Some(h)
}
pub fn h_trace_powers(h:&HMatrix)->Vec<f64>{
 let mut p=h.clone();let mut out=Vec::new();for k in 1..=h.len(){out.push((0..h.len()).map(|i|p[i][i][0]).sum());if k<h.len(){p=h_mul(&p,h);}}out
}
#[cfg(test)]
mod noble_h_tests{
 use super::*;
 #[test]fn axial_and_controls(){let v=efg_tensor([-1.,-1.,0.,0.,0.]).unwrap();for j in [1,3,9]{let h=noble_hamiltonian(j,v).unwrap();let q=quadrupole_levels(j).unwrap();for a in 0..h.len(){for b in 0..h.len(){assert!((h[a][b][0]-if a==b{q[a].1 as f64/4.}else{0.}).abs()<1e-12);assert!(h[a][b][1].abs()<1e-12);}}}assert_eq!(noble_hamiltonian(0,v).unwrap(),vec![vec![[0.,0.]]]);}
 #[test]fn covariance(){for j in [0,1,3,9]{for a in -1..=1{for b in -1..=1{for c in -1..=1{for d in -1..=1{for e in -1..=1{
 let v=efg_tensor([a as f64,b as f64,c as f64,d as f64,e as f64]).unwrap();let h=noble_hamiltonian(j,v).unwrap();let n=h.len();let scale=h.iter().flatten().map(|z|z[0]*z[0]+z[1]*z[1]).sum::<f64>().sqrt().max(1.);
 let normalize=|mut m:HMatrix|{for z in m.iter_mut().flatten(){z[0]/=scale;z[1]/=scale;}m};
 let p=h_trace_powers(&normalize(h));
 for axis in 0..3{for k in 0..=4{let q=noble_hamiltonian(j,efg_rotate(v,axis,k as f64*std::f64::consts::PI/4.).unwrap()).unwrap();for x in 0..n{for y in 0..n{assert!((q[x][y][0]-q[y][x][0]).abs()<1e-10);assert!((q[x][y][1]+q[y][x][1]).abs()<1e-10);}}let r=h_trace_powers(&normalize(q));assert!(r[0].abs()<1e-10);for i in 0..n{assert!((r[i]-p[i]).abs()<1e-9);}if j<=1{assert!(scale<=1.);assert!(r[1.min(n-1)].abs()<1e-10);}}}
 }}}}}}}
 #[test]fn rejection(){assert!(noble_hamiltonian(5,[[0.;3];3]).is_none());assert!(noble_hamiltonian(3,[[1.;3];3]).is_none());assert!(noble_hamiltonian(3,[[0.,1.,0.],[0.,0.,0.],[0.,0.,0.]]).is_none());}
}

// GA-030R: bounded axis rotations by scaling and squaring.
fn hu_identity(n:usize)->HMatrix{let mut a=vec![vec![[0.;2];n];n];for i in 0..n{a[i][i][0]=1.;}a}
fn hu_dagger(a:&HMatrix)->HMatrix{let n=a.len();(0..n).map(|i|(0..n).map(|j|[a[j][i][0],-a[j][i][1]]).collect()).collect()}
pub fn noble_unitary(j:u8,axis:usize,t:f64)->Option<HMatrix>{
 if ![0,1,3,9].contains(&j)||axis>2||!t.is_finite()||t.abs()>16.*std::f64::consts::PI{return None}
 let levels=spin_levels(j)?;let n=levels.len();let mut a=vec![vec![[0.;2];n];n];let x=t/1024.;
 for (k,&m) in levels.iter().enumerate(){if axis==2{a[k][k][1]=-x*f64::from(m)/2.;}else if k+1<n{let c=x*spin_raise(j,m)?/2.;if axis==0{a[k+1][k][1]=-c;a[k][k+1][1]=-c;}else{a[k+1][k][0]=-c;a[k][k+1][0]=c;}}}
 let mut u=hu_identity(n);let mut term=u.clone();for k in 1..=18{term=h_mul(&term,&a);for i in 0..n{for l in 0..n{for p in 0..2{term[i][l][p]/=k as f64;u[i][l][p]+=term[i][l][p];}}}}
 for _ in 0..10{u=h_mul(&u,&u);}Some(u)
}
#[cfg(test)]
mod unitary_tests{
 use super::*;
 fn close(a:&HMatrix,b:&HMatrix,tol:f64){for i in 0..a.len(){for j in 0..a.len(){for k in 0..2{assert!((a[i][j][k]-b[i][j][k]).abs()<tol);}}}}
 #[test]fn phase_and_group(){for j in [0,1,3,9]{let id=hu_identity(j as usize+1);for axis in 0..3{let mut minus=id.clone();if j%2==1{for i in 0..minus.len(){minus[i][i][0]=-1.;}}
 close(&noble_unitary(j,axis,std::f64::consts::TAU).unwrap(),&minus,1e-10);close(&noble_unitary(j,axis,2.*std::f64::consts::TAU).unwrap(),&id,1e-10);
 for k in -8..=8{let t=k as f64*std::f64::consts::PI/4.;let u=noble_unitary(j,axis,t).unwrap();let inv=noble_unitary(j,axis,-t).unwrap();close(&h_mul(&u,&hu_dagger(&u)),&id,1e-10);close(&inv,&hu_dagger(&u),1e-10);close(&h_mul(&u,&noble_unitary(j,axis,0.37).unwrap()),&noble_unitary(j,axis,t+0.37).unwrap(),1e-10);}
 }}}
 #[test]fn covariance(){for j in [0,1,3,9]{for axis in 0..3{for k in 0..=8{let t=k as f64*std::f64::consts::PI/4.;let u=noble_unitary(j,axis,t).unwrap();for p in [[1.,-1.,0.3,0.5,-0.2],[-1.,-1.,0.,0.,0.],[0.,0.,1.,1.,1.]]{let v=efg_tensor(p).unwrap();let h=noble_hamiltonian(j,v).unwrap();let q=noble_hamiltonian(j,efg_rotate(v,axis,t).unwrap()).unwrap();close(&h_mul(&h_mul(&u,&h),&hu_dagger(&u)),&q,1e-8);}}}}}
 #[test]fn rejection(){assert!(noble_unitary(5,0,0.).is_none());assert!(noble_unitary(1,3,0.).is_none());assert!(noble_unitary(1,0,f64::NAN).is_none());}
}

// GA-031R: signed unit quaternion, active rotation convention.
pub fn noble_qmul(a:[f64;4],b:[f64;4])->[f64;4]{
 let [w,x,y,z]=a;let [v,p,q,r]=b;
 [w*v-x*p-y*q-z*r,w*p+x*v+y*r-z*q,w*q-x*r+y*v+z*p,w*r+x*q-y*p+z*v]
}
fn noble_qnorm(q:[f64;4])->Option<[f64;4]>{
 if q.iter().any(|x|!x.is_finite()){return None}
 let n=q.iter().map(|x|x*x).sum::<f64>().sqrt();
 if !n.is_finite()||(n-1.).abs()>1e-10{return None}Some(q.map(|x|x/n))
}
pub fn noble_qmatrix(q:[f64;4])->Option<EfgTensor>{
 let [w,x,y,z]=noble_qnorm(q)?;
 Some([[1.-2.*(y*y+z*z),2.*(x*y-w*z),2.*(x*z+w*y)],
 [2.*(x*y+w*z),1.-2.*(x*x+z*z),2.*(y*z-w*x)],
 [2.*(x*z-w*y),2.*(y*z+w*x),1.-2.*(x*x+y*y)]])
}
pub fn noble_quaternion_unitary(j:u8,q:[f64;4])->Option<HMatrix>{
 if ![0,1,3,9].contains(&j){return None}
 let [w,x,y,z]=noble_qnorm(q)?;let s=x.hypot(y).hypot(z);
 if s==0.{let mut u=hu_identity(j as usize+1);if w<0.&&j%2==1{for i in 0..u.len(){u[i][i][0]=-1.;}}return Some(u)}
 let t=2.*s.atan2(w)/1024.;let n=j as usize+1;let mut a=vec![vec![[0.;2];n];n];
 for (k,m) in spin_levels(j)?.into_iter().enumerate(){a[k][k][1]=-t*(z/s)*f64::from(m)/2.;if k+1<n{let c=t*spin_raise(j,m)?/2.;a[k+1][k]=[-c*(y/s),-c*(x/s)];a[k][k+1]=[c*(y/s),-c*(x/s)];}}
 let mut u=hu_identity(n);let mut term=u.clone();for k in 1..=18{term=h_mul(&term,&a);for i in 0..n{for l in 0..n{for p in 0..2{term[i][l][p]/=k as f64;u[i][l][p]+=term[i][l][p];}}}}
 for _ in 0..10{u=h_mul(&u,&u);}Some(u)
}
#[cfg(test)]
mod quaternion_noble_tests{
 use super::*;
 fn close(a:&HMatrix,b:&HMatrix,tol:f64){for i in 0..a.len(){for j in 0..a.len(){for k in 0..2{assert!((a[i][j][k]-b[i][j][k]).abs()<tol);}}}}
 #[test]fn arbitrary_axis(){for j in [0,1,3,9]{for axis in [[1.,2.,3.],[-2.,1.,4.],[0.,0.,1.],[1.,0.,0.],[0.,1.,0.]]{let n=axis.iter().map(|x|x*x).sum::<f64>().sqrt();for k in 0..=16{let t=k as f64*std::f64::consts::PI/8.;let(s,c)=(t/2.).sin_cos();let q=[c,s*axis[0]/n,s*axis[1]/n,s*axis[2]/n];let u=noble_quaternion_unitary(j,q).unwrap();let mut shadow=u.clone();if j%2==1{for z in shadow.iter_mut().flatten(){*z=z.map(|x|-x);}}close(&noble_quaternion_unitary(j,q.map(|x|-x)).unwrap(),&shadow,1e-9);close(&h_mul(&u,&hu_dagger(&u)),&hu_identity(j as usize+1),1e-9);
 let r=noble_qmatrix(q).unwrap();let r2=noble_qmatrix(q.map(|x|-x)).unwrap();let v=efg_tensor([1.,-0.5,0.3,0.2,-0.4]).unwrap();let mut a=[[0.;3];3];for i in 0..3{for l in 0..3{assert!((r[i][l]-r2[i][l]).abs()<1e-12);for b in 0..3{for c in 0..3{a[i][l]+=r[i][b]*v[b][c]*r[l][c];}}}}
 let h=noble_hamiltonian(j,v).unwrap();close(&h_mul(&h_mul(&u,&h),&hu_dagger(&u)),&noble_hamiltonian(j,a).unwrap(),1e-8);
 }}}}
 #[test]fn composition(){let s=0.5_f64.sqrt();let a=[s,s,0.,0.];let b=[s,0.,s,0.];assert_ne!(noble_qmul(a,b),noble_qmul(b,a));for j in [0,1,3,9]{let u=noble_quaternion_unitary(j,a).unwrap();let v=noble_quaternion_unitary(j,b).unwrap();close(&h_mul(&u,&v),&noble_quaternion_unitary(j,noble_qmul(a,b)).unwrap(),1e-9);close(&h_mul(&v,&u),&noble_quaternion_unitary(j,noble_qmul(b,a)).unwrap(),1e-9);}}
 #[test]fn rejection(){assert!(noble_qmatrix([0.;4]).is_none());assert!(noble_qmatrix([f64::NAN,0.,0.,0.]).is_none());assert!(noble_quaternion_unitary(5,[1.,0.,0.,0.]).is_none());}
}

// GA-032R: spin-half Hopf map in [Re alpha, Im alpha, Re beta, Im beta].
pub fn noble_hopf(p:[f64;4])->Option<[f64;3]>{
 let [a,b,c,d]=noble_qnorm(p)?;
 Some([2.*(a*c+b*d),2.*(a*d-b*c),a*a+b*b-c*c-d*d])
}
pub fn noble_fiber(p:[f64;4],phi:f64)->Option<[f64;4]>{
 if !phi.is_finite(){return None}let [a,b,c,d]=noble_qnorm(p)?;let(s,t)=phi.sin_cos();
 Some([t*a-s*b,s*a+t*b,t*c-s*d,s*c+t*d])
}
pub fn noble_latitude_phase(theta:f64)->Option<f64>{
 if !theta.is_finite()||!(0. ..=std::f64::consts::PI).contains(&theta){return None}
 Some(-std::f64::consts::PI*(1.-theta.cos()))
}
#[cfg(test)]
mod noble_hopf_tests{
 use super::*;
 #[test]fn fiber_grid(){for k in 0..=24{let theta=k as f64*std::f64::consts::PI/24.;for l in 0..=36{let az=l as f64*std::f64::consts::TAU/36.;let p=[(theta/2.).cos(),0.,(theta/2.).sin()*az.cos(),(theta/2.).sin()*az.sin()];let n=noble_hopf(p).unwrap();let expected=[theta.sin()*az.cos(),theta.sin()*az.sin(),theta.cos()];for i in 0..3{assert!((n[i]-expected[i]).abs()<1e-12);}for j in 0..=36{let q=noble_fiber(p,j as f64*std::f64::consts::TAU/36.).unwrap();let r=noble_hopf(q).unwrap();assert!((r.iter().map(|x|x*x).sum::<f64>()-1.).abs()<1e-12);for i in 0..3{assert!((r[i]-n[i]).abs()<1e-12);}}}}}
 #[test]fn quaternion_bridge(){for k in 0..=36{let t=k as f64*std::f64::consts::TAU/36.;let(s,c)=(t/2.).sin_cos();let q=[c,s/3.,2.*s/3.,2.*s/3.];let u=noble_quaternion_unitary(1,q).unwrap();let p=[u[1][1][0],u[1][1][1],u[0][1][0],u[0][1][1]];let n=noble_hopf(p).unwrap();let r=noble_qmatrix(q).unwrap();for i in 0..3{assert!((n[i]-r[i][2]).abs()<1e-9);}}}
 #[test]fn geometric_phase(){for k in 0..=24{let t=k as f64*std::f64::consts::PI/24.;let a=(t/2.).cos().powi(2);let b=(t/2.).sin().powi(2);let step=std::f64::consts::TAU/4096.;let discrete=-4096.*(b*step.sin()).atan2(a+b*step.cos());assert!((discrete-noble_latitude_phase(t).unwrap()).abs()<1e-6);}assert!(noble_hopf([0.;4]).is_none());assert!(noble_fiber([1.,0.,0.,0.],f64::NAN).is_none());assert!(noble_latitude_phase(-1.).is_none());}
}

// GA-033R: equal-amplitude Clifford torus and ideal equatorial analyzer.
pub fn noble_clifford(u:f64,v:f64)->Option<[f64;4]>{
 if !u.is_finite()||!v.is_finite()||u.abs()>1e6||v.abs()>1e6{return None}
 let s=std::f64::consts::FRAC_1_SQRT_2;
 Some([s*u.cos(),s*u.sin(),s*v.cos(),s*v.sin()])
}
pub fn noble_clifford_probability(u:f64,v:f64,a:f64)->Option<f64>{
 if !a.is_finite()||a.abs()>1e6{return None}
 let n=noble_hopf(noble_clifford(u,v)?)?;
 Some(((1.+n[0]*a.cos()+n[1]*a.sin())/2.).clamp(0.,1.))
}
#[cfg(test)]
mod noble_clifford_tests{
 use super::*;
 #[test]fn periodicity(){let tau=std::f64::consts::TAU;for i in 0..36{for j in 0..36{
 let u=i as f64*tau/36.;let v=j as f64*tau/36.;let p=noble_clifford(u,v).unwrap();let n=noble_hopf(p).unwrap();
 let q=noble_clifford(u+tau,v-tau).unwrap();for k in 0..4{assert!((p[k]-q[k]).abs()<1e-12);}
 for l in 0..36{let t=l as f64*tau/36.;let r=noble_hopf(noble_clifford(u+t,v+t).unwrap()).unwrap();for k in 0..3{assert!((r[k]-n[k]).abs()<1e-12);}let prob=noble_clifford_probability(u,v,t).unwrap();assert!((prob-(1.+(v-u-t).cos())/2.).abs()<1e-12);}
 assert!(n[2].abs()<1e-12);assert!((n[0]-(v-u).cos()).abs()<1e-12);assert!((n[1]-(v-u).sin()).abs()<1e-12);
 }}}
 #[test]fn shadow_and_rejection(){let p=noble_clifford(0.3,0.7).unwrap();let q=noble_clifford(0.3+std::f64::consts::PI,0.7+std::f64::consts::PI).unwrap();for k in 0..4{assert!((p[k]+q[k]).abs()<1e-12);}assert!(noble_clifford(f64::NAN,0.).is_none());assert!(noble_clifford_probability(0.,0.,f64::INFINITY).is_none());}
}

// GA-034R: bounded integer winding and recurrence in radians.
pub fn noble_winding(p:i32,q:i32)->Option<(u32,i32,Option<f64>,Option<f64>)>{
 if !(-36..=36).contains(&p)||!(-36..=36).contains(&q){return None}
 let(mut a,mut b)=(p.unsigned_abs(),q.unsigned_abs());while b!=0{let r=a%b;a=b;b=r;}
 let d=q-p;let tau=std::f64::consts::TAU;
 Some((a,d,if a==0{None}else{Some(tau/f64::from(a))},if d==0{None}else{Some(tau/f64::from(d.abs()))}))
}
pub fn noble_winding_state(p:i32,q:i32,t:f64)->Option<[f64;4]>{
 noble_winding(p,q)?;noble_clifford(f64::from(p)*t,f64::from(q)*t)
}
#[cfg(test)]
mod noble_winding_tests{
 use super::*;
 #[test]fn recurrence_grid(){for p in -10..=10{for q in -10..=10{let(g,d,full,rel)=noble_winding(p,q).unwrap();assert_eq!(d,q-p);if g>0{assert_eq!(p%g as i32,0);assert_eq!(q%g as i32,0);for k in 1..=p.unsigned_abs().max(q.unsigned_abs()){if p%k as i32==0&&q%k as i32==0{assert!(k<=g);}}}for j in 0..36{let t=j as f64*std::f64::consts::TAU/36.;let s=noble_winding_state(p,q,t).unwrap();let n=noble_hopf(s).unwrap();assert!((n[0]-(f64::from(d)*t).cos()).abs()<1e-12);assert!((n[1]-(f64::from(d)*t).sin()).abs()<1e-12);assert!(n[2].abs()<1e-12);if let Some(x)=full{let a=noble_winding_state(p,q,t+x).unwrap();for i in 0..4{assert!((a[i]-s[i]).abs()<1e-12);}}if let Some(x)=rel{let a=noble_hopf(noble_winding_state(p,q,t+x).unwrap()).unwrap();for i in 0..3{assert!((a[i]-n[i]).abs()<1e-12);}}}}}}
 #[test]fn stationary_and_bounds(){assert_eq!(noble_winding(0,0),Some((0,0,None,None)));assert_eq!(noble_winding(1,1).unwrap().3,None);assert_eq!(noble_winding(3,9).unwrap().0,3);assert!(noble_winding(37,0).is_none());assert!(noble_winding_state(1,1,f64::NAN).is_none());}
}

// GA-035R: exact bounded oriented intersection in H_1(T^2;Z).
pub fn noble_intersection(a:[i32;2],b:[i32;2])->Option<i64>{
 if a.iter().chain(b.iter()).any(|x|!(-36..=36).contains(x)){return None}
 Some(i64::from(a[0])*i64::from(b[1])-i64::from(a[1])*i64::from(b[0]))
}
#[cfg(test)]
mod noble_homology_tests{
 use super::*;
 #[test]fn antisymmetric_grid(){for p in -10..=10{for q in -10..=10{for r in -10..=10{for s in -10..=10{let a=[p,q];let b=[r,s];let k=noble_intersection(a,b).unwrap();assert_eq!(k,-noble_intersection(b,a).unwrap());assert_eq!(noble_intersection(a,a),Some(0));assert_eq!(noble_intersection([1,1],b),Some(i64::from(s-r)));assert_eq!(noble_intersection([-p,-q],b),Some(-k));assert_eq!(noble_intersection([p+q,q],[r+s,s]),Some(k));assert_eq!(noble_intersection([q,p],[s,r]),Some(-k));}}}}}
 #[test]fn bilinear_grid(){for p in -2..=2{for q in -2..=2{for r in -2..=2{for s in -2..=2{for t in -2..=2{for u in -2..=2{let a=[p,q];let b=[r,s];let c=[t,u];assert_eq!(noble_intersection([p+r,q+s],c).unwrap(),noble_intersection(a,c).unwrap()+noble_intersection(b,c).unwrap());assert_eq!(noble_intersection(a,[r+t,s+u]).unwrap(),noble_intersection(a,b).unwrap()+noble_intersection(a,c).unwrap());}}}}}}}
 #[test]fn bounds(){assert_eq!(noble_intersection([36,-36],[36,36]),Some(2592));assert!(noble_intersection([37,0],[1,1]).is_none());assert!(noble_intersection([1,1],[i32::MIN,0]).is_none());}
}

// GA-036R: exact unimodular lattice arithmetic, checked i64 boundary.
pub fn noble_lattice(m:[[i64;2];2],v:[i64;2])->Option<[i64;2]>{
 let [[a,b],[c,d]]=m;
 let det=i128::from(a)*i128::from(d)-i128::from(b)*i128::from(c);
 if det!=1{return None}
 let dot=|x:i64,y:i64|->Option<i64>{i64::try_from((i128::from(x)*i128::from(v[0])).checked_add(i128::from(y)*i128::from(v[1]))?).ok()};
 Some([dot(a,b)?,dot(c,d)?])
}
pub fn noble_lattice_inverse(m:[[i64;2];2])->Option<[[i64;2];2]>{
 noble_lattice(m,[0,0])?;let [[a,b],[c,d]]=m;Some([[d,b.checked_neg()?],[c.checked_neg()?,a]])
}
#[cfg(test)]
mod noble_lattice_tests{
 use super::*;
 #[test]fn exact_grid(){let mut count=0;for a in -3..=3{for b in -3..=3{for c in -3..=3{for d in -3..=3{if a*d-b*c!=1{continue}count+=1;let m=[[a,b],[c,d]];let inv=noble_lattice_inverse(m).unwrap();for p in -3..=3{for q in -3..=3{for r in -3..=3{for s in -3..=3{let x=noble_lattice(m,[p,q]).unwrap();let y=noble_lattice(m,[r,s]).unwrap();assert_eq!(x[0]*y[1]-x[1]*y[0],p*s-q*r);assert_eq!(noble_lattice(inv,x),Some([p,q]));}}}}}}}}assert_eq!(count,116);}
 #[test]fn fibonacci(){let m=[[2,1],[1,1]];let inv=noble_lattice_inverse(m).unwrap();let mut v=[1,1];let mut n=0;while let Some(w)=noble_lattice(m,v){assert_eq!(noble_lattice(inv,w),Some(v));v=w;n+=1;}assert_eq!(n,45);assert_eq!(v,[7540113804746346429,4660046610375530309]);}
 #[test]fn reject(){assert!(noble_lattice([[2,0],[0,1]],[1,1]).is_none());assert!(noble_lattice([[0,1],[1,0]],[1,1]).is_none());assert!(noble_lattice([[1,i64::MAX],[0,1]],[1,1]).is_none());assert!(noble_lattice_inverse([[1,i64::MIN],[0,1]]).is_none());}
}

// GA-037R: finite modular cat map with exact inverse and cycle partition.
pub fn noble_cat(n:u32,p:[u32;2],inverse:bool)->Option<[u32;2]>{
 if !(2..=256).contains(&n)||p.iter().any(|x|*x>=n){return None}
 let n=i64::from(n);let [x,y]=p.map(i64::from);
 let (a,b)=if inverse{(x-y,-x+2*y)}else{(2*x+y,x+y)};
 Some([a.rem_euclid(n) as u32,b.rem_euclid(n) as u32])
}
pub fn noble_cat_cycles(n:u32)->Option<Vec<(u32,u32)>>{
 noble_cat(n,[0,0],false)?;let mut seen=vec![false;(n*n) as usize];let mut counts=std::collections::BTreeMap::new();
 for i in 0..n*n{if seen[i as usize]{continue}let mut j=i;let mut len=0;loop{if seen[j as usize]{if j!=i{return None}break}seen[j as usize]=true;len+=1;let p=noble_cat(n,[j/n,j%n],false)?;j=p[0]*n+p[1];}*counts.entry(len).or_insert(0)+=1;}
 Some(counts.into_iter().collect())
}
#[cfg(test)]
mod noble_cat_tests{
 use super::*;
 #[test]fn frozen_partitions(){for (n,expected) in [(3,vec![(1,1),(4,2)]),(6,vec![(1,1),(3,1),(4,2),(12,2)]),(9,vec![(1,1),(4,2),(12,6)]),(12,vec![(1,1),(3,5),(4,2),(12,10)]),(24,vec![(1,1),(3,5),(4,2),(6,8),(12,42)]),(36,vec![(1,1),(3,5),(4,2),(12,106)]),(48,vec![(1,1),(3,5),(4,2),(6,8),(12,186)])]{let c=noble_cat_cycles(n).unwrap();assert_eq!(c,expected);assert_eq!(c.iter().map(|(l,k)|l*k).sum::<u32>(),n*n);}}
 #[test]fn inverse_grid(){for n in [3,6,9,12,24,36,48]{let mut seen=std::collections::BTreeSet::new();for x in 0..n{for y in 0..n{let p=[x,y];let q=noble_cat(n,p,false).unwrap();assert!(seen.insert(q));assert_eq!(noble_cat(n,q,true),Some(p));let mut r=p;for _ in 0..if n==3{4}else{12}{r=noble_cat(n,r,false).unwrap();}assert_eq!(r,p);}}assert_eq!(seen.len(),(n*n) as usize);}}
 #[test]fn rejection(){assert!(noble_cat(0,[0,0],false).is_none());assert!(noble_cat(257,[0,0],false).is_none());assert!(noble_cat(3,[3,0],true).is_none());}
}

// GA-038R: exact modular matrix order and recurrence certificate.
pub fn noble_matrix_order(n:u32)->Option<u32>{
 if !(2..=256).contains(&n){return None}
 let mut a=[1,0,0,1];for k in 1..=n*n*n{
 a=[(2*a[0]+a[2])%n,(2*a[1]+a[3])%n,(a[0]+a[2])%n,(a[1]+a[3])%n];if a==[1,0,0,1]{return Some(k)}
 }None
}
pub fn noble_recurrence_gcd(k:u32)->Option<u128>{
 if !(1..=90).contains(&k){return None}let mut a=[1u128,0,0,1];
 for _ in 0..k{a=[a[0].checked_mul(2)?.checked_add(a[2])?,a[1].checked_mul(2)?.checked_add(a[3])?,a[0].checked_add(a[2])?,a[1].checked_add(a[3])?];}
 let gcd=|mut x:u128,mut y:u128|{while y!=0{let z=x%y;x=y;y=z;}x};
 Some([a[0]-1,a[1],a[2],a[3]-1].into_iter().fold(0,gcd))
}
#[cfg(test)]
mod noble_ancestry_tests{
 use super::*;
 #[test]fn divisor_orders(){let expected=[(2,3),(3,4),(4,3),(6,12),(8,6),(9,12),(12,12),(16,12),(18,12),(24,12),(36,12),(48,12),(72,12),(144,12)];assert_eq!(noble_recurrence_gcd(12),Some(144));for n in 2..=256{assert_eq!(noble_recurrence_gcd(12).unwrap()%u128::from(n)==0,noble_matrix_order(n).is_some_and(|k|12%k==0));}for (n,k) in expected{assert_eq!(noble_matrix_order(n),Some(k));let c=noble_cat_cycles(n).unwrap();assert_eq!(c.iter().map(|(l,m)|l*m).sum::<u32>(),n*n);let gcd=|mut x:u32,mut y:u32|{while y!=0{let z=x%y;x=y;y=z;}x};assert_eq!(c.iter().fold(1,|a,(l,_)|a/gcd(a,*l)*l),k);}}
 #[test]fn certificate_grid(){for k in 1..=36{let g=noble_recurrence_gcd(k).unwrap();for n in 2..=256{assert_eq!(g%u128::from(n)==0,k%noble_matrix_order(n).unwrap()==0);}}}
 #[test]fn rejection(){assert!(noble_matrix_order(1).is_none());assert!(noble_matrix_order(257).is_none());assert!(noble_recurrence_gcd(0).is_none());assert!(noble_recurrence_gcd(90).is_some());assert!(noble_recurrence_gcd(91).is_none());}
}

// GA-039R: coprime CRT reconstruction for bounded modular domains.
pub fn noble_crt(a:u32,b:u32,m:u32,n:u32)->Option<u32>{
 if m<2||n<2||m>256||n>256||a>=m||b>=n{return None}
 let(mut x,mut y)=(m,n);while y!=0{let r=x%y;x=y;y=r;}if x!=1{return None}
 (0..n).map(|k|a+m*k).find(|v|v%n==b)
}
pub fn noble_crt_cycle_product(a:&[(u32,u32)],b:&[(u32,u32)])->Option<Vec<(u32,u32)>>{
 let mut out=std::collections::BTreeMap::new();
 for &(p,c) in a{for &(q,d) in b{if p==0||q==0||c==0||d==0{return None}let(mut x,mut y)=(p,q);while y!=0{let r=x%y;x=y;y=r;}let l=(p/x).checked_mul(q)?;let k=x.checked_mul(c)?.checked_mul(d)?;let v=out.entry(l).or_insert(0u32);*v=(*v).checked_add(k)?;}}
 Some(out.into_iter().collect())
}
#[cfg(test)]
mod noble_prime_tests{
 use super::*;
 #[test]fn reconstruction(){for x in 0..144{for y in 0..144{let p=[x,y];let a=noble_cat(16,[x%16,y%16],false).unwrap();let b=noble_cat(9,[x%9,y%9],false).unwrap();assert_eq!(noble_crt(x%16,x%9,16,9),Some(x));assert_eq!(noble_crt(y%16,y%9,16,9),Some(y));assert_eq!([noble_crt(a[0],b[0],16,9).unwrap(),noble_crt(a[1],b[1],16,9).unwrap()],noble_cat(144,p,false).unwrap());}}}
 #[test]fn cycle_product(){let a=noble_cat_cycles(16).unwrap();let b=noble_cat_cycles(9).unwrap();let c=noble_crt_cycle_product(&a,&b).unwrap();assert_eq!(c,vec![(1,1),(3,5),(4,2),(6,8),(12,1722)]);assert_eq!(c,noble_cat_cycles(144).unwrap());assert_eq!(c.iter().map(|(l,k)|l*k).sum::<u32>(),20736);}
 #[test]fn rejection(){assert!(noble_crt(0,0,4,6).is_none());assert!(noble_crt(16,0,16,9).is_none());assert!(noble_crt_cycle_product(&[(0,1)],&[(1,1)]).is_none());}
}

// GA-099: bounded agentic codec selection.
pub mod anton;

pub mod soa;

pub mod soa_lab;

pub mod soa_memory;

pub mod soa_forge;

pub mod soa_evolution;

pub mod soa_genome;

pub mod soa_inheritance;

pub mod soa_selection;

pub mod soa_evaluation;

pub mod soa_swarm;

pub mod soa_hive;

pub mod soa_witnesses;

pub mod soa_embassy;

pub mod soa_consumption;

pub mod soa_finality;

pub mod soa_transaction;

pub mod soa_recovery;

pub mod soa_lock_owner;

pub mod soa_external_owner;

pub mod soa_sovereign_embassy;

pub mod soa_unified;

pub mod soa_seal;

pub mod soa_seal_chain;

pub mod soa_archive;

pub mod soa_continuum;

pub mod soa_highwater;
