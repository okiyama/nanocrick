use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// A digitized curve: its header fields and rows of named columns.
#[derive(Clone, Debug)]
pub struct Curve {
    pub source: String,
    pub tool: String,
    pub calibration: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Curve {
    /// Index of a named column.
    pub fn col(&self, name: &str) -> Result<usize, String> {
        self.columns.iter().position(|c| c == name).ok_or_else(|| format!("{}: no column {name}", self.source))
    }
    /// The numeric value of column `name` in row `r`.
    pub fn num(&self, r: usize, name: &str) -> Result<f64, String> {
        let c = self.col(name)?;
        self.rows[r][c].trim().parse().map_err(|e| format!("{}: row {r} column {name}: {e}", self.source))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefError {
    MissingHeader(&'static str),
    NotDigitized,
    Io(String),
    DigestMismatch(String),
}

/// Header fields every reference CSV carries, in the order they are checked.
const HEADER_FIELDS: [&str; 3] = ["source", "digitization-tool", "axis-calibration"];

/// Loads a reference CSV, failing on a missing header field or an undigitized template
/// (`digitization-tool: pending`, or no data rows).
// @spec NC-GYM-QUGB-016
pub fn load_curve(path: &Path) -> Result<Curve, RefError> {
    let text = std::fs::read_to_string(path).map_err(|e| RefError::Io(format!("{}: {e}", path.display())))?;
    let mut header: BTreeMap<String, String> = BTreeMap::new();
    let mut body = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix('#') {
            if let Some((k, v)) = h.split_once(':') {
                header.entry(k.trim().to_string()).or_insert_with(|| v.trim().to_string());
            }
        } else if !line.trim().is_empty() {
            body.push(line);
        }
    }
    let mut fields = Vec::new();
    for f in HEADER_FIELDS {
        match header.get(f) {
            Some(v) if !v.is_empty() => fields.push(v.clone()),
            _ => return Err(RefError::MissingHeader(f)),
        }
    }
    if fields[1] == "pending" {
        return Err(RefError::NotDigitized);
    }
    let split = |l: &str| l.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>();
    let Some((cols, rows)) = body.split_first() else {
        return Err(RefError::NotDigitized);
    };
    let columns = split(cols);
    let rows: Vec<Vec<String>> = rows.iter().map(|l| split(l)).collect();
    if rows.is_empty() {
        return Err(RefError::NotDigitized);
    }
    if let Some(r) = rows.iter().find(|r| r.len() != columns.len()) {
        return Err(RefError::Io(format!("{}: row {r:?} does not match columns {columns:?}", path.display())));
    }
    let [source, tool, calibration]: [String; 3] = fields.try_into().unwrap();
    Ok(Curve { source, tool, calibration, columns, rows })
}

/// Verifies every MD frame fixture against `provenance.toml`: a `protocol = "…"` line and
/// one `"frame-NNNN.csv" = "<sha256 hex>"` line per frame. Every frame `0000…3099` must be
/// listed and present, every `frame-*.csv` in `dir` must be listed, and each file's
/// SHA-256 must match. Returns the number of frames verified.
// @spec NC-GYM-QUGB-016
pub fn verify_md_frames(dir: &Path) -> Result<usize, RefError> {
    let prov = dir.join("provenance.toml");
    let text = std::fs::read_to_string(&prov).map_err(|e| RefError::Io(format!("{}: {e}", prov.display())))?;
    let mut protocol = false;
    let mut digests: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = crate::config::toml_pair(line) else {
            return Err(RefError::Io(format!("{}: bad line {line:?}", prov.display())));
        };
        if k == "protocol" {
            protocol = !v.is_empty();
        } else if k.starts_with("frame-") && k.ends_with(".csv") {
            digests.insert(k.to_string(), v.to_ascii_lowercase());
        }
    }
    if !protocol {
        return Err(RefError::Io(format!("{}: no generating protocol named", prov.display())));
    }
    for f in 0..crate::config::FRAME_COUNT {
        let name = format!("frame-{f:04}.csv");
        if !digests.contains_key(&name) {
            return Err(RefError::DigestMismatch(format!("{name}: not listed in {}", prov.display())));
        }
    }
    let entries = std::fs::read_dir(dir).map_err(|e| RefError::Io(format!("{}: {e}", dir.display())))?;
    for e in entries {
        let name = e.map_err(|e| RefError::Io(e.to_string()))?.file_name().to_string_lossy().into_owned();
        if name.starts_with("frame-") && name.ends_with(".csv") && !digests.contains_key(&name) {
            return Err(RefError::DigestMismatch(format!("{name}: not listed in {}", prov.display())));
        }
    }
    for (name, want) in &digests {
        let bytes = std::fs::read(dir.join(name)).map_err(|e| RefError::Io(format!("{name}: {e}")))?;
        let got: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        if &got != want {
            return Err(RefError::DigestMismatch(format!("{name}: sha256 {got} != {want}")));
        }
    }
    Ok(digests.len())
}

/// Requires `reference/1JFF.pdb` and `reference/seeds.toml` (design §9, NC-GYM-QUGB-016).
pub fn require_inputs(reference: &Path) -> Result<(), RefError> {
    for f in ["1JFF.pdb", "seeds.toml"] {
        if !reference.join(f).is_file() {
            return Err(RefError::Io(format!("{}: missing", reference.join(f).display())));
        }
    }
    Ok(())
}

/// Largest deviation of a tryptophan's CD1–NE1, NE1–CE2 or CE2–CD2 distance from 1JFF, in nm.
const INDOLE_BOND_TOL_NM: f64 = 0.015;
/// Largest angle between a frame's α → β centroid axis and 1JFF's, in degrees.
const AXIS_TOL_DEG: f64 = 15.0;

/// Checks every `frame-*.csv` in `dir` against the ordered 1JFF geometry: each tryptophan's
/// indole bonds CD1–NE1, NE1–CE2 and CE2–CD2 within 0.15 Å of 1JFF's, and the α → β centroid
/// axis within 15° of 1JFF's. Returns the number of frames checked.
// @spec NC-GYM-QUGB-021
pub fn check_md_frames(dir: &Path, ordered: &crate::geometry::DimerGeometry) -> Result<usize, RefError> {
    use crate::v3;
    // Atom order in `DimerGeometry::trp` is CD1, CD2, CE2, NE1.
    const BONDS: [(usize, usize, &str); 3] = [(0, 3, "CD1-NE1"), (3, 2, "NE1-CE2"), (2, 1, "CE2-CD2")];
    let dist = |a: crate::Vec3, b: crate::Vec3| v3::norm(v3::sub(a, b));
    let axis = |g: &crate::geometry::DimerGeometry| v3::unit(v3::sub(g.beta_centroid, g.alpha_centroid));
    let ref_axis = axis(ordered);
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| RefError::Io(format!("{}: {e}", dir.display())))?
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.starts_with("frame-") && n.ends_with(".csv"))
        .collect();
    names.sort();
    for name in &names {
        let g = crate::geometry::read_frame_fixture(&dir.join(name)).map_err(RefError::Io)?;
        for (k, (atoms, ref_atoms)) in g.trp.iter().zip(&ordered.trp).enumerate() {
            for &(a, b, label) in &BONDS {
                let d = dist(atoms[a], atoms[b]) - dist(ref_atoms[a], ref_atoms[b]);
                if d.abs() > INDOLE_BOND_TOL_NM {
                    return Err(RefError::Io(format!("{name}: Trp{} {label} differs from 1JFF by {:.3} Å", k + 1, d * 10.0)));
                }
            }
        }
        let cos = v3::dot(axis(&g), ref_axis).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        if deg > AXIS_TOL_DEG {
            return Err(RefError::Io(format!("{name}: α → β axis is {deg:.1}° from 1JFF's")));
        }
    }
    Ok(names.len())
}
