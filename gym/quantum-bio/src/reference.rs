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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefError {
    MissingHeader(&'static str),
    NotDigitized,
    Io(String),
    DigestMismatch(String),
}

/// Loads a reference CSV, failing on a missing header field or an undigitized template.
pub fn load_curve(_path: &Path) -> Result<Curve, RefError> {
    todo!("NC-GYM-QUGB-016")
}
/// Verifies every MD frame fixture against `provenance.toml`.
pub fn verify_md_frames(_dir: &Path) -> Result<usize, RefError> {
    todo!("NC-GYM-QUGB-016")
}
