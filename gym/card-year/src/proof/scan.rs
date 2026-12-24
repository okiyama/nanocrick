// lane: proof-matrix
//! The source scan for what the house rules forbid (`proof-design.md` §11.1). This file spells the
//! forbidden identifiers and is exempt from the scan.

/// One find.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forbidden {
    /// The line, from 1.
    pub line: usize,
    /// The identifier or literal.
    pub what: String,
}

/// What a file is exempt from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exempt {
    /// The clock identifiers: `measure`.
    pub clocks: bool,
    /// `unsafe`: `probe`.
    pub unsafe_code: bool,
    /// Everything: the scanner.
    pub all: bool,
}

/// Scans the text of one source file.
pub fn scan(source: &str, exempt: Exempt) -> Vec<Forbidden> {
    let _ = (source, exempt);
    todo!()
}
