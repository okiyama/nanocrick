//! `nc-ingest` (`ingress-design.md` §8): `transcode` and `emit`.
use crate::egress::{ClaimTicketEgress, EmitStats};
use crate::engine::{IngestStats, IngressConfig};
use crate::error::{io_err, nc_err};
use crate::jsonl::{JsonlInput, JsonlSource};
use crate::mapping::Mapping;
use crate::parquet::ParquetSource;
use nc_abi::{bytemuck, status, WireRecord};
use nc_core::pipeline::Source;
use nc_core::NcError;
use std::ffi::OsString;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn usage(detail: impl Into<String>) -> NcError {
    nc_err("NC-E-USAGE", detail)
}

/// Parses `--flag value` pairs: an unknown flag, a missing value, a positional argument or a
/// flag given twice is a usage error.
fn parse_flags(args: &[String], allowed: &[&str]) -> Result<Vec<(String, String)>, NcError> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let Some(name) = a.strip_prefix("--").filter(|n| allowed.contains(n)) else {
            return Err(usage(format!("unknown argument {a:?}")));
        };
        if out.iter().any(|(k, _)| k == name) {
            return Err(usage(format!("--{name} given twice")));
        }
        let Some(v) = it.next() else {
            return Err(usage(format!("--{name} needs a value")));
        };
        out.push((name.to_string(), v.clone()));
    }
    Ok(out)
}

fn get<'a>(flags: &'a [(String, String)], name: &str) -> Option<&'a str> {
    flags.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

fn required<'a>(flags: &'a [(String, String)], name: &str) -> Result<&'a str, NcError> {
    get(flags, name).ok_or_else(|| usage(format!("--{name} is required")))
}

fn positive(flags: &[(String, String)], name: &str) -> Result<Option<u64>, NcError> {
    match get(flags, name) {
        None => Ok(None),
        Some(v) => match v.parse::<u64>() {
            Ok(n) if n >= 1 && v.bytes().all(|b| b.is_ascii_digit()) => Ok(Some(n)),
            _ => Err(usage(format!("--{name} {v:?} is not an integer >= 1"))),
        },
    }
}

fn tmp_of(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".tmp");
    PathBuf::from(s)
}

fn parent_of(p: &Path) -> &Path {
    match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    }
}

fn check_parents(paths: &[&Path]) -> Result<(), NcError> {
    for p in paths {
        if !parent_of(p).is_dir() {
            return Err(nc_err("NC-E-IO", format!("{}: parent directory does not exist", p.display())));
        }
    }
    Ok(())
}

fn must_exist(p: &Path) -> Result<(), NcError> {
    match std::fs::metadata(p) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", p.display()))),
        Err(e) => Err(io_err(p.display(), e)),
    }
}

/// The `.tmp` files a command creates, and the renames that publish them.
#[derive(Default)]
struct Outputs {
    /// (temporary, final) pairs.
    files: Vec<(PathBuf, PathBuf)>,
}

impl Outputs {
    fn add(&mut self, f: &Path) -> PathBuf {
        let t = tmp_of(f);
        self.files.push((t.clone(), f.to_path_buf()));
        t
    }
    /// Renames every `.tmp` to its final name and syncs the parent directories.
    fn publish(&mut self) -> Result<(), NcError> {
        for (t, f) in std::mem::take(&mut self.files) {
            std::fs::rename(&t, &f).map_err(|e| io_err(f.display(), e))?;
            if let Ok(d) = std::fs::File::open(parent_of(&f)) {
                d.sync_all().map_err(|e| io_err(parent_of(&f).display(), e))?;
            }
        }
        Ok(())
    }
    /// Removes every `.tmp` not yet published.
    fn discard(&mut self) {
        for (t, _) in std::mem::take(&mut self.files) {
            let _ = std::fs::remove_file(t);
        }
    }
}

fn create_synced_writer(p: &Path) -> Result<BufWriter<std::fs::File>, NcError> {
    let f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(p).map_err(|e| io_err(p.display(), e))?;
    Ok(BufWriter::with_capacity(1 << 20, f))
}

