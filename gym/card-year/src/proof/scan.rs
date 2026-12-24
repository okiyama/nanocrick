// lane: proof-matrix
//! The source scan for what the house rules forbid (`proof-design.md` §11.1). This file spells the
//! forbidden identifiers and is exempt from the scan.

use std::path::Path;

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

/// Every identifier the scan rejects somewhere, `unsafe` aside. The first three are the clocks.
pub const IDENTIFIERS: [&str; 8] = ["SystemTime", "Instant", "UNIX_EPOCH", "HashMap", "HashSet", "RandomState", "f32", "f64"];

/// How many of [`IDENTIFIERS`], from the first, are clock identifiers.
pub const CLOCKS: usize = 3;

/// The planted sample of PROOF-246: every forbidden identifier, a floating-point literal and an `unsafe` block, one to a line.
pub const PLANTED: &str = "\
use std::time::SystemTime;
use std::time::Instant;
use std::time::UNIX_EPOCH;
use std::collections::HashMap;
use std::collections::HashSet;
use std::hash::RandomState;
fn a(x: f32) {}
fn b(x: f64) {}
const C: Ratio = 1.5;
fn d() { unsafe { e() } }
";

/// One `.rs` file. The path is relative to `gym/card-year`, with `/` between its parts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceFile {
    /// For example `src/proof/scan.rs` or `oracle/src/lib.rs`.
    pub path: String,
    /// Its text.
    pub text: String,
}

/// Scans the text of one source file. Line comments, documentation comments included, are not looked at.
/// Identifiers count wherever else they stand; a floating-point literal and `unsafe` count as tokens, so
/// not inside a string or a block comment.
pub fn scan(source: &str, exempt: Exempt) -> Vec<Forbidden> {
    let _ = (source, exempt);
    todo!()
}

/// The list of exemptions, by path: three files, every other path has none (§11.1).
pub fn exemption(path: &str) -> Exempt {
    let _ = path;
    todo!()
}

/// Every `.rs` file below `package`, the directory `gym/card-year`, in path order; `target` is not entered.
pub fn read_sources(package: &Path) -> Result<Vec<SourceFile>, String> {
    let _ = package;
    todo!()
}

/// The files the scan has to have read and that are not among `files`: the crate roots, the module roots of
/// the pipeline, `world` and `proof`, and every file a `mod` declaration of a file read names.
pub fn unread(files: &[SourceFile]) -> Vec<String> {
    let _ = files;
    todo!()
}

/// Requires each thing [`PLANTED`] holds to be found in `sample`; the error names what was missed.
pub fn self_test(sample: &str) -> Result<(), String> {
    let _ = sample;
    todo!()
}

