//! Every target first loads all of its references (NC-GYM-QUGB-016) and fails before
//! computing anything if one is missing, undigitized or digest-mismatched. Targets run on
//! the CPU and are judged only by the design §6 tolerances, never by bitwise equality.
// @spec NC-GYM-QUGB-017
use crate::config::{self, FRAME_ORDERED};
use crate::dynamics::{self, Generator, Prep};
use crate::geometry::{self, DimerGeometry};
use crate::model;
use crate::observables;
use crate::reference::{self, Curve};
use nalgebra::DMatrix;
use nc_abi::TubulinDimerState;
use num_complex::Complex64;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub type Outcome = Result<(), Vec<String>>;

/// Spiral counts plotted in [G2] Figs. 1, 3 and 5 (design §2).
pub const SPIRALS: [usize; 9] = [1, 2, 5, 10, 20, 40, 60, 80, 100];
/// Realizations per ensemble point (design §5a).
pub const REALIZATIONS: u64 = 20;
/// Static-disorder strengths of [G2] Fig. 3, cm⁻¹.
pub const DISORDER_W: [u32; 5] = [0, 100, 200, 500, 1000];
/// QY tolerance, absolute (design §6).
const QY_TOL: f64 = 0.002;

/// Curve tolerance: ±5 % relative or ±0.005 absolute, whichever is looser (design §6).
fn curve_ok(got: f64, want: f64) -> bool {
    (got - want).abs() <= (0.05 * want.abs()).max(0.005)
}

/// Loaded references of one target.
struct Refs {
    curves: BTreeMap<String, Curve>,
    seeds: BTreeMap<String, u64>,
}

/// NC-GYM-QUGB-016 preflight: inputs, every named curve, every seed key and (if `md`) the
/// MD frame fixtures. Collects every problem and fails before anything is computed.
fn preflight(reference: &Path, curves: &[&str], seed_keys: &[String], md: bool) -> Result<Refs, Vec<String>> {
    let mut errs = Vec::new();
    if let Err(e) = reference::require_inputs(reference) {
        errs.push(format!("reference input: {e:?}"));
    }
    let mut loaded = BTreeMap::new();
    for &c in curves {
        match reference::load_curve(&reference.join("curves").join(c)) {
            Ok(curve) => {
                loaded.insert(c.to_string(), curve);
            }
            Err(e) => errs.push(format!("curves/{c}: {e:?}")),
        }
    }
    let mut seeds = BTreeMap::new();
    for k in seed_keys {
        match config::master_seed(&reference.join("seeds.toml"), k) {
            Ok(m) => {
                seeds.insert(k.clone(), m);
            }
            Err(e) => errs.push(format!("seed {k}: {e}")),
        }
    }
    if md {
        if let Err(e) = reference::verify_md_frames(&reference.join("md-frames")) {
            errs.push(format!("md-frames: {e:?}"));
        } else {
            match geometry::read_pdb(&reference.join("1JFF.pdb")) {
                Ok(jff) => {
                    if let Err(e) = reference::check_md_frames(&reference.join("md-frames"), &jff) {
                        errs.push(format!("md-frames: {e:?}"));
                    }
                }
                Err(e) => errs.push(e),
            }
        }
    }
    if errs.is_empty() {
        Ok(Refs { curves: loaded, seeds })
    } else {
        Err(errs)
    }
}

fn scalar(curves: &BTreeMap<String, Curve>, target: &str) -> Result<f64, Vec<String>> {
    let c = &curves["g2-scalars.csv"];
    let (ti, vi) = (c.col("target").map_err(|e| vec![e])?, c.col("value").map_err(|e| vec![e])?);
    c.rows.iter().find(|r| r[ti] == target).ok_or_else(|| vec![format!("g2-scalars.csv: no {target}")])?[vi].parse::<f64>().map_err(|e| vec![format!("g2-scalars.csv {target}: {e}")])
}

/// `gym/quantum-bio/out/<spec-id>/<variant>/s<s>/r<r>/sp` (design §8).
fn sp_base(reference: &Path, spec: &str, variant: &str, s: usize, r: u64) -> PathBuf {
    reference.parent().unwrap_or(Path::new(".")).join("out").join(spec).join(variant).join(format!("s{s}")).join(format!("r{r}")).join("sp")
}

/// Dimer geometries by `frame_index`: 1JFF for `0xFFFF_FFFF`, else the MD frame fixture.
struct Structures {
    reference: PathBuf,
    ordered: DimerGeometry,
    frames: HashMap<u32, DimerGeometry>,
}

impl Structures {
    fn new(reference: &Path) -> Result<Structures, String> {
        Ok(Structures { reference: reference.to_path_buf(), ordered: geometry::read_pdb(&reference.join("1JFF.pdb"))?, frames: HashMap::new() })
    }
    fn get(&mut self, frame_index: u32) -> Result<DimerGeometry, String> {
        if frame_index == FRAME_ORDERED {
            return Ok(self.ordered.clone());
        }
        if let Some(g) = self.frames.get(&frame_index) {
            return Ok(g.clone());
        }
        let g = geometry::read_frame_fixture(&self.reference.join("md-frames").join(format!("frame-{frame_index:04}.csv")))?;
        self.frames.insert(frame_index, g.clone());
        Ok(g)
    }
}