fn finish_writer(w: BufWriter<std::fs::File>, p: &Path) -> Result<(), NcError> {
    let f = w.into_inner().map_err(|e| io_err(p.display(), e.into_error()))?;
    f.sync_data().map_err(|e| io_err(p.display(), e))
}

enum Adapter {
    Jsonl(JsonlSource),
    Parquet(ParquetSource),
}

impl Adapter {
    fn source(&mut self) -> &mut dyn Source {
        match self {
            Adapter::Jsonl(s) => s,
            Adapter::Parquet(s) => s,
        }
    }
    fn stats(&self) -> IngestStats {
        match self {
            Adapter::Jsonl(s) => s.stats(),
            Adapter::Parquet(s) => s.stats(),
        }
    }
    fn restore_sidecar(&mut self, c: u64) -> Result<(), NcError> {
        match self {
            Adapter::Jsonl(s) => s.restore_sidecar(c),
            Adapter::Parquet(s) => s.restore_sidecar(c),
        }
    }
    fn sync_sidecars(&mut self) -> Result<(), NcError> {
        match self {
            Adapter::Jsonl(s) => s.sync_sidecars(),
            Adapter::Parquet(s) => s.sync_sidecars(),
        }
    }
}

const TRANSCODE_FLAGS: [&str; 9] = ["mapping", "in", "format", "out", "slab", "interner", "rejects", "barrier-every", "barrier-bytes"];

/// `transcode`, in the check order of `ingress-design.md` §8.
// @spec NC-INGRESS-CLI-001, NC-INGRESS-CLI-002, NC-INGRESS-CLI-003, NC-INGRESS-CLI-004, NC-INGRESS-CLI-007, NC-INGRESS-CLI-008, NC-INGRESS-CLI-009, NC-INGRESS-CLI-010, NC-INGRESS-CLI-011, NC-INGRESS-CLI-012
fn transcode(args: &[String], stats: &mut IngestStats, outs: &mut Outputs) -> Result<(), NcError> {
    // 1. Argument parse and the mapping-independent flag rules.
    let flags = parse_flags(args, &TRANSCODE_FLAGS)?;
    let mapping_path = PathBuf::from(required(&flags, "mapping")?);
    let input = required(&flags, "in")?;
    let format = required(&flags, "format")?;
    let out = PathBuf::from(required(&flags, "out")?);
    if format != "jsonl" && format != "parquet" {
        return Err(usage(format!("--format {format:?} is neither jsonl nor parquet")));
    }
    if input == "-" && format != "jsonl" {
        return Err(usage("--in - needs --format jsonl"));
    }
    let barrier_every = positive(&flags, "barrier-every")?;
    let barrier_bytes = positive(&flags, "barrier-bytes")?;
    let slab = get(&flags, "slab").map(PathBuf::from);
    let interner = get(&flags, "interner").map(PathBuf::from);
    let rejects = get(&flags, "rejects").map(PathBuf::from);
    // 2–3. The mapping.
    let text = std::fs::read(&mapping_path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => nc_err("NC-E-INPUT-MISSING", format!("{}: {e}", mapping_path.display())),
        _ => io_err(mapping_path.display(), e),
    })?;
    let text = String::from_utf8(text).map_err(|_| nc_err("NC-E-MAPPING", "rule 1: the mapping is not valid UTF-8"))?;
    let mapping = Mapping::from_yaml(&text)?;
    // 4. Flag rules that depend on the mapping.
    match (mapping.coat_check(), slab.is_some()) {
        (true, false) => return Err(usage("the mapping coat-checks: --slab is required")),
        (false, true) => return Err(usage("--slab given but the mapping does not coat-check")),
        _ => {}
    }
    match (mapping.interns(), interner.is_some()) {
        (true, false) => return Err(usage("the mapping interns: --interner is required")),
        (false, true) => return Err(usage("--interner given but the mapping does not intern")),
        _ => {}
    }
    // 5. Input missing.
    if input != "-" {
        must_exist(Path::new(input))?;
    }
    // 6. Output parents.
    let mut all_outputs: Vec<&Path> = vec![&out];
    all_outputs.extend([&slab, &interner, &rejects].into_iter().flatten().map(PathBuf::as_path));
    check_parents(&all_outputs)?;
    // 7. Open the adapter (Parquet schema) with the sidecars at their `.tmp` names.
    let cfg = IngressConfig {
        slab: slab.as_deref().map(tmp_of),
        interner: interner.as_deref().map(tmp_of),
        rejects: rejects.as_deref().map(tmp_of),
        barrier_every,
        barrier_bytes,
    };
    let mut adapter = if format == "jsonl" {
        let inp = if input == "-" { JsonlInput::Stdin } else { JsonlInput::File(PathBuf::from(input)) };
        Adapter::Jsonl(JsonlSource::open(mapping, inp, cfg)?)
    } else {
        Adapter::Parquet(ParquetSource::open(mapping, Path::new(input), cfg)?)
    };
    let out_tmp = outs.add(&out);
    for f in [&slab, &interner, &rejects].into_iter().flatten() {
        outs.add(f);
    }
    // Drive the adapter as `Pipeline::run` does on a fresh start.
    adapter.source().seek(0)?;
    let r = adapter.restore_sidecar(0);
    *stats = adapter.stats();
    r?;
    let mut w = create_synced_writer(&out_tmp)?;
    let mut buf = vec![<WireRecord as bytemuck::Zeroable>::zeroed(); 4096];
    loop {
        let n = adapter.source().pull(&mut buf);
        *stats = adapter.stats();
        let n = n?;
        if n == 0 {
            break;
        }
        w.write_all(bytemuck::cast_slice(&buf[..n])).map_err(|e| io_err(out_tmp.display(), e))?;
        if buf[n - 1].status_flag == status::END_OF_STREAM {
            break;
        }
    }
    finish_writer(w, &out_tmp)?;
    adapter.sync_sidecars()?;
    *stats = adapter.stats();
    outs.publish()
}

