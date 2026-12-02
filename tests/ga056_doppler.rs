// GA-056: thermal Doppler FWHM in GHz; wavelength in nm.
fn width(a: f64, wavelength: f64, t: f64) -> Option<f64> {
    if ![a,wavelength,t].iter().all(|x| x.is_finite() && *x > 0.0) { return None; }
    let w = (8.0*1.380649e-23*t*std::f64::consts::LN_2/(a*1.66053906660e-27)).sqrt()/wavelength;
    w.is_finite().then_some(w)
}
#[test] fn temperature_scaling() { assert!((width(4.,588.,1200.).unwrap()/width(4.,588.,300.).unwrap()-2.).abs()<1e-12); }
#[test] fn mass_scaling() { assert!((width(4.,588.,300.).unwrap()/width(16.,588.,300.).unwrap()-2.).abs()<1e-12); }
#[test] fn invalid_inputs() { for x in [0.,-1.,f64::NAN,f64::INFINITY] { assert!(width(x,588.,300.).is_none()); assert!(width(4.,x,300.).is_none()); assert!(width(4.,588.,x).is_none()); } }