/// The network a set of slots describes: slots are validated first (NC-GYM-QUGB-014),
/// then placed by design §4 with each site's static-disorder offset at strength `w_cm`.
fn network(st: &mut Structures, slots: &[TubulinDimerState], w_cm: f64) -> Result<(Vec<geometry::Site>, Vec<f64>), String> {
    for (d, s) in slots.iter().enumerate() {
        config::validate_slot(s).map_err(|e| format!("dimer {d}: invalid slot ({e:?})"))?;
    }
    if !slots.len().is_multiple_of(13) && slots.len() != 1 {
        return Err(format!("{} dimers is not a whole number of spirals", slots.len()));
    }
    let dimers: Vec<DimerGeometry> = slots.iter().map(|s| st.get(s.frame_index)).collect::<Result<_, _>>()?;
    let present: Vec<[bool; 8]> = slots.iter().map(|s| s.site_present.map(|b| b == 1)).collect();
    let added: Vec<bool> = slots.iter().map(|s| s.dimer_flags & 1 == 1).collect();
    let sites = if slots.len() == 1 {
        let ss = geometry::dimer_sites(&dimers[0]);
        ss.iter().zip(present[0]).filter(|(_, p)| *p).map(|(s, _)| *s).collect()
    } else {
        geometry::assemble_sites(&dimers, &present, &added, slots.len() / 13).sites
    };
    let offsets = sites.iter().map(|s| model::disorder_offsets(slots[s.dimer].disorder_seed, w_cm, &[s.label])[0]).collect();
    Ok((sites, offsets))
}

/// QY of the assembly the slots describe.
fn qy_of(st: &mut Structures, slots: &[TubulinDimerState], w_cm: f64) -> Result<f64, String> {
    let (sites, offsets) = network(st, slots, w_cm)?;
    Ok(model::thermal_qy(&model::spectrum_checked(&sites, &offsets).map_err(|e| e.to_string())?, model::T_KELVIN))
}

/// A per-dimer variant of an ensemble assembly.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Variant {
    Base,
    Trp3Removed,
    AddTrp(f64),
    Disorder(u32),
}

impl Variant {
    fn name(self) -> String {
        match self {
            Variant::Base => "base".into(),
            Variant::Trp3Removed => "trp3-removed".into(),
            Variant::AddTrp(f) => format!("addtrp-{}", (f * 100.0).round() as u32),
            Variant::Disorder(w) => format!("W{w}"),
        }
    }
}

/// Slots of realization `r` of an `s`-spiral ensemble assembly (design §5a).
fn ensemble_slots(master: u64, r: u64, s: usize, v: Variant) -> Vec<TubulinDimerState> {
    let flags = match v {
        Variant::AddTrp(f) => config::modified(master, r, s, f),
        _ => vec![false; 13 * s],
    };
    (0..13 * s)
        .map(|d| {
            let (frame, seed) = config::derive(master, r, d as u64);
            let mut slot = config::slot(frame, seed);
            if v == Variant::Trp3Removed {
                slot.site_present[2] = 0;
            }
            slot.dimer_flags = flags[d] as u8;
            slot
        })
        .collect()
}

/// QY of realization `r`, after archiving its savepoint (design §8).
fn ensemble_qy(reference: &Path, st: &mut Structures, spec: &str, master: u64, r: u64, s: usize, v: Variant) -> Result<f64, String> {
    let slots = ensemble_slots(master, r, s, v);
    config::archive(&sp_base(reference, spec, &v.name(), s, r), &slots, r + 1)?;
    let w = if let Variant::Disorder(w) = v { w as f64 } else { 0.0 };
    qy_of(st, &slots, w)
}

/// Mean QY over the realizations.
fn mean_qy(reference: &Path, st: &mut Structures, spec: &str, master: u64, s: usize, v: Variant) -> Result<f64, String> {
    let mut sum = 0.0;
    for r in 0..REALIZATIONS {
        sum += ensemble_qy(reference, st, spec, master, r, s, v)?;
    }
    eprintln!("{spec} {}: s = {s}, mean QY {:.5}", v.name(), sum / REALIZATIONS as f64);
    Ok(sum / REALIZATIONS as f64)
}

/// Mean over `s ∈ SPIRALS` of the mean over `r` of the paired `ΔQY_{s,r}` (design §5a).
/// `base` caches the unperturbed QY per `(s, r)`, shared by perturbations of one target.
fn mean_delta_qy(reference: &Path, st: &mut Structures, spec: &str, master: u64, pert: Variant, base: &mut BTreeMap<(usize, u64), f64>) -> Result<f64, String> {
    let mut total = 0.0;
    for &s in &SPIRALS {
        let mut sum = 0.0;
        for r in 0..REALIZATIONS {
            let base = match base.get(&(s, r)) {
                Some(&q) => q,
                None => {
                    let q = ensemble_qy(reference, st, spec, master, r, s, Variant::Base)?;
                    base.insert((s, r), q);
                    q
                }
            };
            let p = ensemble_qy(reference, st, spec, master, r, s, pert)?;
            sum += 100.0 * (p / base - 1.0);
        }
        eprintln!("{spec} {}: s = {s}, mean ΔQY {:+.3} %", pert.name(), sum / REALIZATIONS as f64);
        total += sum / REALIZATIONS as f64;
    }
    Ok(total / SPIRALS.len() as f64)
}

