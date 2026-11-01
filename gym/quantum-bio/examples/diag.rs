//! NC-GYM-QUGB diagnostics (not parity targets).
//!
//! - `diag qy S...`: dimer spectrum, then ordered-1JFF QY (W = 0) per spiral count.
//! - `diag bulk P M...`: ordered bulk tube (W = 0) of a `P`-spiral supercell repeated `M` times:
//!   QY, `η_SR`, the trace check `Σ Γ/(N γ)` and the wall time, per `M`.
//! - `diag tridiag S OUT`: reduces the ordered `S`-spiral `H_eff` (GPU worker if `QUGB_GPU_SOLVER`
//!   is set), saves the tridiagonal `(d, e)` to `OUT` as little-endian `(re, im)` f64 pairs (`d`
//!   then `e`), and reports whether implicit QL converges, with the process's peak memory.
//! - `diag qltest FILE`: implicit QL on a tridiagonal saved by `diag tridiag`.
//! - `diag backflow DT [SUB...]`: `𝒩(k)` for k = 2…13, both pairs, on a DT-ps grid over
//!   0–5000 ps, and on coarser SUB-ps grids subsampled from the same `D_k` series.
//! - `diag parity NAME [REFERENCE_DIR]`: runs one parity target against a reference dir.
//! - `diag frames DIR`: checks MD frame fixtures against 1JFF (NC-GYM-QUGB-021), then reports
//!   the dimer QY and the one-spiral QY (W = 0) built from each frame alone.
use nc_quantum_bio::{geometry, model, parity, reference};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn main() {
    let default_ref = Path::new(env!("CARGO_MANIFEST_DIR")).join("reference");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let g = geometry::read_pdb(&default_ref.join("1JFF.pdb")).unwrap();
    match args.first().map(String::as_str) {
        Some("qy") => {
            let sites = geometry::dimer_sites(&g);
            let spec = model::spectrum(&sites, &[0.0; 8]);
            let gamma = model::gamma_cm();
            let mut r: Vec<f64> = spec.gammas_cm.iter().map(|x| x / gamma).collect();
            r.sort_by(|a, b| b.partial_cmp(a).unwrap());
            println!("gamma = {gamma:.6e} cm^-1; dimer Γ/γ = {:?}; QY(dimer) = {:.5}", r.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>(), model::thermal_qy(&spec, model::T_KELVIN));
            for s in args[1..].iter().map(|a| a.parse::<usize>().unwrap()) {
                let t0 = Instant::now();
                let a = geometry::assemble(&vec![g.clone(); 13 * s], &vec![Default::default(); 13 * s], s);
                let n = a.sites.len();
                let spec = model::spectrum(&a.sites, &vec![0.0; n]);
                let qy = model::thermal_qy(&spec, model::T_KELVIN);
                let eta = spec.gammas_cm.iter().copied().fold(0.0, f64::max) / gamma;
                println!("s = {s:3} N = {n:5}: QY = {qy:.5}  eta_SR = {eta:.2}  sum Γ/γ = {:.6}  wall {:.2} s", spec.gammas_cm.iter().sum::<f64>() / gamma, t0.elapsed().as_secs_f64());
            }
        }
        Some("tridiag") => {
            let s: usize = args.get(1).expect("diag tridiag S OUT").parse().unwrap();
            let out = PathBuf::from(args.get(2).expect("diag tridiag S OUT"));
            let mut a = geometry::assemble(&vec![g.clone(); 13 * s], &vec![Default::default(); 13 * s], s);
            let n = a.sites.len();
            // `QUGB_ORDER_SEED`: reduce the sites in a seeded Fisher–Yates order (eigenvalues are invariant).
            if let Some(seed) = std::env::var("QUGB_ORDER_SEED").ok().and_then(|v| v.parse::<u64>().ok()) {
                let mut x = seed;
                for i in (1..n).rev() {
                    x = nc_datagen::splitmix64_once(x);
                    a.sites.swap(i, (x % (i as u64 + 1)) as usize);
                }
                println!("sites reordered with seed {seed}");
            }
            let offsets = vec![0.0; n];
            let t0 = Instant::now();
            let mut bridge = std::env::var("QUGB_GPU_SOLVER").ok().map(|cmd| nc_quantum_bio::gpu::Bridge::spawn(&cmd).expect("the GPU worker starts"));
            let reduced = model::tridiagonal_of_open(&a.sites, &offsets, bridge.as_mut()).expect("the reduction answers");
            println!("s = {s} N = {n}: reduction on the {} took {:.1} s", if bridge.is_some() { "GPU worker" } else { "CPU" }, t0.elapsed().as_secs_f64());
            match reduced {
                None => println!("the reduction declined: near-isotropic reflector"),
                Some((d, e)) => {
                    let mut bytes = Vec::with_capacity(32 * n);
                    for z in d.iter().chain(e.iter()) {
                        bytes.extend_from_slice(&z.re.to_le_bytes());
                        bytes.extend_from_slice(&z.im.to_le_bytes());
                    }
                    std::fs::write(&out, &bytes).unwrap();
                    println!("tridiagonal saved to {}", out.display());
                    let t1 = Instant::now();
                    match model::tridiagonal_eigenvalues(d, e) {
                        Ok(v) => {
                            let spec = model::Spectrum { energies_cm: v.iter().map(|z| z.re).collect(), gammas_cm: v.iter().map(|z| -2.0 * z.im).collect() };
                            println!("QL converged in {:.1} s: QY = {:.5}  eta_SR = {:.2}  sum Γ/(Nγ) = {:.9}", t1.elapsed().as_secs_f64(), model::thermal_qy(&spec, model::T_KELVIN), model::eta_sr(&spec), spec.gammas_cm.iter().sum::<f64>() / (n as f64 * model::gamma_cm()));
                        }
                        Err(f) => println!("QL FAILED after {:.1} s at l = {}, m = {} (block of {}), {} iterations", t1.elapsed().as_secs_f64(), f.l, f.m, f.m - f.l + 1, f.iterations),
                    }
                }
            }
            if let Ok(st) = std::fs::read_to_string("/proc/self/status") {
                if let Some(l) = st.lines().find(|l| l.starts_with("VmHWM")) {
                    println!("peak resident memory of this process: {}", l.trim_start_matches("VmHWM:").trim());
                }
            }
        }
        Some("qltest") => {
            // Implicit QL on a tridiagonal saved by `diag tridiag`: reports convergence and the pooled QY.
            let bytes = std::fs::read(args.get(1).expect("diag qltest FILE")).unwrap();
            let z: Vec<num_complex::Complex64> = bytes.as_chunks::<16>().0.iter().map(|c| num_complex::Complex64::new(f64::from_le_bytes(c[..8].try_into().unwrap()), f64::from_le_bytes(c[8..].try_into().unwrap()))).collect();
            let n = z.len() / 2;
            let (d, e) = (z[..n].to_vec(), z[n..].to_vec());
            let t0 = Instant::now();
            match model::tridiagonal_eigenvalues(d, e) {
                Ok(v) => {
                    let spec = model::Spectrum { energies_cm: v.iter().map(|z| z.re).collect(), gammas_cm: v.iter().map(|z| -2.0 * z.im).collect() };
                    println!("N = {n}: QL converged in {:.1} s: QY = {:.5}  eta_SR = {:.2}  sum Γ/(Nγ) = {:.9}", t0.elapsed().as_secs_f64(), model::thermal_qy(&spec, model::T_KELVIN), model::eta_sr(&spec), spec.gammas_cm.iter().sum::<f64>() / (n as f64 * model::gamma_cm()));
                }
                Err(f) => println!("N = {n}: QL FAILED after {:.1} s at l = {}, m = {} (block of {}), {} iterations", t0.elapsed().as_secs_f64(), f.l, f.m, f.m - f.l + 1, f.iterations),
            }
        }
        Some("bulk") => {
            let p: usize = args.get(1).expect("diag bulk P M...").parse().unwrap();
            let a = geometry::assemble(&vec![g.clone(); 13 * p], &vec![Default::default(); 13 * p], p);
            let offsets = vec![0.0; a.sites.len()];
            for m in args[2..].iter().map(|a| a.parse::<usize>().unwrap()) {
                let t0 = Instant::now();
                let tube = nc_quantum_bio::bulk::BulkTube::new(&a.sites, &offsets, p, m).unwrap();
                let spec = tube.spectrum();
                let n = spec.energies_cm.len();
                let gamma = model::gamma_cm();
                println!(
                    "p = {p:3} M = {m:6} s = {:6} N = {n:8}: QY = {:.5}  eta_SR = {:.2}  sum Γ/(Nγ) = {:.9}  wall {:.2} s",
                    p * m,
                    model::thermal_qy(&spec, model::T_KELVIN),
                    model::eta_sr(&spec),
                    spec.gammas_cm.iter().sum::<f64>() / (n as f64 * gamma),
                    t0.elapsed().as_secs_f64()
                );
            }
        }
        Some("backflow") => {
            let dt: f64 = args.get(1).map(|a| a.parse().unwrap()).unwrap_or(1.0);
            let steps = (5000.0 / dt).round() as usize;
            let times: Vec<f64> = (0..=steps).map(|i| i as f64 * dt).collect();
            let t0 = Instant::now();
            let d = parity::backflow_trace_distances(&g, &times);
            println!("dt = {dt} ps, {} samples, wall {:.1} s", times.len(), t0.elapsed().as_secs_f64());
            // Coarser grids (multiples of DT) are subsampled from the same series.
            let subs: Vec<f64> = args.get(2..).unwrap_or(&[]).iter().map(|a| a.parse().unwrap()).collect();
            for ((k, p), series) in &d {
                let max = series.iter().copied().fold(0.0, f64::max);
                let coarse: Vec<String> = subs
                    .iter()
                    .map(|&sub| {
                        let stride = (sub / dt).round() as usize;
                        let sampled: Vec<f64> = series.iter().step_by(stride).copied().collect();
                        format!("N@{sub}ps = {:.4}", parity::backflow_integral(&sampled, sub))
                    })
                    .collect();
                println!("k = {k:2} {p:10}: N(k) = {:.4}  D(0) = {:.4}  D(5000) = {:.4}  max D = {max:.4}  {}", parity::backflow_integral(series, dt), series[0], series[series.len() - 1], coarse.join("  "));
            }
        }
        Some("parity") => {
            let reference: PathBuf = args.get(2).map(PathBuf::from).unwrap_or(default_ref);
            let t0 = Instant::now();
            let out = match args.get(1).map(String::as_str) {
                Some("006") => parity::dimer_coherence_entanglement(&reference),
                Some("007") => parity::spiral_backflow(&reference),
                Some("008") => parity::ten_spiral_md_qy(&reference),
                Some("009") => parity::qy_vs_spirals(&reference),
                Some("010") => parity::qy_vs_disorder(&reference),
                Some("011") => parity::trp3_removal(&reference),
                Some("018") => parity::added_trp(&reference),
                Some("019") => parity::ordered_reference_qy(&reference),
                other => panic!("unknown target {other:?}"),
            };
            match out {
                Ok(()) => println!("PASS ({:.1} s)", t0.elapsed().as_secs_f64()),
                Err(f) => println!("FAIL ({:.1} s), {} points:\n{}", t0.elapsed().as_secs_f64(), f.len(), f.join("\n")),
            }
        }
        Some("frames") => {
            let dir = PathBuf::from(&args[1]);
            println!("check: {:?}", reference::check_md_frames(&dir, &g));
            let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "csv")).collect();
            names.sort();
            for p in names {
                let f = geometry::read_frame_fixture(&p).unwrap();
                let dimer = model::thermal_qy(&model::spectrum(&geometry::dimer_sites(&f), &[0.0; 8]), model::T_KELVIN);
                let a = geometry::assemble(&vec![f; 13], &[Default::default(); 13], 1);
                let qy = model::thermal_qy(&model::spectrum(&a.sites, &vec![0.0; a.sites.len()]), model::T_KELVIN);
                println!("{}: QY dimer {dimer:.5}, one spiral {qy:.5}", p.file_name().unwrap().to_string_lossy());
            }
        }
        _ => eprintln!("usage: diag qy S... | diag backflow DT | diag parity NAME [REFERENCE_DIR] | diag frames DIR"),
    }
}
