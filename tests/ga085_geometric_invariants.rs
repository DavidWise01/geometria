#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct G{i:i32,j:i32,e:i32,f:i32}
const ID:G=G{i:0,j:0,e:1,f:1};
fn mul(a:G,b:G)->G{G{i:(a.i+a.e*b.i).rem_euclid(48),j:(a.j+a.f*b.j).rem_euclid(36),e:a.e*b.e,f:a.f*b.f}}
fn inv(a:G)->G{G{i:(-a.e*a.i).rem_euclid(48),j:(-a.f*a.j).rem_euclid(36),e:a.e,f:a.f}}
fn act(a:G,(i,j):(i32,i32))->(i32,i32){((a.e*i+a.i).rem_euclid(48),(a.f*j+a.j).rem_euclid(36))}
fn all()->Vec<G>{let mut v=Vec::new();for i in 0..48{for j in 0..36{for e in [-1,1]{for f in [-1,1]{v.push(G{i,j,e,f});}}}}v}
fn valid(a:G)->bool{(0..48).contains(&a.i)&&(0..36).contains(&a.j)&&a.e.abs()==1&&a.f.abs()==1}
#[test]fn complete_closure(){let v=all();assert_eq!(v.len(),6912);for &a in &v{for &b in &v{assert!(valid(mul(a,b)));}}}
#[test]fn identity_inverse(){for a in all(){assert_eq!(mul(a,ID),a);assert_eq!(mul(ID,a),a);assert_eq!(mul(a,inv(a)),ID);assert_eq!(mul(inv(a),a),ID);}}
#[test]fn generator_associativity(){let gen=[G{i:1,..ID},G{j:1,..ID},G{e:-1,..ID},G{f:-1,..ID}];for a in all(){for b in gen{for c in gen{assert_eq!(mul(mul(a,b),c),mul(a,mul(b,c)));}}}}
#[test]fn orbit_burnside(){let mut orbit=std::collections::BTreeSet::new();let(mut stabilizer,mut sum)=(0,0);for a in all(){let p=act(a,(0,0));orbit.insert(p);if p==(0,0){stabilizer+=1;}let mut fixed=0;for i in 0..48{for j in 0..36{if act(a,(i,j))==(i,j){fixed+=1;}}}sum+=fixed;}assert_eq!(orbit.len(),1728);assert_eq!(stabilizer,4);assert_eq!(sum,6912);}