/// Slots of an ordered 1JFF assembly at `W = 0` (`disorder_seed = 0`).
fn ordered_slots(dimers: usize) -> Vec<TubulinDimerState> {
    vec![config::slot(FRAME_ORDERED, 0); dimers]
}

/// The [G1] dimer preparations and their curve files.
const PREPS: [(&str, Prep); 4] = [("superradiant", Prep::Superradiant), ("subradiant", Prep::Subradiant), ("coherent", Prep::Coherent), ("mixed", Prep::Mixed)];

/// Parses a site-pair label `a-b` of Trp labels (1-based) into 0-based site indices.
fn parse_pair(p: &str) -> Result<(usize, usize), String> {
    let (a, b) = p.split_once(['-', '–']).ok_or_else(|| format!("pair {p:?} is not `a-b`"))?;
    let parse = |x: &str| x.trim().trim_start_matches("Trp").parse::<usize>().map_err(|e| format!("pair {p:?}: {e}"));
    let (a, b) = (parse(a)?, parse(b)?);
    if !(1..=8).contains(&a) || !(1..=8).contains(&b) || a == b {
        return Err(format!("pair {p:?} out of range"));
    }
    Ok((a - 1, b - 1))
}

// @spec NC-GYM-QUGB-006
pub fn dimer_coherence_entanglement(reference: &Path) -> Outcome {
    let mut names: Vec<String> = Vec::new();
    for (p, _) in PREPS {
        names.push(format!("g1-{p}-cl1.csv"));
        names.push(format!("g1-{p}-en.csv"));
    }
    names.push("g1-site-localized-eig.csv".into());
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let refs = preflight(reference, &names, &[], false)?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let slots = ordered_slots(1);
    config::archive(&sp_base(reference, "NC-GYM-QUGB-006", "base", 1, 0), &slots, 1).map_err(|e| vec![e])?;
    let (sites, _) = network(&mut st, &slots, 0.0).map_err(|e| vec![e])?;
    // (curve, prep, value column, has site column)
    let mut runs: Vec<(&Curve, Prep, &str, bool)> = Vec::new();
    for (p, prep) in PREPS {
        runs.push((&refs.curves[format!("g1-{p}-cl1.csv").as_str()], prep, "c_l1", false));
        runs.push((&refs.curves[format!("g1-{p}-en.csv").as_str()], prep, "e_n", false));
    }
    let mut fails = Vec::new();
    for (curve, prep, col, _) in runs {
        // (t, pair, published value, window): window > 0 compares the mean over
        // [t − w/2, t + w/2] sampled every 1 ps (design §6), for curves that oscillate faster
        // than the published raster resolves.
        let windowed = curve.col("window_ps").is_ok();
        let mut pts: Vec<(f64, (usize, usize), f64, f64)> = Vec::new();
        for r in 0..curve.rows.len() {
            let point = (|| -> Result<(f64, (usize, usize), f64, f64), String> {
                let w = if windowed { curve.num(r, "window_ps")? } else { 0.0 };
                Ok((curve.num(r, "t_ps")?, parse_pair(&curve.rows[r][curve.col("pair")?])?, curve.num(r, col)?, w))
            })();
            match point {
                Ok(p) => pts.push(p),
                Err(e) => fails.push(format!("{}: {e}", curve.source)),
            }
        }
        let samples = |t: f64, w: f64| -> Vec<f64> {
            if w > 0.0 {
                let (lo, hi) = ((t - w / 2.0).ceil() as i64, (t + w / 2.0).floor() as i64);
                (lo..=hi).map(|i| i as f64).collect()
            } else {
                vec![t]
            }
        };
        let mut times: Vec<f64> = pts.iter().flat_map(|p| samples(p.0, p.3)).collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        times.dedup();
        let rhos = dynamics::evolve(&sites, &dynamics::initial_state(&sites, prep), &times);
        for (t, (a, b), want, w) in pts {
            let ts = samples(t, w);
            let got = ts
                .iter()
                .map(|x| {
                    let rho = &rhos[times.iter().position(|y| y == x).unwrap()];
                    if col == "c_l1" { observables::pairwise_cl1(rho, a, b) } else { observables::pairwise_en(rho, a, b) }
                })
                .sum::<f64>()
                / ts.len() as f64;
            if !curve_ok(got, want) {
                let at = if w > 0.0 { format!("{w} ps window at {t} ps") } else { format!("t = {t} ps") };
                fails.push(format!("{} {prep:?} pair Trp{}-Trp{} {at}: {col} = {got:.5}, published {want}", curve.source, a + 1, b + 1));
            }
        }
    }
    // Site-localized preparations: eigenstate probabilities against [G1] Fig. 6.
    let eig = model::eigenstates(&sites, &vec![0.0; sites.len()]);
    let curve = &refs.curves["g1-site-localized-eig.csv"];
    let mut groups: BTreeMap<usize, Vec<(f64, f64, f64)>> = BTreeMap::new();
    for r in 0..curve.rows.len() {
        match (|| -> Result<(usize, f64, f64, f64), String> { Ok((curve.num(r, "site")? as usize, curve.num(r, "t_ps")?, curve.num(r, "gamma_ratio")?, curve.num(r, "p")?)) })() {
            Ok((site, t, ratio, p)) if (1..=8).contains(&site) => groups.entry(site).or_default().push((t, ratio, p)),
            Ok((site, ..)) => fails.push(format!("{}: site {site} out of range", curve.source)),
            Err(e) => fails.push(format!("{}: {e}", curve.source)),
        }
    }
    for (site, pts) in groups {
        let mut times: Vec<f64> = pts.iter().map(|p| p.0).collect();
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        times.dedup();
        let rhos = dynamics::evolve(&sites, &dynamics::initial_state(&sites, Prep::Site(site - 1)), &times);
        for (t, ratio, want) in pts {
            let Some(e) = eig.iter().find(|e| (e.gamma_ratio - ratio).abs() <= 0.005) else {
                fails.push(format!("{}: no eigenstate with Γ/γ = {ratio} (±0.005)", curve.source));
                continue;
            };
            let got = observables::eigenstate_probability(&rhos[times.iter().position(|&x| x == t).unwrap()], &e.vector);
            if !curve_ok(got, want) {
                fails.push(format!("{} Trp{site} Γ/γ = {ratio} t = {t} ps: P = {got:.5}, published {want}", curve.source));
            }
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

/// The two initial pairs of the backflow target (design §5).
pub const BACKFLOW_PAIRS: [&str; 2] = ["population", "phase"];

/// `D_k(t)` for the ordered one-spiral network, `k = 2…13`, both pairs, sampled at
/// `times` (ps, ascending). Returns `d[(k, pair)][i]`.
///
/// The 13 states `|10⟩ = T₁` and `|01⟩ = T_k` are propagated jointly as the columns of
/// one factorized master-equation integration; each pair's density matrices are the
/// outer products of the corresponding (combinations of) columns.
// @spec NC-GYM-QUGB-007
pub fn backflow_trace_distances(g: &DimerGeometry, times: &[f64]) -> BTreeMap<(usize, &'static str), Vec<f64>> {
    let a = geometry::assemble(&vec![g.clone(); 13], &[Default::default(); 13], 1);
    let n = a.sites.len();
    let members: Vec<Vec<usize>> = (0..13).map(|m| (0..n).filter(|&i| a.sites[i].dimer == m).collect()).collect();
    let mut x0 = DMatrix::<Complex64>::zeros(n, 13);
    for (m, mem) in members.iter().enumerate() {
        for &i in mem {
            x0[(i, m)] = Complex64::new(1.0 / (mem.len() as f64).sqrt(), 0.0);
        }
    }
    let gen = Generator::new(&a.sites, &vec![0.0; n]);
    let mut out: BTreeMap<(usize, &'static str), Vec<f64>> = BTreeMap::new();
    for k in 2..=13 {
        for p in BACKFLOW_PAIRS {
            out.insert((k, p), vec![0.0; times.len()]);
        }
    }
    let h = std::f64::consts::FRAC_1_SQRT_2;
    gen.propagate(&x0, times, |i, x| {
        for k in 2..=13 {
            let idx: Vec<usize> = members[0].iter().chain(&members[k - 1]).copied().collect();
            let col = |c: usize| -> Vec<Complex64> { idx.iter().map(|&r| x[(r, c)]).collect() };
            let (u, v) = (col(0), col(k - 1));
            let plus: Vec<Complex64> = u.iter().zip(&v).map(|(a, b)| (a + b) * h).collect();
            let minus: Vec<Complex64> = u.iter().zip(&v).map(|(a, b)| (a - b) * h).collect();
            for (p, (s1, s2)) in BACKFLOW_PAIRS.iter().zip([(&u, &v), (&plus, &minus)]) {
                let m = idx.len();
                let diff = DMatrix::from_fn(m, m, |a, b| s1[a] * s1[b].conj() - s2[a] * s2[b].conj());
                out.get_mut(&(k, *p)).unwrap()[i] = observables::reduced_trace_distance(diff);
            }
        }
    });
    out
}

/// `𝒩(k)` from `D_k` on a uniform grid of spacing `dt` ps.
pub fn backflow_integral(d: &[f64], dt: f64) -> f64 {
    observables::backflow_dt(d, dt)
}

// @spec NC-GYM-QUGB-007
pub fn spiral_backflow(reference: &Path) -> Outcome {
    let refs = preflight(reference, &["g1-backflow-dk.csv"], &[], false)?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let slots = ordered_slots(13);
    config::archive(&sp_base(reference, "NC-GYM-QUGB-007", "base", 1, 0), &slots, 1).map_err(|e| vec![e])?;
    for (d, s) in slots.iter().enumerate() {
        config::validate_slot(s).map_err(|e| vec![format!("dimer {d}: {e:?}")])?;
    }
    let g = st.get(FRAME_ORDERED).map_err(|e| vec![e])?;
    let mut fails = Vec::new();
    let dk = &refs.curves["g1-backflow-dk.csv"];
    let mut extra = Vec::new();
    for r in 0..dk.rows.len() {
        match dk.num(r, "t_ps") {
            Ok(t) if (0.0..=5000.0).contains(&t) => extra.push(t),
            Ok(t) => fails.push(format!("{}: t = {t} ps outside 0–5000 ps", dk.source)),
            Err(e) => fails.push(e),
        }
    }
    let mut times: Vec<f64> = (0..=5000).map(|i| i as f64).chain(extra).collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    times.dedup();
    let d = backflow_trace_distances(&g, &times);
    let pair_of = |s: &str| BACKFLOW_PAIRS.iter().copied().find(|p| *p == s);
    for r in 0..dk.rows.len() {
        let point = (|| -> Result<(f64, usize, &'static str, f64), String> {
            let pair = dk.rows[r][dk.col("initial_pair")?].clone();
            Ok((dk.num(r, "t_ps")?, dk.num(r, "k")? as usize, pair_of(&pair).ok_or(format!("unknown pair {pair}"))?, dk.num(r, "d_k")?))
        })();
        match point {
            Ok((t, k, p, want)) if (2..=13).contains(&k) => {
                let got = d[&(k, p)][times.iter().position(|&x| x == t).unwrap()];
                if !curve_ok(got, want) {
                    fails.push(format!("D_{k}({t} ps) {p}: {got:.5}, published {want}"));
                }
            }
            Ok((_, k, _, _)) => fails.push(format!("{}: k = {k} out of range", dk.source)),
            Err(e) => fails.push(format!("{}: {e}", dk.source)),
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

// @spec NC-GYM-QUGB-008
pub fn ten_spiral_md_qy(reference: &Path) -> Outcome {
    let key = "NC-GYM-QUGB-008".to_string();
    let refs = preflight(reference, &["g2-scalars.csv"], std::slice::from_ref(&key), true)?;
    let want = scalar(&refs.curves, "md_10_spiral_qy")?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let got = mean_qy(reference, &mut st, &key, refs.seeds[&key], 10, Variant::Base).map_err(|e| vec![e])?;
    if (got - want).abs() > QY_TOL {
        return Err(vec![format!("10-spiral MD mean QY {got:.5}, published {want} (±{QY_TOL})")]);
    }
    Ok(())
}

// @spec NC-GYM-QUGB-009
pub fn qy_vs_spirals(reference: &Path) -> Outcome {
    let key = "NC-GYM-QUGB-009".to_string();
    let refs = preflight(reference, &["g2-fig1-qy-vs-s.csv"], std::slice::from_ref(&key), true)?;
    let c = &refs.curves["g2-fig1-qy-vs-s.csv"];
    let mut want = BTreeMap::new();
    for r in 0..c.rows.len() {
        let s = c.num(r, "s").map_err(|e| vec![e])? as usize;
        want.insert(s, c.num(r, "qy_md_mean").map_err(|e| vec![e])?);
    }
    let missing: Vec<String> = SPIRALS.iter().filter(|s| !want.contains_key(s)).map(|s| format!("g2-fig1-qy-vs-s.csv: no point at s = {s}")).collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let mut fails = Vec::new();
    for &s in &SPIRALS {
        let got = mean_qy(reference, &mut st, &key, refs.seeds[&key], s, Variant::Base).map_err(|e| vec![e])?;
        if (got - want[&s]).abs() > QY_TOL {
            fails.push(format!("s = {s}: mean QY {got:.5}, published {} (±{QY_TOL})", want[&s]));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

// @spec NC-GYM-QUGB-010
pub fn qy_vs_disorder(reference: &Path) -> Outcome {
    let keys: Vec<String> = DISORDER_W.iter().map(|w| format!("NC-GYM-QUGB-010/W={w}")).collect();
    let refs = preflight(reference, &["g2-fig3-qy-vs-s-w.csv"], &keys, true)?;
    let c = &refs.curves["g2-fig3-qy-vs-s-w.csv"];
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let mut fails = Vec::new();
    let mut cache: BTreeMap<(u32, usize), f64> = BTreeMap::new();
    for r in 0..c.rows.len() {
        let (w, s, want) = (|| -> Result<(u32, usize, f64), String> { Ok((c.num(r, "w_cm")? as u32, c.num(r, "s")? as usize, c.num(r, "qy_mean")?)) })().map_err(|e| vec![e])?;
        if !DISORDER_W.contains(&w) || !SPIRALS.contains(&s) {
            fails.push(format!("g2-fig3: point (W = {w}, s = {s}) is not a target point"));
            continue;
        }
        let key = format!("NC-GYM-QUGB-010/W={w}");
        let got = match cache.get(&(w, s)) {
            Some(&q) => q,
            None => {
                let q = mean_qy(reference, &mut st, "NC-GYM-QUGB-010", refs.seeds[&key], s, Variant::Disorder(w)).map_err(|e| vec![e])?;
                cache.insert((w, s), q);
                q
            }
        };
        if (got - want).abs() > QY_TOL {
            fails.push(format!("W = {w}, s = {s}: mean QY {got:.5}, published {want} (±{QY_TOL})"));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

// @spec NC-GYM-QUGB-011
pub fn trp3_removal(reference: &Path) -> Outcome {
    let key = "NC-GYM-QUGB-011".to_string();
    let refs = preflight(reference, &["g2-scalars.csv"], std::slice::from_ref(&key), true)?;
    let want = scalar(&refs.curves, "trp3_removed_dqy_percent")?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let got = mean_delta_qy(reference, &mut st, &key, refs.seeds[&key], Variant::Trp3Removed, &mut BTreeMap::new()).map_err(|e| vec![e])?;
    if (got - want).abs() > 0.5 {
        return Err(vec![format!("Trp3 removal ΔQY {got:+.3} %, published {want:+} % (±0.5 pp)")]);
    }
    Ok(())
}

// @spec NC-GYM-QUGB-018
pub fn added_trp(reference: &Path) -> Outcome {
    let key = "NC-GYM-QUGB-018".to_string();
    let refs = preflight(reference, &["g2-scalars.csv"], std::slice::from_ref(&key), true)?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let mut fails = Vec::new();
    let mut base = BTreeMap::new();
    for (f, target) in [(0.25, "addtrp_25_dqy_percent"), (1.0, "addtrp_100_dqy_percent")] {
        let want = scalar(&refs.curves, target)?;
        let got = mean_delta_qy(reference, &mut st, &key, refs.seeds[&key], Variant::AddTrp(f), &mut base).map_err(|e| vec![e])?;
        if (got - want).abs() > 1.0 {
            fails.push(format!("added Trp f = {f}: ΔQY {got:+.3} %, published {want:+} % (±1.0 pp)"));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

/// QY of the ordered 1JFF assembly of `s` spirals at `W = 0`, after archiving its
/// savepoint at `out/NC-GYM-QUGB-019/base/s<s>/r0/sp`.
// @spec NC-GYM-QUGB-019
pub fn ordered_qy(reference: &Path, s: usize) -> Result<f64, String> {
    let slots = ordered_slots(13 * s);
    config::archive(&sp_base(reference, "NC-GYM-QUGB-019", "base", s, 0), &slots, 1)?;
    let mut st = Structures::new(reference)?;
    qy_of(&mut st, &slots, 0.0)
}

// @spec NC-GYM-QUGB-019
pub fn ordered_reference_qy(reference: &Path) -> Outcome {
    let refs = preflight(reference, &["g2-scalars.csv"], &[], false)?;
    let mut fails = Vec::new();
    for (s, target) in [(10, "ordered_1jff_qy_s10"), (100, "ordered_1jff_qy_s100")] {
        let want = scalar(&refs.curves, target)?;
        let got = ordered_qy(reference, s).map_err(|e| vec![e])?;
        if (got - want).abs() > QY_TOL {
            fails.push(format!("ordered 1JFF s = {s}: QY {got:.5}, published {want} (±{QY_TOL})"));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

/// Spiral counts of the open → bulk convergence check (design §6.2).
pub const BULK_SPIRALS: [usize; 5] = [10, 20, 40, 100, 200];
/// The bulk tube of NC-GYM-QUGB-027: `p = 1`, `M = 10,000`.
pub const BULK_SCALE_SPIRALS: usize = 10_000;

/// `gym/quantum-bio/out`, next to the reference directory.
fn out_dir(reference: &Path) -> PathBuf {
    reference.parent().unwrap_or(Path::new(".")).join("out")
}

/// Spectrum of the bulk tube whose supercell of `p` spirals the `13·p` slots describe, repeated
/// `m` times, at disorder strength `w_cm`, on the CPU (design §8): the slots are validated
/// (NC-GYM-QUGB-014) and archived at `out/<spec>/<variant>/p<p>-M<M>/r<r>/sp` with
/// `epoch_id = r + 1` before any geometry is built, then placed once and replicated unchanged.
/// One bulk-tube run: the target it belongs to, its variant, supercell and realization (design §8).
#[derive(Clone, Copy, Debug)]
pub struct BulkRun<'a> {
    pub spec: &'a str,
    pub variant: &'a str,
    pub spirals: usize,
    pub copies: usize,
    pub realization: u64,
    pub w_cm: f64,
}

// @spec NC-GYM-QUGB-028
pub fn bulk_spectrum_cpu(reference: &Path, run: &BulkRun, slots: &[TubulinDimerState]) -> Result<model::Spectrum, String> {
    bulk_spectrum_by(reference, run, slots, true)
}

/// `bulk_spectrum_cpu` with every block reduced by the path its order selects (the GPU worker
/// for blocks of order 2,000 and above when one is named).
pub fn bulk_spectrum(reference: &Path, run: &BulkRun, slots: &[TubulinDimerState]) -> Result<model::Spectrum, String> {
    bulk_spectrum_by(reference, run, slots, false)
}

fn bulk_spectrum_by(reference: &Path, run: &BulkRun, slots: &[TubulinDimerState], cpu: bool) -> Result<model::Spectrum, String> {
    let (p, m, r) = (run.spirals, run.copies, run.realization);
    if slots.len() != 13 * p {
        return Err(format!("{} slots do not describe a supercell of {p} spirals", slots.len()));
    }
    for (d, s) in slots.iter().enumerate() {
        config::validate_slot(s).map_err(|e| format!("dimer {d}: invalid slot ({e:?})"))?;
    }
    config::archive(&config::bulk_base(&out_dir(reference), run.spec, run.variant, p, m, r), slots, r + 1)?;
    let mut st = Structures::new(reference)?;
    let (sites, offsets) = network(&mut st, slots, run.w_cm)?;
    let tube = crate::bulk::BulkTube::new(&sites, &offsets, p, m).map_err(|e| format!("bulk tube p = {p}, M = {m}: {e:?}"))?;
    Ok(if cpu { tube.spectrum_cpu() } else { tube.spectrum() })
}

/// `bulk_spectrum_cpu` of the ordered tube `(p, M)` at `W = 0` (`r = 0`, variant `base`).
fn ordered_bulk_spectrum_cpu(reference: &Path, spec: &str, p: usize, m: usize) -> Result<model::Spectrum, String> {
    bulk_spectrum_cpu(reference, &BulkRun { spec, variant: "base", spirals: p, copies: m, realization: 0, w_cm: 0.0 }, &ordered_slots(13 * p))
}

/// Open and bulk tubes at `W = 0` on the CPU for `s ∈ BULK_SPIRALS`: the QY gap must fall
/// strictly with `s` and stay below 0.002 at `s = 100` and `s = 200` (design §6.2).
// @spec NC-GYM-QUGB-026
pub fn open_bulk_convergence(reference: &Path) -> Outcome {
    preflight(reference, &[], &[], false)?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let mut gaps: Vec<(usize, f64)> = Vec::new();
    for &s in &BULK_SPIRALS {
        let t0 = std::time::Instant::now();
        let slots = ordered_slots(13 * s);
        config::archive(&sp_base(reference, "NC-GYM-QUGB-026", "base", s, 0), &slots, 1).map_err(|e| vec![e])?;
        let (sites, offsets) = network(&mut st, &slots, 0.0).map_err(|e| vec![e])?;
        let open_spec = model::spectrum_cpu_checked(&sites, &offsets).map_err(|e| vec![format!("open s = {s}: {e}")])?;
        let open = model::thermal_qy(&open_spec, model::T_KELVIN);
        let bulk_spec = ordered_bulk_spectrum_cpu(reference, "NC-GYM-QUGB-026", 1, s).map_err(|e| vec![e])?;
        let bulk = model::thermal_qy(&bulk_spec, model::T_KELVIN);
        eprintln!(
            "NC-GYM-QUGB-026 s = {s}: QY_open {open:.6} (η_SR {:.1}), QY_bulk {bulk:.6} (η_SR {:.1}), gap {:.3e}, wall {:.0} s",
            model::eta_sr(&open_spec),
            model::eta_sr(&bulk_spec),
            (bulk - open).abs(),
            t0.elapsed().as_secs_f64()
        );
        gaps.push((s, (bulk - open).abs()));
    }
    let mut fails = Vec::new();
    for w in gaps.windows(2) {
        if w[1].1 >= w[0].1 {
            fails.push(format!("|QY_bulk − QY_open| at s = {} ({:.3e}) is not below its value at s = {} ({:.3e})", w[1].0, w[1].1, w[0].0, w[0].1));
        }
    }
    for &(s, gap) in &gaps {
        if (s == 100 || s == 200) && gap >= QY_TOL {
            fails.push(format!("|QY_bulk − QY_open| at s = {s} is {gap:.3e}, not below {QY_TOL}"));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

/// The ordered bulk tube of 10,000 spirals on the CPU: `104·s` pooled eigenvalues whose
/// `Σ Γ_j` is `104·s·γ` within 10⁻⁶ relative; QY and `η_SR` are reported (design §6.2).
// @spec NC-GYM-QUGB-027
pub fn bulk_scale(reference: &Path) -> Outcome {
    preflight(reference, &[], &[], false)?;
    let s = BULK_SCALE_SPIRALS;
    let t0 = std::time::Instant::now();
    let spec = ordered_bulk_spectrum_cpu(reference, "NC-GYM-QUGB-027", 1, s).map_err(|e| vec![e])?;
    let n = 104 * s;
    let gamma = model::gamma_cm();
    let sum: f64 = spec.gammas_cm.iter().sum();
    let rel = sum / (n as f64 * gamma) - 1.0;
    eprintln!(
        "NC-GYM-QUGB-027 s = {s}: {} eigenvalues, QY_bulk {:.6}, η_SR {:.1}, Σ Γ_j/(N γ) − 1 = {rel:.2e}, wall {:.0} s",
        spec.energies_cm.len(),
        model::thermal_qy(&spec, model::T_KELVIN),
        model::eta_sr(&spec),
        t0.elapsed().as_secs_f64()
    );
    let mut fails = Vec::new();
    if spec.energies_cm.len() != n || spec.gammas_cm.len() != n {
        fails.push(format!("{} eigenvalues pooled, expected {n}", spec.energies_cm.len()));
    }
    if rel.abs() > 1e-6 {
        fails.push(format!("Σ Γ_j / (N γ) − 1 = {rel:e}, beyond 10⁻⁶"));
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}

/// Spiral count of the disordered bulk check (design §6.2): the largest configured assembly.
pub const BULK_DISORDER_SPIRALS: usize = 100;
/// Supercells `(p, M)` of the disordered bulk check, `p·M = BULK_DISORDER_SPIRALS`.
pub const BULK_DISORDER_CELLS: [(usize, usize); 4] = [(10, 10), (20, 5), (25, 4), (50, 2)];
/// Disorder strengths of the disordered bulk check, cm⁻¹.
pub const BULK_DISORDER_W: [u32; 4] = [100, 200, 500, 1000];

/// Slots of realization `r` of an `s`-spiral assembly on the ordered geometry with the
/// disorder seeds of design §5a (`frame_index = 0xFFFF_FFFF`).
fn ordered_disorder_slots(master: u64, r: u64, s: usize) -> Vec<TubulinDimerState> {
    (0..13 * s).map(|d| config::slot(FRAME_ORDERED, config::derive(master, r, d as u64).1)).collect()
}

/// Open against bulk tubes under static disorder at `s = 100` (design §6.2): for every `W`,
/// the mean QY over the realizations of the open assembly and of each supercell `(p, M)`,
/// the supercell of realization `r` being the first `p` spirals of that realization. The gap
/// at `p = 50` must be below 0.002; the whole table is reported.
// @spec NC-GYM-QUGB-031
pub fn bulk_disorder_convergence(reference: &Path) -> Outcome {
    let keys: Vec<String> = BULK_DISORDER_W.iter().map(|w| format!("NC-GYM-QUGB-031/W={w}")).collect();
    let refs = preflight(reference, &[], &keys, false)?;
    let mut st = Structures::new(reference).map_err(|e| vec![e])?;
    let s = BULK_DISORDER_SPIRALS;
    let mut fails = Vec::new();
    for (w, key) in BULK_DISORDER_W.iter().zip(&keys) {
        let master = refs.seeds[key];
        let variant = format!("W{w}");
        let mut open: Vec<f64> = Vec::new();
        let mut bulk: Vec<Vec<f64>> = vec![Vec::new(); BULK_DISORDER_CELLS.len()];
        for r in 0..REALIZATIONS {
            let t0 = std::time::Instant::now();
            let slots = ordered_disorder_slots(master, r, s);
            config::archive(&sp_base(reference, "NC-GYM-QUGB-031", &variant, s, r), &slots, r + 1).map_err(|e| vec![e])?;
            let (sites, offsets) = network(&mut st, &slots, *w as f64).map_err(|e| vec![e])?;
            let spec = model::spectrum_checked(&sites, &offsets).map_err(|e| vec![format!("open W = {w}, r = {r}: {e}")])?;
            open.push(model::thermal_qy(&spec, model::T_KELVIN));
            for (c, &(p, m)) in BULK_DISORDER_CELLS.iter().enumerate() {
                let run = BulkRun { spec: "NC-GYM-QUGB-031", variant: &variant, spirals: p, copies: m, realization: r, w_cm: *w as f64 };
                let spec = bulk_spectrum(reference, &run, &slots[..13 * p]).map_err(|e| vec![e])?;
                bulk[c].push(model::thermal_qy(&spec, model::T_KELVIN));
            }
            eprintln!(
                "NC-GYM-QUGB-031 W = {w} r = {r}: QY_open {:.5}, QY_bulk {}, wall {:.0} s",
                open[r as usize],
                bulk.iter().map(|b| format!("{:.5}", b[r as usize])).collect::<Vec<_>>().join(" "),
                t0.elapsed().as_secs_f64()
            );
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let sd = |v: &[f64]| {
            let m = mean(v);
            (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt()
        };
        let open_mean = mean(&open);
        let gaps: Vec<f64> = bulk.iter().map(|b| (mean(b) - open_mean).abs()).collect();
        eprintln!(
            "NC-GYM-QUGB-031 W = {w}: mean QY_open {open_mean:.5} (sd {:.5}); {}",
            sd(&open),
            BULK_DISORDER_CELLS.iter().zip(&bulk).zip(&gaps).map(|(((p, m), b), g)| format!("p = {p} M = {m}: mean {:.5} (sd {:.5}) gap {g:.2e}", mean(b), sd(b))).collect::<Vec<_>>().join("; ")
        );
        let last = gaps[BULK_DISORDER_CELLS.len() - 1];
        if last >= QY_TOL {
            fails.push(format!("W = {w}: |mean QY_bulk(p = 50) − mean QY_open| is {last:.3e}, not below {QY_TOL}"));
        }
    }
    if fails.is_empty() {
        Ok(())
    } else {
        Err(fails)
    }
}
