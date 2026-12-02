const T:f64=std::f64::consts::TAU;type P=[f64;2];type M=[f64;4];
fn step([u,v]:P,a:f64,p:f64)->(P,M){let b=3.*a*(3.*v+p).cos();let x=(u+a*(3.*v+p).sin()).rem_euclid(T);let c=6.*a*(6.*x-p).cos();let y=(v+a*(6.*x-p).sin()).rem_euclid(T);([x,y],[1.,b,c,1.+b*c])}
fn mul([a,b,c,d]:M,[e,f,g,h]:M)->M{[a*e+b*g,a*f+b*h,c*e+d*g,c*f+d*h]}
fn det([a,b,c,d]:M)->f64{a*d-b*c}
fn sv([a,b,c,d]:M)->(f64,f64){let s=((a+d).hypot(c-b)+(a-d).hypot(c+b))/2.;(s,(a*d-b*c).abs()/s)}
fn history(mut z:P,a:f64,n:usize)->(P,M){let mut j=[1.,0.,0.,1.];for k in 0..n{let(q,m)=step(z,a,T*k as f64/360.+1.23);z=q;j=mul(m,j);} (z,j)}
#[test]fn full_grid(){for a in [0.,0.001,0.005]{for i in 0..48{for k in 0..36{let (_,j)=history([i as f64*T/48.,k as f64*T/36.],a,360);let(s,t)=sv(j);assert!((det(j)-1.).abs()<1e-8);assert!(s>=1.-1e-10&&t<=1.+1e-10);assert!((s*t-1.).abs()<1e-8);}}}}
#[test]fn derivative_independent(){let h=1e-6;for a in [0.,0.001,0.005]{for n in [1,36,360]{let z=[0.7,1.2];let(_,j)=history(z,a,n);for k in 0..2{let mut p=z;let mut q=z;p[k]+=h;q[k]-=h;let(p,_)=history(p,a,n);let(q,_)=history(q,a,n);for l in 0..2{let d=p[l]-q[l];let measured=d.sin().atan2(d.cos())/(2.*h);assert!((measured-j[l*2+k]).abs()<1e-5);}}}}}
#[test]fn known_singular_values(){assert_eq!(sv([1.,0.,0.,1.]),(1.,1.));assert_eq!(sv([2.,0.,0.,0.5]),(2.,0.5));}
