const T:f64=std::f64::consts::TAU;type P=[f64;2];
fn g([u,v]:P,e:f64,f:f64,a:f64,b:f64)->P{[(e*u+a).rem_euclid(T),(f*v+b).rem_euclid(T)]}
fn step([u,v]:P,p:f64)->P{let x=(u+0.005*(3.*v+p).sin()).rem_euclid(T);[x,(v+0.005*(6.*x-p).sin()).rem_euclid(T)]}
fn conjugate([u,v]:P,p:f64,e:f64,f:f64,a:f64,b:f64)->P{let x=(u+e*0.005*(3.*f*(v-b)+p).sin()).rem_euclid(T);[x,(v+f*0.005*(6.*e*(x-a)-p).sin()).rem_euclid(T)]}
fn error(a:P,b:P)->f64{a.into_iter().zip(b).map(|(x,y)|(x-y).sin().atan2((x-y).cos()).abs()).fold(0.,f64::max)}
fn label(i:usize,n:usize,s:usize,e:i32)->usize{(if e==1{i as i32+s as i32}else{-(i as i32)-1+s as i32}).rem_euclid(n as i32)as usize}
#[test]fn exact_grid_labels(){for n in [36,48]{for s in 0..n{for e in [-1,1]{let mut seen=vec![false;n];for i in 0..n{let j=label(i,n,s,e);assert!(!seen[j]);seen[j]=true;let x=(e as f64*(i as f64+0.5)*T/n as f64+s as f64*T/n as f64).rem_euclid(T);assert_eq!((x/T*n as f64).floor()as usize,j);}}}}}
#[test]fn conjugated_histories(){for e in [-1.,1.]{for f in [-1.,1.]{for (a,b) in [(0.,0.),(7.*T/48.,12.*T/36.),(T/2.,T/3.)]{for i in 0..48{for j in 0..36{let mut x=[(i as f64+0.5)*T/48.,(j as f64+0.5)*T/36.];let mut y=g(x,e,f,a,b);for k in 0..360{let p=T*k as f64/360.+1.23;x=step(x,p);y=conjugate(y,p,e,f,a,b);assert!(error(g(x,e,f,a,b),y)<1e-9);}}}}}}}
#[test]fn arbitrary_translation_not_symmetry(){let x=[0.4,0.7];let a=0.37;assert!(error(step(g(x,1.,1.,a,0.),0.2),g(step(x,0.2),1.,1.,a,0.))>1e-4);}
