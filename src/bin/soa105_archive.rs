use akashic_geometry::soa_genome::create;
fn main(){let p=std::path::Path::new("soa105-archive");let h=create(p).expect("qualification");for x in h{print!("{x:02x}")}println!();}
