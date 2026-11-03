//! Layout conformance driver (conformance-design §2.1): runs the six layout dumpers over
//! `fields.txt` and compares every listing with the C11 listing.
use std::path::{Path, PathBuf};
use std::process::Command;

/// Exit status of a dumper that cannot run (`toolchain missing:` / `binding missing:`).
pub const EX_UNAVAILABLE: i32 = 69;

/// One `fields.txt` line: `<record> <field> <c-type> <c-expr>`.
#[derive(Clone, Debug)]
pub struct FieldRow {
    pub record: String,
    pub field: String,
    pub c_type: String,
    pub c_expr: String,
}

pub fn parse_fields(text: &str) -> Result<Vec<FieldRow>, String> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [r, f, t, e] => Ok(FieldRow { record: r.into(), field: f.into(), c_type: t.into(), c_expr: e.into() }),
            _ => Err(format!("fields.txt: malformed line {l:?}")),
        })
        .collect()
}

/// C11 program printing `<record> <field> <offset> <size>` for every row, in order
/// (grammar of conformance-design §2: member path, `member+offsetof(T,f)`, `member+N:W`, `@SIZE`).
pub fn c_dumper_source(rows: &[FieldRow]) -> String {
    let mut body = String::new();
    for r in rows {
        let (ty, expr) = (&r.c_type, &r.c_expr);
        let (off, size) = if expr == "@SIZE" {
            ("0".to_string(), format!("sizeof({ty})"))
        } else if let Some((member, rest)) = expr.split_once("+offsetof(") {
            let (inner_ty, inner_f) = rest.trim_end_matches(')').split_once(',').expect("offsetof(T,f)");
            (format!("offsetof({ty},{member})+offsetof({inner_ty},{inner_f})"), format!("sizeof((({inner_ty}*)0)->{inner_f})"))
        } else if let Some((member, range)) = expr.split_once('+') {
            let (n, w) = range.split_once(':').expect("+N:W");
            (format!("offsetof({ty},{member})+{n}"), w.to_string())
        } else {
            (format!("offsetof({ty},{expr})"), format!("sizeof((({ty}*)0)->{expr})"))
        };
        body.push_str(&format!("    printf(\"{} {} %zu %zu\\n\", (size_t)({off}), (size_t)({size}));\n", r.record, r.field));
    }
    format!("#include <stdio.h>\n#include <stddef.h>\n#include \"nanocrick_abi.h\"\nint main(void) {{\n{body}    return 0;\n}}\n")
}

/// The Rust listing: `nc_abi::layout_listing()`, which must hold exactly the `fields.txt` rows in
/// `fields.txt` order.
pub fn rust_listing(rows: &[FieldRow]) -> Result<String, String> {
    let table = nc_abi::layout_listing();
    let mut out = String::new();
    for r in rows {
        let (_, _, off, size) = table
            .iter()
            .find(|(rec, f, _, _)| *rec == r.record && *f == r.field)
            .ok_or_else(|| format!("nc-abi has no row for {} {}", r.record, r.field))?;
        out.push_str(&format!("{} {} {off} {size}\n", r.record, r.field));
    }
    if table.len() != rows.len() {
        return Err(format!("nc-abi lists {} rows, fields.txt {}", table.len(), rows.len()));
    }
    if let Some((i, ((rec, f, _, _), r))) = table.iter().zip(rows).enumerate().find(|(_, ((rec, f, _, _), r))| *rec != r.record || *f != r.field) {
        return Err(format!("nc-abi rows are not in fields.txt order: row {} is {rec} {f}, fields.txt row {} is {} {}", i + 1, i + 1, r.record, r.field));
    }
    Ok(out)
}

/// What one dumper produced.
#[derive(Debug)]
pub enum Outcome {
    Listing(String),
    /// Exit 69: the dumper's `toolchain missing:` / `binding missing:` line.
    Unavailable(String),
    Failed(String),
}

fn tool_runs(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).output().map(|o| o.status.success()).unwrap_or(false)
}

/// Generates, compiles (`cc -std=c11 -Wall -Wextra -Wpadded`) and runs the C11 dumper.
pub fn c11_listing(rows: &[FieldRow], abi_dir: &Path, work: &Path) -> Outcome {
    if !tool_runs("cc", &["--version"]) {
        return Outcome::Unavailable("toolchain missing: cc".into());
    }
    let src = work.join("c11-dumper.c");
    let exe = work.join("c11-dumper");
    if let Err(e) = std::fs::write(&src, c_dumper_source(rows)) {
        return Outcome::Failed(format!("write {}: {e}", src.display()));
    }
    let cc = Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Wpadded", "-o"])
        .arg(&exe)
        .arg(format!("-I{}", abi_dir.display()))
        .arg(&src)
        .output();
    match cc {
        Ok(o) if o.status.success() && o.stderr.is_empty() => {}
        Ok(o) => return Outcome::Failed(format!("cc: {}", String::from_utf8_lossy(&o.stderr).trim())),
        Err(e) => return Outcome::Failed(format!("cc: {e}")),
    }
    run_dumper(Command::new(&exe))
}

/// Runs an external dumper and classifies its exit (0 listing, 69 unavailable, else failed).
pub fn run_dumper(mut cmd: Command) -> Outcome {
    match cmd.output() {
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            match o.status.code() {
                Some(0) => Outcome::Listing(String::from_utf8_lossy(&o.stdout).into_owned()),
                Some(EX_UNAVAILABLE) => Outcome::Unavailable(err.lines().last().unwrap_or("unavailable").to_string()),
                c => Outcome::Failed(format!("exit {c:?}: {err}")),
            }
        }
        Err(e) => Outcome::Failed(format!("spawn: {e}")),
    }
}