/// The source scan: the self-test over `sample`, then the completeness of `files`, then every file under its
/// exemption. The error has one line for each find, `gym/card-year/<path>:<line>: <what>` and the rule.
pub fn check(sample: &str, files: &[SourceFile]) -> Result<(), String> {
    let _ = (sample, files);
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Exempt = Exempt { clocks: false, unsafe_code: false, all: false };

    fn package() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    fn whats(source: &str, exempt: Exempt) -> Vec<String> {
        scan(source, exempt).into_iter().map(|f| f.what).collect()
    }

    fn file(path: &str, text: &str) -> SourceFile {
        SourceFile { path: path.to_owned(), text: text.to_owned() }
    }

    /// The smallest set of files that is complete, with `text` in `path` as well.
    fn package_with(path: &str, text: &str) -> Vec<SourceFile> {
        let mut files: Vec<SourceFile> = ["wire", "ops", "settle", "run", "world", "proof"].iter().map(|m| file(&format!("src/{m}/mod.rs"), "")).collect();
        files.extend(["src/lib.rs", "src/main.rs", "oracle/src/lib.rs"].map(|p| file(p, "")));
        files.retain(|f| f.path != path);
        files.push(file(path, text));
        files
    }

    // The scan that guards every file of both packages.
    // @spec NC-GYM-CARD-PROOF-242, NC-GYM-CARD-PROOF-245
    #[test]
    fn no_source_file_of_either_package_holds_anything_the_house_rules_forbid() {
        let files = read_sources(package()).unwrap();
        if let Err(report) = check(PLANTED, &files) {
            panic!("the source scan failed:\n{report}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-246
    #[test]
    fn the_planted_sample_gives_up_every_identifier_a_float_literal_and_an_unsafe_block_at_their_lines() {
        let found: Vec<(usize, String)> = scan(PLANTED, NONE).into_iter().map(|f| (f.line, f.what)).collect();
        let mut expected: Vec<(usize, String)> = IDENTIFIERS.iter().enumerate().map(|(i, id)| (i + 1, id.to_string())).collect();
        expected.push((9, "1.5".to_owned()));
        expected.push((10, "unsafe".to_owned()));
        assert_eq!(found, expected);
        assert_eq!(self_test(PLANTED), Ok(()));
    }

    // @spec NC-GYM-CARD-PROOF-246
    #[test]
    fn a_sample_that_lacks_one_planted_thing_fails_the_scan_before_any_file_is_judged() {
        let lines: Vec<&str> = PLANTED.lines().collect();
        assert_eq!(lines.len(), IDENTIFIERS.len() + 2);
        for skip in 0..lines.len() {
            let sample: String = lines.iter().enumerate().filter(|(i, _)| *i != skip).map(|(_, l)| format!("{l}\n")).collect();
            // The file is dirty too: the report is about the sample alone, so the self-test came first.
            let error = check(&sample, &package_with("src/ops/edge.rs", "fn dirty(x: f64) {}")).unwrap_err();
            let missed = IDENTIFIERS.get(skip).copied().unwrap_or(if skip == IDENTIFIERS.len() { "floating-point" } else { "unsafe" });
            assert!(error.contains(missed), "{missed}: {error}");
            assert!(!error.contains("src/ops/edge.rs"), "{missed}: {error}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn a_find_is_reported_with_its_file_its_line_and_its_identifier() {
        for id in IDENTIFIERS {
            let error = check(PLANTED, &package_with("src/settle/settlement.rs", &format!("// one\n\nuse x::{id};\n"))).unwrap_err();
            assert!(error.contains("gym/card-year/src/settle/settlement.rs:3:") && error.contains(id), "{id}: {error}");
        }
        let two = check(PLANTED, &package_with("oracle/src/lib.rs", "fn a(x: f32) {}\nconst B: R = 2e3;\n")).unwrap_err();
        assert!(two.contains("gym/card-year/oracle/src/lib.rs:1:") && two.contains("f32"), "{two}");
        assert!(two.contains("gym/card-year/oracle/src/lib.rs:2:") && two.contains("2e3"), "every find is listed, not the first alone: {two}");
        assert_eq!(check(PLANTED, &package_with("src/ops/edge.rs", "fn clean() {}\n")), Ok(()));
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn line_comments_are_skipped_and_text_that_only_looks_like_one_is_not() {
        assert_eq!(whats("/// f64\n//! HashMap 1.5\n// unsafe Instant\nlet x = 1; // SystemTime\n", NONE), Vec::<String>::new());
        assert_eq!(whats("let u = \"https://host\"; let m: HashMap;", NONE), ["HashMap"]);
        assert_eq!(whats("let u = r#\"a \" // b\"#; let m: HashSet;", NONE), ["HashSet"]);
        assert_eq!(whats("let q = '\"'; let m: Instant; // f32", NONE), ["Instant"]);
        assert_eq!(whats("let q = \"\\\"//\"; let m: f64;", NONE), ["f64"]);
        assert_eq!(whats("/* a /* // */ */ let m: f32;", NONE), ["f32"]);
        assert_eq!(whats("fn f<'a>(x: &'a u8) {} // f64\nlet y: f64;", NONE), ["f64"]);
        assert_eq!(scan("let s = \"one\ntwo\";\n/* three\nfour */ let m: f64;", NONE), [Forbidden { line: 4, what: "f64".to_owned() }]);
    }

    // FORK PROOF-242: identifiers in strings and block comments count, since only line comments are excepted.
    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn an_identifier_in_a_string_or_a_block_comment_is_found_but_a_number_or_unsafe_there_is_no_code() {
        assert_eq!(whats("let s = \"HashMap\";", NONE), ["HashMap"]);
        assert_eq!(whats("/* SystemTime */", NONE), ["SystemTime"]);
        assert_eq!(whats("let s = \"section 5.1, unsafe\"; /* 2.5 unsafe */", NONE), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn an_identifier_is_matched_whole() {
        assert_eq!(whats("struct Instants; let my_f64 = MyHashMap; fn f32x() {} let unsafe_code = 1;", NONE), Vec::<String>::new());
        assert_eq!(whats("std::collections::HashMap::<u8, u8>::new()", NONE), ["HashMap"]);
        assert_eq!(whats("x as f64", NONE), ["f64"]);
        assert_eq!(whats("r#f32", NONE), ["f32"]);
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn every_form_of_a_floating_point_literal_is_found() {
        for literal in ["1.0", "0.5", "1_000.25", "1e5", "1E5", "2.5e-3", "1e+9", "1f64", "1_f32", "2.0f32", "3."] {
            assert_eq!(whats(&format!("let x = {literal};"), NONE), [literal], "{literal}");
        }
        assert_eq!(whats("f(1.)", NONE), ["1."]);
    }

    // @spec NC-GYM-CARD-PROOF-242
    #[test]
    fn integers_ranges_tuple_fields_and_methods_on_integers_are_no_floating_point_literals() {
        for text in ["1", "1_000u64", "0xE5", "0x1e5", "0xf32", "0xE+1", "0b101", "0o17", "0..5", "0..=5", "1..", "t.0", "t.0.1", "t.0 .1", "1.max(2)", "[0u8; 4]", "\"1.5\"", "'1'", "b'1'"] {
            assert_eq!(whats(&format!("let x = {text};"), NONE), Vec::<String>::new(), "{text}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-243
    #[test]
    fn the_file_of_the_module_measure_may_use_the_clocks_and_nothing_else_that_is_forbidden() {
        assert_eq!(exemption("src/proof/measure.rs"), Exempt { clocks: true, ..NONE });
        let mut expected: Vec<String> = IDENTIFIERS[CLOCKS..].iter().map(|s| s.to_string()).collect();
        expected.extend(["1.5".to_owned(), "unsafe".to_owned()]);
        assert_eq!(whats(PLANTED, exemption("src/proof/measure.rs")), expected);
    }

    // @spec NC-GYM-CARD-PROOF-243, NC-GYM-CARD-PROOF-244, NC-GYM-CARD-PROOF-245
    #[test]
    fn exactly_three_files_have_an_exemption_and_only_the_scanner_has_all_of_them() {
        assert_eq!(exemption("src/proof/scan.rs"), Exempt { all: true, ..NONE });
        assert_eq!(scan(PLANTED, exemption("src/proof/scan.rs")), []);
        assert_eq!(exemption("src/proof/probe.rs"), Exempt { unsafe_code: true, ..NONE });
        let files = read_sources(package()).unwrap();
        let exempt: Vec<&str> = files.iter().map(|f| f.path.as_str()).filter(|p| exemption(p) != NONE).collect();
        assert_eq!(exempt, ["src/proof/measure.rs", "src/proof/probe.rs", "src/proof/scan.rs"]);
        for elsewhere in ["src/world/measure.rs", "oracle/src/probe.rs", "tests/scan.rs", "oracle/src/proof/scan.rs", "src/proof/scan/mod.rs"] {
            assert_eq!(exemption(elsewhere), NONE, "{elsewhere}");
        }
    }

    // @spec NC-GYM-CARD-PROOF-245
    #[test]
    fn unsafe_code_is_accepted_in_the_probe_and_rejected_in_every_other_file() {
        let code = "fn f() { unsafe { g() } }\n";
        assert_eq!(check(PLANTED, &package_with("src/proof/probe.rs", code)), Ok(()));
        for path in ["src/proof/life.rs", "src/proof/measure.rs", "src/ops/edge.rs", "tests/ops.rs", "oracle/src/lib.rs"] {
            let error = check(PLANTED, &package_with(path, code)).unwrap_err();
            assert!(error.contains(&format!("gym/card-year/{path}:1:")) && error.contains("unsafe"), "{path}: {error}");
        }
        for form in ["unsafe fn f() {}", "unsafe impl Send for X {}", "unsafe extern \"C\" { fn kill(); }"] {
            assert_eq!(whats(form, NONE), ["unsafe"], "{form}");
        }
        assert_eq!(whats(PLANTED, Exempt { unsafe_code: true, ..NONE }).len(), IDENTIFIERS.len() + 1, "the probe may hold nothing else");
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn the_scan_reads_the_sources_and_the_tests_of_both_packages() {
        let files = read_sources(package()).unwrap();
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        for needed in ["src/main.rs", "src/lib.rs", "src/proof/scan.rs", "src/world/purchases.rs", "src/ops/edge.rs", "src/settle/settlement.rs", "src/run/start.rs", "src/wire/layout.rs", "tests/proof-matrix.rs", "oracle/src/lib.rs", "oracle/tests/intake.rs"] {
            assert!(paths.contains(&needed), "{needed} was not read: {paths:?}");
        }
        assert!(files.windows(2).all(|w| w[0].path < w[1].path));
        assert_eq!(unread(&files), Vec::<String>::new());
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn a_source_file_that_was_not_read_fails_the_scan_by_name() {
        let files = read_sources(package()).unwrap();
        let covered = ["src/main.rs", "src/lib.rs", "src/proof/", "src/world/", "src/ops/", "src/settle/", "src/run/", "src/wire/", "oracle/src/lib.rs"];
        let mut tried = 0;
        for missing in files.iter().filter(|f| covered.iter().any(|c| f.path.starts_with(c))) {
            let rest: Vec<SourceFile> = files.iter().filter(|f| f.path != missing.path).cloned().collect();
            assert!(unread(&rest).contains(&missing.path), "{}", missing.path);
            assert!(check(PLANTED, &rest).unwrap_err().contains(&missing.path), "{}", missing.path);
            tried += 1;
        }
        assert!(tried > 60, "{tried} files tried");
    }

    // @spec NC-GYM-CARD-PROOF-479
    #[test]
    fn a_directory_without_sources_fails_the_scan() {
        let error = check(PLANTED, &[]).unwrap_err();
        for needed in ["src/main.rs", "src/proof/mod.rs", "src/world/mod.rs", "src/run/mod.rs", "oracle/src/lib.rs"] {
            assert!(error.contains(needed), "{needed}: {error}");
        }
    }
}