const EMIT_FLAGS: [&str; 5] = ["egress", "slab", "out", "unclaimed", "savepoint"];

/// `emit`, in the check order of `ingress-design.md` §8.
// @spec NC-INGRESS-CLI-003, NC-INGRESS-CLI-004, NC-INGRESS-CLI-007, NC-INGRESS-CLI-008, NC-INGRESS-CLI-010, NC-INGRESS-CLI-011, NC-INGRESS-CLI-012, NC-INGRESS-EGRESS-007, NC-INGRESS-EGRESS-010
fn emit(args: &[String], stats: &mut EmitStats, outs: &mut Outputs) -> Result<(), NcError> {
    let flags = parse_flags(args, &EMIT_FLAGS)?;
    let egress = PathBuf::from(required(&flags, "egress")?);
    let slab = PathBuf::from(required(&flags, "slab")?);
    let out = PathBuf::from(required(&flags, "out")?);
    let unclaimed = get(&flags, "unclaimed").map(PathBuf::from);
    let savepoint = get(&flags, "savepoint").map(PathBuf::from);
    // 5. Inputs missing.
    must_exist(&egress)?;
    must_exist(&slab)?;
    if let Some(b) = &savepoint {
        let has = |s: &str| {
            let mut p = b.as_os_str().to_owned();
            p.push(s);
            std::fs::symlink_metadata(PathBuf::from(p)).is_ok()
        };
        if !has(".a") && !has(".b") {
            return Err(nc_err("NC-E-INPUT-MISSING", format!("{}: neither .a nor .b exists", b.display())));
        }
    }
    // 6. Output parents.
    let mut all_outputs: Vec<&Path> = vec![&out];
    all_outputs.extend(unclaimed.as_deref());
    check_parents(&all_outputs)?;
    // 8. The savepoint (and the slab).
    let mut cte = ClaimTicketEgress::open(&slab, savepoint.as_deref())?;
    // 9. Egress truncated.
    let len = std::fs::metadata(&egress).map_err(|e| io_err(egress.display(), e))?.len();
    if len % 128 != 0 {
        return Err(nc_err("NC-E-INPUT-TRUNCATED", format!("{}: {len} bytes is not a multiple of 128", egress.display())));
    }
    let out_tmp = outs.add(&out);
    let unclaimed_tmp = unclaimed.as_deref().map(|u| outs.add(u));
    let mut aw = create_synced_writer(&out_tmp)?;
    let mut uw = unclaimed_tmp.as_deref().map(create_synced_writer).transpose()?;
    let r = cte.process(&egress, &mut aw, uw.as_mut().map(|w| w as &mut dyn Write));
    *stats = r?;
    finish_writer(aw, &out_tmp)?;
    if let (Some(w), Some(p)) = (uw, &unclaimed_tmp) {
        finish_writer(w, p)?;
    }
    outs.publish()
}

