use crate::v3::{self, Rot};
use crate::Vec3;
use std::path::Path;

/// Trp1–Trp8 of PDB 1JFF as (chain, residue number) (design §3).
pub const TRP_RESIDUES: [(char, i32); 8] = [('A', 21), ('A', 346), ('A', 388), ('A', 407), ('B', 21), ('B', 103), ('B', 346), ('B', 407)];
/// Indole atoms in `DimerGeometry::trp` order.
pub const TRP_ATOMS: [&str; 4] = ["CD1", "CD2", "CE2", "NE1"];
/// Rotation of the ¹Lₐ dipole from the CD2–CE2-midpoint → CD1 axis toward NE1 (design §3).
pub const DIPOLE_ANGLE_DEG: f64 = 46.2;
/// Label of the added proxy tryptophan (design §5a).
pub const ADDED_TRP_LABEL: u8 = 9;

/// The geometry of one dimer that the site model needs: atoms CD1, CD2, CE2, NE1 of
/// Trp1–Trp8 (in that atom order) and the α and β chain centroids, all in nm.
#[derive(Clone, Debug, PartialEq)]
pub struct DimerGeometry {
    pub trp: [[Vec3; 4]; 8],
    pub alpha_centroid: Vec3,
    pub beta_centroid: Vec3,
}

fn field(line: &str, a: usize, b: usize) -> &str {
    line.get(a..b.min(line.len())).unwrap_or("").trim()
}

/// Reads a PDB file (Å) into a `DimerGeometry` (nm), using the design §4 centroid rule:
/// `ATOM` records of chain A (α) or B (β), no hydrogens, altloc blank or `A`; `HETATM`
/// groups and water are excluded. Only the first model is read.
// @spec NC-GYM-QUGB-001
pub fn read_pdb(path: &Path) -> Result<DimerGeometry, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut trp: [[Option<Vec3>; 4]; 8] = [[None; 4]; 8];
    let mut sums = [[0.0f64; 3]; 2];
    let mut counts = [0usize; 2];
    for line in text.lines() {
        if line.starts_with("ENDMDL") {
            break;
        }
        if !line.starts_with("ATOM  ") {
            continue;
        }
        let name = field(line, 12, 16);
        let alt = line.as_bytes().get(16).copied().unwrap_or(b' ');
        if alt != b' ' && alt != b'A' {
            continue;
        }
        let res_name = field(line, 17, 20);
        if res_name == "HOH" || res_name == "WAT" {
            continue;
        }
        let element = field(line, 76, 78);
        let is_h = if element.is_empty() { name.trim_start_matches(|c: char| c.is_ascii_digit()).starts_with('H') } else { element.eq_ignore_ascii_case("H") || element.eq_ignore_ascii_case("D") };
        if is_h {
            continue;
        }
        let chain = line.as_bytes().get(21).copied().unwrap_or(b' ') as char;
        let ci = match chain {
            'A' => 0,
            'B' => 1,
            _ => continue,
        };
        let parse = |a: usize, b: usize| field(line, a, b).parse::<f64>().map_err(|e| format!("{}: bad coordinate in {line:?}: {e}", path.display()));
        let pos = [parse(30, 38)? / 10.0, parse(38, 46)? / 10.0, parse(46, 54)? / 10.0];
        let seq: i32 = field(line, 22, 26).parse().map_err(|e| format!("{}: bad residue number in {line:?}: {e}", path.display()))?;
        for c in 0..3 {
            sums[ci][c] += pos[c];
        }
        counts[ci] += 1;
        if res_name == "TRP" {
            if let Some(k) = TRP_RESIDUES.iter().position(|&(ch, r)| ch == chain && r == seq) {
                if let Some(a) = TRP_ATOMS.iter().position(|&x| x == name) {
                    if trp[k][a].is_none() {
                        trp[k][a] = Some(pos);
                    }
                }
            }
        }
    }
    if counts[0] == 0 || counts[1] == 0 {
        return Err(format!("{}: chain A or B has no protein heavy atoms", path.display()));
    }
    let mut out = [[[0.0; 3]; 4]; 8];
    for k in 0..8 {
        for a in 0..4 {
            out[k][a] = trp[k][a].ok_or_else(|| format!("{}: Trp{} ({}{}) atom {} missing", path.display(), k + 1, TRP_RESIDUES[k].0, TRP_RESIDUES[k].1, TRP_ATOMS[a]))?;
        }
    }
    let cen = |i: usize| v3::scale(sums[i], 1.0 / counts[i] as f64);
    Ok(DimerGeometry { trp: out, alpha_centroid: cen(0), beta_centroid: cen(1) })
}

