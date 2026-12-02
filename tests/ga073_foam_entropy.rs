const T:f64=std::f64::consts::TAU;type P=[f64;2];
fn f([u,v]:P,a:f64,p:f64)->P{let x=(u+a*(3.*v+p).sin()).rem_euclid(T);[x,(v+a*(6.*x-p).sin()).rem_euclid(T)]}
fn inv([x,y]:P,a:f64,p:f64)->P{let v=(y-a*(6.*x-p).sin()).rem_euclid(T);[(x-a*(3.*v+p).sin()).rem_euclid(T),v]}
fn initial()->Vec<P>{(0..1728).map(|i|[T/2.+0.6*((i/36)as f64/48.+0.5/48.-0.5),T/2.+0.6*((i%36)as f64/36.+0.5/36.-0.5)]).collect()}
fn counts(p:&[P],u:usize,v:usize)->Vec<usize>{let mut c=vec![0;u*v];for &[x,y] in p{c[((x/T*u as f64).floor()as usize).min(u-1)*v+((y/T*v as f64).floor()as usize).min(v-1)]+=1;}c}
fn entropy(c:&[usize])->f64{let n=c.iter().sum::<usize>()as f64;-c.iter().filter(|&&x|x>0).map(|&x|{let p=x as f64/n;p*p.log2()}).sum::<f64>()}
#[test]fn nested_partition(){for seed in [0u32,369,2026]{let s=seed.wrapping_mul(1664525).wrapping_add(1013904223)as f64/4294967296.*T;for a in [0.,0.001,0.005]{let mut p=initial();for k in 0..=360{let c=[counts(&p,12,9),counts(&p,24,18),counts(&p,48,36)];let h=c.each_ref().map(|v|entropy(v));assert!(c.iter().all(|v|v.iter().sum::<usize>()==1728));assert!(h[0]<=h[1]+1e-12&&h[1]<=h[2]+1e-12);for (i,v) in h.iter().enumerate(){assert!(*v>=-1e-12&&*v<=(c[i].len()as f64).log2()+1e-12);}if k<360{for z in &mut p{*z=f(*z,a,T*k as f64/360.+s);}}}}}}
#[test]fn entropy_controls(){assert_eq!(entropy(&[1728,0]),0.);assert_eq!(entropy(&[864,864]),1.);}
#[test]fn reverse_reference(){let p=initial();let mut q=p.clone();let s=369u32.wrapping_mul(1664525).wrapping_add(1013904223)as f64/4294967296.*T;for k in 0..360{for z in &mut q{*z=f(*z,0.005,T*k as f64/360.+s);}}for k in (0..360).rev(){for z in &mut q{*z=inv(*z,0.005,T*k as f64/360.+s);}}for (a,b) in p.iter().zip(q){for i in 0..2{let d=a[i]-b[i];assert!(d.sin().atan2(d.cos()).abs()<1e-9);}}}
