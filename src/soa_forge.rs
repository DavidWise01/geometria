//! SOA 2.3: fixed-template candidate generation.
pub fn candidate(w:u8)->Option<String>{
 if !(1..=12).contains(&w){return None}
 Some(format!("const WIDTH:u32={w};\n")+r#"
fn encode(s:&[u16])->Vec<(u16,usize)>{
 let mut out=Vec::new();let mut i=0;
 while i<s.len(){let mut n=1;while n<(1usize<<WIDTH)&&i+n<s.len()&&s[i+n]==s[i]{n+=1}
 out.push((s[i],n));i+=n;}out
}
fn main(){
 for k in 0..3{
 let s:Vec<u16>=match k{0=>vec![1500;600],1=>(0..1728).collect(),_=>(0..900).map(|i|i/30).collect()};
 let r=encode(&s);let d:Vec<u16>=r.iter().flat_map(|&(v,n)|std::iter::repeat(v).take(n)).collect();
 assert_eq!(d,s);assert!(r.iter().all(|&(v,n)|v<1728&&n>0&&n<=1usize<<WIDTH));
 println!("{}",r.len()*(11+WIDTH as usize));
 }
}
"#)
}