/// Reads one MD frame fixture (`reference/md-frames/frame-NNNN.csv`): the header line
/// `# frame: NNNN`, 32 rows `trp,atom,x_A,y_A,z_A` and 2 rows `centroid,alpha|beta,x_A,y_A,z_A`
/// (Å, converted to nm).
// @spec NC-GYM-QUGB-016
pub fn read_frame_fixture(path: &Path) -> Result<DimerGeometry, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    match lines.next() {
        Some(h) if h.trim_start().starts_with("# frame:") => {}
        _ => return Err(format!("{}: missing `# frame:` header", path.display())),
    }
    let mut trp: [[Option<Vec3>; 4]; 8] = [[None; 4]; 8];
    let (mut alpha, mut beta) = (None, None);
    for l in lines {
        if l.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = l.split(',').map(str::trim).collect();
        if f.len() != 5 {
            return Err(format!("{}: bad row {l:?}", path.display()));
        }
        let xyz = |i: usize| f[i].parse::<f64>().map(|v| v / 10.0).map_err(|e| format!("{}: bad coordinate in {l:?}: {e}", path.display()));
        let p = [xyz(2)?, xyz(3)?, xyz(4)?];
        if f[0] == "centroid" {
            match f[1] {
                "alpha" => alpha = Some(p),
                "beta" => beta = Some(p),
                _ => return Err(format!("{}: bad centroid row {l:?}", path.display())),
            }
            continue;
        }
        let k: usize = f[0].parse().map_err(|_| format!("{}: bad trp index in {l:?}", path.display()))?;
        let a = TRP_ATOMS.iter().position(|&x| x == f[1]).ok_or_else(|| format!("{}: bad atom in {l:?}", path.display()))?;
        if !(1..=8).contains(&k) || trp[k - 1][a].is_some() {
            return Err(format!("{}: bad or duplicate row {l:?}", path.display()));
        }
        trp[k - 1][a] = Some(p);
    }
    let mut out = [[[0.0; 3]; 4]; 8];
    for k in 0..8 {
        for a in 0..4 {
            out[k][a] = trp[k][a].ok_or_else(|| format!("{}: Trp{} {} missing", path.display(), k + 1, TRP_ATOMS[a]))?;
        }
    }
    Ok(DimerGeometry {
        trp: out,
        alpha_centroid: alpha.ok_or_else(|| format!("{}: alpha centroid missing", path.display()))?,
        beta_centroid: beta.ok_or_else(|| format!("{}: beta centroid missing", path.display()))?,
    })
}

/// One chromophore site: Trp label 1–8, or 9 for the added proxy tryptophan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub label: u8,
    pub dimer: usize,
    pub pos_nm: Vec3,
    pub dipole: Vec3,
}

/// The ¹Lₐ unit dipole of one indole from atoms CD1, CD2, CE2, NE1 (design §3).
fn trp_dipole(atoms: &[Vec3; 4]) -> Vec3 {
    let [cd1, cd2, ce2, ne1] = *atoms;
    let m = v3::mid(cd2, ce2);
    let u0 = v3::unit(v3::sub(cd1, m));
    let mut n = v3::unit(v3::cross(v3::sub(ce2, cd2), v3::sub(cd1, cd2)));
    let w = v3::sub(ne1, m);
    let w_perp = v3::sub(w, v3::scale(u0, v3::dot(w, u0)));
    if v3::dot(v3::cross(n, u0), w_perp) <= 0.0 {
        n = v3::scale(n, -1.0);
    }
    let u = v3::unit(v3::sub(u0, v3::scale(n, v3::dot(u0, n))));
    v3::apply(&v3::axis_angle(n, DIPOLE_ANGLE_DEG.to_radians()), u)
}

/// The 8 sites of one dimer, in its own (source) frame.
// @spec NC-GYM-QUGB-001
pub fn dimer_sites(g: &DimerGeometry) -> [Site; 8] {
    std::array::from_fn(|k| Site { label: k as u8 + 1, dimer: 0, pos_nm: v3::mid(g.trp[k][1], g.trp[k][2]), dipole: trp_dipole(&g.trp[k]) })
}

/// Per-dimer perturbation of an assembly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Perturbation {
    pub trp3_removed: bool,
    pub added_trp: bool,
}

/// An assembled network: all sites, plus each dimer's placed centroid.
#[derive(Clone, Debug)]
pub struct Assembly {
    pub sites: Vec<Site>,
    pub dimer_centroids: Vec<Vec3>,
}

/// A rigid motion `x ↦ R x + t`.
#[derive(Clone, Copy)]
struct Rigid {
    r: Rot,
    t: Vec3,
}