/// Formats a command's stop line from its code and elapsed nanoseconds.
type StopLine = Box<dyn Fn(&str, u128) -> String>;

/// Runs `nc-ingest` with `args` (without the program name); returns the exit code.
pub fn main_with_args(args: &[String]) -> i32 {
    let t0 = Instant::now();
    let cmd = args.first().map(String::as_str);
    let rest = args.get(1..).unwrap_or(&[]);
    let mut outs = Outputs::default();
    let (result, line): (Result<(), NcError>, StopLine) = match cmd {
        Some("transcode") => {
            let mut s = IngestStats::default();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| transcode(rest, &mut s, &mut outs)));
            let r = r.unwrap_or_else(|_| Err(nc_err("NC-E-INVARIANT", "panic")));
            (
                r,
                Box::new(move |code: &str, ns: u128| {
                    format!(
                        "{{\"code\":\"{code}\",\"units_in\":{},\"records_out\":{},\"rejects\":{},\"records_control\":{},\"slab_bytes\":{},\"interned\":{},\"elapsed_ns\":{ns}}}",
                        s.units_in, s.records_out, s.rejects, s.records_control, s.slab_bytes, s.interned
                    )
                }),
            )
        }
        Some("emit") => {
            let mut s = EmitStats::default();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| emit(rest, &mut s, &mut outs)));
            let r = r.unwrap_or_else(|_| Err(nc_err("NC-E-INVARIANT", "panic")));
            (
                r,
                Box::new(move |code: &str, ns: u128| {
                    format!("{{\"code\":\"{code}\",\"records_in\":{},\"alerts_out\":{},\"unclaimed\":{},\"elapsed_ns\":{ns}}}", s.records_in, s.alerts_out, s.unclaimed)
                }),
            )
        }
        _ => (
            Err(usage("usage: nc-ingest transcode|emit [flags]")),
            Box::new(|code: &str, ns: u128| format!("{{\"code\":\"{code}\",\"elapsed_ns\":{ns}}}")),
        ),
    };
    let ns = t0.elapsed().as_nanos();
    match result {
        Ok(()) => {
            eprintln!("{}", line("NC-OK", ns));
            0
        }
        Err(e) => {
            outs.discard();
            eprintln!("nc-ingest: {e}");
            eprintln!("{}", line(e.code, ns));
            e.exit_code
        }
    }
}

/// `main_with_args` over the arguments as the OS passed them; an argument that is not valid
/// UTF-8 is a usage error (exit 64).
pub fn main_with_os_args(args: &[OsString]) -> i32 {
    match args.iter().map(|a| a.clone().into_string()).collect::<Result<Vec<String>, _>>() {
        Ok(v) => main_with_args(&v),
        Err(_) => {
            let cmd = args.first().and_then(|a| a.to_str()).unwrap_or("");
            let mut v: Vec<String> = vec![cmd.to_string(), "--not-utf-8".to_string()];
            if cmd != "transcode" && cmd != "emit" {
                v.clear();
            }
            main_with_args(&v)
        }
    }
}