/// `None` when `other` equals `reference` line for line, else the first difference.
pub fn first_difference(reference: &str, other: &str) -> Option<String> {
    let (a, b): (Vec<&str>, Vec<&str>) = (reference.lines().collect(), other.lines().collect());
    for i in 0..a.len().max(b.len()) {
        match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) if x == y => {}
            (Some(x), Some(y)) => return Some(format!("line {}: want {x:?}, got {y:?}", i + 1)),
            (Some(x), None) => return Some(format!("line {}: missing {x:?}", i + 1)),
            (None, Some(y)) => return Some(format!("line {}: extra {y:?}", i + 1)),
            (None, None) => unreachable!(),
        }
    }
    None
}

/// The driver's result: one status line per dumper, a summary, and the exit code.
pub struct Report {
    pub lines: Vec<String>,
    pub exit: i32,
}

/// Paths the driver works with.
pub struct Paths {
    pub fields: PathBuf,
    pub abi_dir: PathBuf,
    pub dumpers: PathBuf,
    pub out: PathBuf,
}

impl Paths {
    /// Defaults relative to this crate (`libraries/conformance/layout/`).
    pub fn from_crate(out: Option<PathBuf>) -> Paths {
        let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        Paths {
            fields: here.join("fields.txt"),
            abi_dir: here.join("../../abi"),
            dumpers: here.join("dumpers"),
            out: out.unwrap_or_else(|| here.join("target/listings")),
        }
    }
}

/// Runs every dumper, writes `<out>/<dumper>.txt`, compares each listing with `c11`.
/// Exit 0: all six ran and agree; 1: a difference or a failed dumper; 2: incomplete.
// @spec NC-LIB-CONF-001, NC-LIB-ABI-009
pub fn drive(p: &Paths, extra: &[(String, PathBuf)]) -> Report {
    let mut lines = Vec::new();
    let fail = |lines: &mut Vec<String>, msg: String| Report { lines: { lines.push(msg); std::mem::take(lines) }, exit: 1 };
    let text = match std::fs::read_to_string(&p.fields) {
        Ok(t) => t,
        Err(e) => return fail(&mut lines, format!("FAIL: read {}: {e}", p.fields.display())),
    };
    let rows = match parse_fields(&text) {
        Ok(r) => r,
        Err(e) => return fail(&mut lines, format!("FAIL: {e}")),
    };
    if let Err(e) = std::fs::create_dir_all(&p.out) {
        return fail(&mut lines, format!("FAIL: mkdir {}: {e}", p.out.display()));
    }
    let script = |name: &str, args: &[&str]| {
        let mut c = Command::new("/bin/sh");
        c.arg(p.dumpers.join(name)).args(args).arg(&p.fields);
        run_dumper(c)
    };
    let mut outcomes: Vec<(String, Outcome)> = vec![
        ("c11".into(), c11_listing(&rows, &p.abi_dir, &p.out)),
        ("cobol-fixed".into(), script("cobol.sh", &["fixed"])),
        ("cobol-free".into(), script("cobol.sh", &["free"])),
        ("rust".into(), rust_listing(&rows).map_or_else(Outcome::Failed, Outcome::Listing)),
        ("go".into(), script("go.sh", &[])),
        ("elixir".into(), script("elixir.sh", &[])),
    ];
    for (name, path) in extra {
        let o = std::fs::read_to_string(path).map_or_else(|e| Outcome::Failed(format!("read {}: {e}", path.display())), Outcome::Listing);
        outcomes.push((name.clone(), o));
    }
    let reference = match &outcomes[0].1 {
        Outcome::Listing(l) if l.lines().count() == rows.len() => Some(l.clone()),
        _ => None,
    };
    let (mut identical, mut differs, mut failed, mut unavailable) = (0, 0, 0, Vec::new());
    for (name, o) in &outcomes {
        if let Outcome::Listing(l) = o {
            let _ = std::fs::write(p.out.join(format!("{name}.txt")), l);
        }
        let status = match (o, &reference) {
            (Outcome::Listing(_), _) if name == "c11" && reference.is_some() => {
                identical += 1;
                format!("reference ({} lines)", rows.len())
            }
            (Outcome::Listing(l), Some(r)) => match first_difference(r, l) {
                None => {
                    identical += 1;
                    "identical".to_string()
                }
                Some(d) => {
                    differs += 1;
                    format!("DIFFERS {d}")
                }
            },
            (Outcome::Listing(_), None) if matches!(outcomes[0].1, Outcome::Unavailable(_)) => "not compared (no c11 reference)".to_string(),
            (Outcome::Listing(_), None) => {
                failed += 1;
                "FAILED no reference listing to compare with".to_string()
            }
            (Outcome::Unavailable(why), _) => {
                unavailable.push(format!("{name} ({why})"));
                why.clone()
            }
            (Outcome::Failed(why), _) => {
                failed += 1;
                format!("FAILED {why}")
            }
        };
        lines.push(format!("{name} {status}"));
    }
    let total = outcomes.len();
    let (verdict, exit) = if differs + failed > 0 {
        ("FAIL", 1)
    } else if !unavailable.is_empty() {
        ("INCOMPLETE", 2)
    } else {
        ("PASS", 0)
    };
    lines.push(format!(
        "{verdict}: {identical} of {total} listings identical, {differs} differ, {failed} failed, {} unavailable{}",
        unavailable.len(),
        if unavailable.is_empty() { String::new() } else { format!(": {}", unavailable.join(", ")) }
    ));
    Report { lines, exit }
}