impl Rigid {
    fn rot(r: Rot) -> Rigid {
        Rigid { r, t: [0.0; 3] }
    }
    fn shift(t: Vec3) -> Rigid {
        Rigid { r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t }
    }
    /// Rotation about an axis through `pivot`.
    fn rot_about(r: Rot, pivot: Vec3) -> Rigid {
        Rigid { r, t: v3::sub(pivot, v3::apply(&r, pivot)) }
    }
    fn point(&self, x: Vec3) -> Vec3 {
        v3::add(v3::apply(&self.r, x), self.t)
    }
    fn dir(&self, x: Vec3) -> Vec3 {
        v3::apply(&self.r, x)
    }
    /// `self` after `first`.
    fn after(&self, first: &Rigid) -> Rigid {
        let r = std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| self.r[i][k] * first.r[k][j]).sum()));
        Rigid { r, t: self.point(first.t) }
    }
}

/// Offset of the added proxy tryptophan from the α-chain centroid, aligned frame (design §5a).
pub const ADDED_TRP_OFFSET_NM: Vec3 = [1.5, -2.0, 1.0];

/// Places `13·s` dimers (`dimers[d]` with `d = 13·j + (m − 1)`) by the design §4
/// procedure, applying `perturb[d]`.
// @spec NC-GYM-QUGB-002
pub fn assemble(dimers: &[DimerGeometry], perturb: &[Perturbation], spirals: usize) -> Assembly {
    let present: Vec<[bool; 8]> = perturb.iter().map(|p| std::array::from_fn(|k| !(k == 2 && p.trp3_removed))).collect();
    let added: Vec<bool> = perturb.iter().map(|p| p.added_trp).collect();
    assemble_sites(dimers, &present, &added, spirals)
}

/// `assemble` with an arbitrary per-dimer set of present Trp sites (profile-4 `site_present`).
pub fn assemble_sites(dimers: &[DimerGeometry], present: &[[bool; 8]], added: &[bool], spirals: usize) -> Assembly {
    let n_dimers = 13 * spirals;
    assert!(dimers.len() == n_dimers && present.len() == n_dimers && added.len() == n_dimers, "assembly of {spirals} spirals needs {n_dimers} dimers");
    let x_axis = [1.0, 0.0, 0.0];
    let mut sites = Vec::new();
    let mut centroids = Vec::with_capacity(n_dimers);
    for (d, g) in dimers.iter().enumerate() {
        let (j, m) = (d / 13, d % 13 + 1);
        // Aligned frame: centroid at the origin, α→β centroid axis on +x.
        let c = v3::mid(g.alpha_centroid, g.beta_centroid);
        let r0 = v3::shortest_arc(v3::unit(v3::sub(g.beta_centroid, g.alpha_centroid)), x_axis);
        let aligned = Rigid::rot(r0).after(&Rigid::shift(v3::scale(c, -1.0)));
        // 1. −55.38° about +x through the dimer centroid (the origin).
        let s1 = Rigid::rot(v3::axis_angle(x_axis, (-55.38f64).to_radians())).after(&aligned);
        // 2. 11.7° about β-Trp346 (Trp7) CD2 → CE2, pivoting on CD2, taken after step 1.
        let (cd2, ce2) = (s1.point(g.trp[6][1]), s1.point(g.trp[6][2]));
        let s2 = Rigid::rot_about(v3::axis_angle(v3::unit(v3::sub(ce2, cd2)), 11.7f64.to_radians()), cd2);
        // 3. Translate to the microtubule radius.
        let s3 = Rigid::shift([0.0, 11.2, 0.3]);
        // 4. Helical step within the spiral; 5. spiral offset.
        let k = (m - 1) as f64;
        let s4 = Rigid::shift([0.9 * k, 0.0, 0.0]).after(&Rigid::rot(v3::axis_angle(x_axis, (-27.69 * k).to_radians())));
        let s5 = Rigid::shift([8.0 * j as f64, 0.0, 0.0]);
        let place = s5.after(&s4).after(&s3).after(&s2); // from the step-1 frame
        let total = place.after(&s1);
        for (k, s) in dimer_sites(g).iter().enumerate() {
            if present[d][k] {
                sites.push(Site { label: s.label, dimer: d, pos_nm: total.point(s.pos_nm), dipole: total.dir(s.dipole) });
            }
        }
        if added[d] {
            let p_aligned = v3::add(aligned.point(g.alpha_centroid), ADDED_TRP_OFFSET_NM);
            let from_aligned = place.after(&Rigid::rot(v3::axis_angle(x_axis, (-55.38f64).to_radians())));
            sites.push(Site { label: ADDED_TRP_LABEL, dimer: d, pos_nm: from_aligned.point(p_aligned), dipole: from_aligned.dir(x_axis) });
        }
        centroids.push(total.point(c));
    }
    Assembly { sites, dimer_centroids: centroids }
}
