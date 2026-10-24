//! NC-GYM-QUGB diagnostics (not a parity target): dimer spectrum, ordered QY vs s.
use nc_quantum_bio::{geometry, model};
use std::path::Path;
use std::time::Instant;

fn main() {
    let reference = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference");
    let g = geometry::read_pdb(&reference.join("1JFF.pdb")).unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let sites = geometry::dimer_sites(&g);
    let spec = model::spectrum(&sites, &[0.0; 8]);
    let gamma = model::gamma_cm();
    let mut r: Vec<f64> = spec.gammas_cm.iter().map(|x| x / gamma).collect();
    r.sort_by(|a, b| b.partial_cmp(a).unwrap());
    println!("gamma = {gamma:.6e} cm^-1; dimer Γ/γ = {:?}; QY(dimer) = {:.5}", r.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>(), model::thermal_qy(&spec, 300.0));
    for s in args.iter().map(|a| a.parse::<usize>().unwrap()) {
        let t0 = Instant::now();
        let a = geometry::assemble(&vec![g.clone(); 13 * s], &vec![Default::default(); 13 * s], s);
        let n = a.sites.len();
        let spec = model::spectrum(&a.sites, &vec![0.0; n]);
        let qy = model::thermal_qy(&spec, 300.0);
        let eta = spec.gammas_cm.iter().copied().fold(0.0, f64::max) / gamma;
        println!("s = {s:3} N = {n:5}: QY = {qy:.5}  eta_SR = {eta:.2}  sum Γ/γ = {:.6}  wall {:.2} s", spec.gammas_cm.iter().sum::<f64>() / gamma, t0.elapsed().as_secs_f64());
    }
}
