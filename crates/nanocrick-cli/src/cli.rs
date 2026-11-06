//! `nc-rust run | savepoint verify|export|inspect` (runtime-design §7).
use nc_core::nc_abi::{layout, profile};
use nc_core::pipeline::{FileSink, FileSource, Operator, Pipeline, RunReport, StopReason};
use nc_core::savepoint;
use nc_core::NcError;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::Instant;

fn usage(detail: impl Into<String>) -> NcError {
    NcError::new("NC-E-USAGE", detail)
}

const USAGE: &str = "usage: nc-rust run --in PATH --out PATH --dlq PATH --savepoint BASE --profile P --layout L --slots N \
--operators OPS --partition PART [--operator-impl native|c-ffi] [--batch B] [--ring R] [--stop-at-epoch E] [--verify-ownership]\n\
       nc-rust savepoint verify FILE | export BASE --out FILE | inspect FILE";

#[derive(Debug)]
struct RunArgs {
    input: PathBuf,
    out: PathBuf,
    dlq: PathBuf,
    savepoint: PathBuf,
    profile_id: u16,
    layout_id: u8,
    slots: u64,
    operators: Vec<String>,
    partition: Vec<usize>,
    batch: usize,
    ring: usize,
    stop_at_epoch: Option<u64>,
    verify_ownership: bool,
    c_ffi: bool,
}

/// A decimal application id: digits only, no sign, prefix or leading zero, in `first..=last`.
fn application_id(s: &str, first: u64, last: u64) -> Option<u64> {
    let digits = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0');
    digits.then(|| s.parse::<u64>().ok()).flatten().filter(|v| (first..=last).contains(v))
}

// @spec NC-CORE-RT-045
fn parse_profile(s: &str) -> Result<u16, NcError> {
    match s {
        "account" | "1" => Ok(profile::ACCOUNT),
        "entity" | "2" => Ok(profile::ENTITY),
        "account_windowed" | "3" => Ok(profile::ACCOUNT_WINDOWED),
        _ => application_id(s, profile::APP_FIRST as u64, profile::APP_LAST as u64)
            .map(|v| v as u16)
            .ok_or_else(|| usage(format!("unknown --profile {s} (a name, 1..3 or 32768..65535)"))),
    }
}

// @spec NC-CORE-RT-044
fn parse_layout(s: &str) -> Result<u8, NcError> {
    match s {
        "fraud_auth" | "1" => Ok(layout::FRAUD_AUTH),
        "lob_order" | "2" => Ok(layout::LOB_ORDER),
        "ecs_command" | "3" => Ok(layout::ECS_COMMAND),
        "clearing_auth" | "4" => Ok(layout::CLEARING_AUTH),
        "clearing_settle" | "5" => Ok(layout::CLEARING_SETTLE),
        _ => application_id(s, layout::APP_FIRST as u64, layout::APP_LAST as u64)
            .map(|v| v as u8)
            .ok_or_else(|| usage(format!("unknown --layout {s} (a name, 1..5 or 128..255)"))),
    }
}

fn parse_num<T: std::str::FromStr>(flag: &str, s: &str) -> Result<T, NcError> {
    s.parse().map_err(|_| usage(format!("{flag} expects a non-negative integer, got {s:?}")))
}

/// `--partition` entries are decimal integers; anything else is a usage error. An entry too large
/// for `usize` saturates to `usize::MAX`, so the build-time partition check (exit 78) rejects it,
/// not the parser (runtime-design §3, §7).
// @spec NC-CORE-RT-003
fn parse_partition(s: &str) -> Result<Vec<usize>, NcError> {
    s.split(',')
        .map(|p| match p.trim().parse::<usize>() {
            Ok(v) => Ok(v),
            Err(e) if *e.kind() == std::num::IntErrorKind::PosOverflow => Ok(usize::MAX),
            Err(_) => Err(usage(format!("--partition expects non-negative integers, got {:?}", p.trim()))),
        })
        .collect()
}

/// The operator `name` in the selected implementation (`--operator-impl`, default native).
// @spec NC-CORE-RT-047
fn operator(name: &str, c_ffi: bool) -> Option<Box<dyn Operator>> {
    crate::operator_by_name(name, c_ffi)
}

/// Parses `run` flags; every failure is a usage error (exit 64).
// @spec NC-CORE-RT-004
fn parse_run(args: &[String]) -> Result<RunArgs, NcError> {
    let mut input = None;
    let mut out = None;
    let mut dlq = None;
    let mut sp = None;
    let mut prof = None;
    let mut lay = None;
    let mut slots = None;
    let mut ops = None;
    let mut partition: Option<Vec<usize>> = None;
    let mut imp = "native".to_string();
    let mut batch = 4096usize;
    let mut ring = 1024usize;
    let mut stop = None;
    let mut verify = false;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--verify-ownership" {
            verify = true;
            continue;
        }
        let mut val = || it.next().cloned().ok_or_else(|| usage(format!("{flag} needs a value")));
        match flag.as_str() {
            "--in" => input = Some(PathBuf::from(val()?)),
            "--out" => out = Some(PathBuf::from(val()?)),
            "--dlq" => dlq = Some(PathBuf::from(val()?)),
            "--savepoint" => sp = Some(PathBuf::from(val()?)),
            "--profile" => prof = Some(parse_profile(&val()?)?),
            "--layout" => lay = Some(parse_layout(&val()?)?),
            "--slots" => slots = Some(parse_num::<u64>("--slots", &val()?)?),
            "--operators" => ops = Some(val()?.split(',').map(|s| s.trim().to_string()).collect::<Vec<_>>()),
            "--partition" => partition = Some(parse_partition(&val()?)?),
            "--topology-stages" => {
                partition = Some(match val()?.as_str() {
                    "1" => vec![3],
                    "2" => vec![2, 1],
                    "3" => vec![1, 1, 1],
                    other => return Err(usage(format!("--topology-stages expects 1, 2 or 3, got {other}"))),
                })
            }
            "--operator-impl" => imp = val()?,
            "--batch" => batch = parse_num("--batch", &val()?)?,
            "--ring" => ring = parse_num("--ring", &val()?)?,
            "--stop-at-epoch" => stop = Some(parse_num::<u64>("--stop-at-epoch", &val()?)?),
            other => return Err(usage(format!("unknown flag {other}"))),
        }
    }
    let req = |o: Option<PathBuf>, f: &str| o.ok_or_else(|| usage(format!("{f} is required")));
    let a = RunArgs {
        input: req(input, "--in")?,
        out: req(out, "--out")?,
        dlq: req(dlq, "--dlq")?,
        savepoint: req(sp, "--savepoint")?,
        profile_id: prof.ok_or_else(|| usage("--profile is required"))?,
        layout_id: lay.ok_or_else(|| usage("--layout is required"))?,
        slots: slots.ok_or_else(|| usage("--slots is required"))?,
        operators: ops.ok_or_else(|| usage("--operators is required"))?,
        partition: partition.ok_or_else(|| usage("--partition is required"))?,
        batch,
        ring,
        stop_at_epoch: stop,
        verify_ownership: verify,
        c_ffi: match imp.as_str() {
            "native" => false,
            "c-ffi" => true,
            other => return Err(usage(format!("--operator-impl expects native or c-ffi, got {other}"))),
        },
    };
    if a.slots == 0 || a.slots > 1u64 << 32 {
        return Err(usage(format!("--slots {} is outside 1..=2^32", a.slots)));
    }
    if a.batch == 0 || a.batch > 1 << 20 {
        return Err(usage(format!("--batch {} is outside 1..=2^20", a.batch)));
    }
    if !a.ring.is_power_of_two() || a.ring > 1 << 20 {
        return Err(usage(format!("--ring {} is not a power of two in 1..=2^20", a.ring)));
    }
    if a.stop_at_epoch == Some(0) {
        return Err(usage("--stop-at-epoch must be > 0"));
    }
    if let Some(bad) = a.operators.iter().find(|n| operator(n, a.c_ffi).is_none()) {
        return Err(usage(format!("unknown operator {bad}")));
    }
    Ok(a)
}

/// `run`, in the error precedence of runtime-design §7: usage (64), input missing (66),
/// sink parent missing (74), build-time configuration (78), restore, `--stop-at-epoch`.
/// The sinks are opened lazily: their parent directories are checked here, and the files are
/// created by the restore inside `Pipeline::run`, after every check before it has passed.
/// Returns, besides the result, the `phases_ns` line to write before the stop line, if any.
fn run(args: &[String]) -> (Result<RunReport, NcError>, Option<String>) {
    let mut phases = None;
    let r = run_timed(args, &mut phases);
    (r, phases)
}

fn run_timed(args: &[String], phases: &mut Option<String>) -> Result<RunReport, NcError> {
    let a = parse_run(args)?;
    let source = FileSource::open(&a.input)?;
    let sink = FileSink::open_lazy(&a.out)?;
    let dlq = FileSink::open_lazy(&a.dlq)?;
    let ops: Vec<Box<dyn Operator>> = a.operators.iter().map(|n| operator(n, a.c_ffi).expect("checked at parse")).collect();
    let mut b = Pipeline::builder()
        .source(source)
        .sink(sink)
        .dlq(dlq)
        .savepoint(&a.savepoint)
        .operators(ops)
        .partition(&a.partition)
        .profile(a.profile_id)
        .layout(a.layout_id)
        .slot_count(a.slots)
        .batch_size(a.batch)
        .ring_capacity(a.ring)
        .verify_ownership(a.verify_ownership);
    if let Some(e) = a.stop_at_epoch {
        b = b.stop_at_epoch(e);
    }
    let timers = std::env::var_os("NC_PHASE_TIMERS").is_some_and(|v| !v.is_empty());
    if timers {
        nc_core::phases::enable();
    }
    let result = b.build().and_then(|p| p.run());
    // The line is written once the restore has succeeded, whatever the exit; a run that ends
    // before or during its restore writes none.
    if timers && result.as_ref().map_or_else(|e| e.after_restore, |_| true) {
        *phases = Some(phases_line());
    }
    result
}

/// The `{"phases_ns":{...}}` line of a run under `NC_PHASE_TIMERS` (runtime-design §5.1): the
/// fourteen phases in order, `restore` last.
// @spec NC-CORE-RT-062, NC-CORE-RT-079
fn phases_line() -> String {
    let fields: Vec<String> = nc_core::phases::snapshot().iter().map(|(p, ns)| format!("\"{}\":{ns}", p.name())).collect();
    format!("{{\"phases_ns\":{{{}}}}}", fields.join(","))
}

/// Writes `line` and a newline to stdout. A failed write (a closed or full stdout) is an I/O
/// error, `NC-E-IO` (exit 74), never a panic.
// @spec NC-CORE-RT-043, NC-CORE-RT-041
fn print_line(line: &str) -> Result<(), NcError> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").and_then(|()| out.flush()).map_err(|e| NcError::io("stdout", e))
}

/// `savepoint verify|export|inspect`.
fn savepoint_cmd(args: &[String]) -> Result<(), NcError> {
    match args {
        [cmd, file] if cmd == "verify" => {
            let h = savepoint::verify(&PathBuf::from(file))?;
            print_line(&format!("{{\"valid\":true,\"epoch_id\":{}}}", h.epoch_id))
        }
        [cmd, file] if cmd == "inspect" => print_line(&savepoint::inspect(&PathBuf::from(file))?),
        [cmd, base, flag, out] if cmd == "export" && flag == "--out" => {
            savepoint::export(&PathBuf::from(base), &PathBuf::from(out))?;
            Ok(())
        }
        _ => Err(usage(USAGE)),
    }
}

fn stop_name(s: StopReason) -> &'static str {
    match s {
        StopReason::EndOfInput => "end_of_input",
        StopReason::EndOfStream => "end_of_stream",
        StopReason::StopAtEpoch(_) => "stop_at_epoch",
        StopReason::Error => "error",
    }
}

fn json_line(code: &str, rep: Option<&RunReport>, stop: &str, elapsed_ns: u128, err: Option<&NcError>) -> String {
    let z = RunReport {
        records_in: 0,
        records_out: 0,
        records_dlq: 0,
        records_dropped: 0,
        records_control: 0,
        epochs_committed: 0,
        last_epoch: 0,
        stop: StopReason::Error,
    };
    let r = rep.unwrap_or(&z);
    let mut s = format!(
        "{{\"code\":\"{code}\",\"records_in\":{},\"records_out\":{},\"records_dlq\":{},\"records_dropped\":{},\"records_control\":{},\"epochs_committed\":{},\"last_epoch\":{},\"stop\":\"{stop}\",\"elapsed_ns\":{elapsed_ns}",
        r.records_in, r.records_out, r.records_dlq, r.records_dropped, r.records_control, r.epochs_committed, r.last_epoch
    );
    if let Some(e) = err {
        if let (Some(k), Some(seq), Some(v)) = (e.op_index, e.sequence_id, e.violation) {
            s.push_str(&format!(",\"op_index\":{k},\"sequence_id\":{seq},\"violation\":\"{v}\""));
        }
    }
    s.push('}');
    s
}

/// The message of a caught panic: the `&str` or `String` that `panic!` carries.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    match (payload.downcast_ref::<&str>(), payload.downcast_ref::<String>()) {
        (Some(s), _) => s.to_string(),
        (_, Some(s)) => s.clone(),
        _ => "non-string panic payload".to_string(),
    }
}

/// The result of one command and the `phases_ns` line of a timed run.
type Dispatched = (Result<Option<RunReport>, NcError>, Option<String>);

/// Runs one command.
fn dispatch(args: &[String]) -> Dispatched {
    // Test trigger for the top-level catch (runtime-design §7): no input makes a correct CLI panic.
    #[cfg(feature = "fault-inject")]
    if std::env::var("NC_FAULT_POINT").as_deref() == Ok("cli_panic") {
        panic!("fault-inject point cli_panic");
    }
    match args.first().map(String::as_str) {
        Some("run") => {
            let (r, phases) = run(&args[1..]);
            (r.map(Some), phases)
        }
        Some("savepoint") => (savepoint_cmd(&args[1..]).map(|_| None), None),
        _ => (Err(usage(USAGE)), None),
    }
}

/// Dispatches a command, writes the one-line JSON stop report to stderr and returns the exit code.
/// A panic outside an operator call (operator panics are caught per call by the pipeline) is caught
/// here: the default panic hook has already printed it, and it is reported as `NC-E-INVARIANT`.
// @spec NC-CORE-RT-041
pub(crate) fn main_with_args(args: &[String]) -> i32 {
    let t = Instant::now();
    finish(t, catch_unwind(AssertUnwindSafe(|| dispatch(args))))
}

/// `main_with_args` over the arguments as the OS passed them: an argument that is not valid UTF-8
/// is a usage error (exit 64) reported with the JSON stop line.
// @spec NC-CORE-RT-041
pub(crate) fn main_with_os_args(args: &[std::ffi::OsString]) -> i32 {
    let t = Instant::now();
    match args.iter().position(|a| a.to_str().is_none()) {
        Some(i) => finish(t, Ok((Err(usage(format!("argument {} is not valid UTF-8: {:?}", i + 1, args[i]))), None))),
        None => {
            let args: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
            finish(t, catch_unwind(AssertUnwindSafe(|| dispatch(&args))))
        }
    }
}

/// Writes the JSON stop report of a dispatched command, preceded by its `phases_ns` line when it
/// has one, and returns its exit code.
fn finish(t: Instant, dispatched: std::thread::Result<Dispatched>) -> i32 {
    let elapsed = t.elapsed().as_nanos();
    let (result, phases): Dispatched = match dispatched {
        Ok(result) => result,
        Err(payload) => {
            let e = NcError::new("NC-E-INVARIANT", panic_message(payload.as_ref()));
            eprintln!("nc-rust: panic: {}", e.detail);
            eprintln!("{}", json_line(e.code, None, "error", elapsed, None));
            return e.exit_code;
        }
    };
    let phases_line = || {
        if let Some(line) = &phases {
            eprintln!("{line}");
        }
    };
    match result {
        Ok(rep) => {
            // Non-run commands have no stream; they report `end_of_input` on success.
            let stop = rep.as_ref().map_or("end_of_input", |r| stop_name(r.stop));
            phases_line();
            eprintln!("{}", json_line("NC-OK", rep.as_ref(), stop, elapsed, None));
            0
        }
        Err(e) => {
            eprintln!("nc-rust: {e}");
            phases_line();
            eprintln!("{}", json_line(e.code, e.report.as_deref(), "error", elapsed, Some(&e)));
            e.exit_code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The required `run` flags (fraud chain, one stage) followed by `extra`.
    fn args(extra: &[&str]) -> Vec<String> {
        let base = [
            "--in", "in.bin", "--out", "out.bin", "--dlq", "dlq.bin", "--savepoint", "sp", "--profile", "account", "--layout", "fraud_auth",
            "--slots", "3000", "--operators", "fraud.spend,fraud.velocity,fraud.geo", "--partition", "3",
        ];
        base.iter().chain(extra).map(|s| s.to_string()).collect()
    }

    /// `args(extra)` with the value of `flag` replaced by `val`.
    fn with(flag: &str, val: &str) -> Vec<String> {
        let mut a = args(&[]);
        let i = a.iter().position(|x| x == flag).unwrap();
        a[i + 1] = val.to_string();
        a
    }

    // @spec NC-CORE-RT-040
    #[test]
    fn profile_and_layout_accept_symbolic_names_and_numeric_ids() {
        for (name, id, want) in [("account", "1", 1u16), ("entity", "2", 2), ("account_windowed", "3", 3)] {
            assert_eq!(parse_run(&with("--profile", name)).unwrap().profile_id, want, "{name}");
            assert_eq!(parse_run(&with("--profile", id)).unwrap().profile_id, want, "{id}");
        }
        for (name, id, want) in [("fraud_auth", "1", 1u8), ("lob_order", "2", 2), ("ecs_command", "3", 3), ("clearing_auth", "4", 4), ("clearing_settle", "5", 5)] {
            assert_eq!(parse_run(&with("--layout", name)).unwrap().layout_id, want, "{name}");
            assert_eq!(parse_run(&with("--layout", id)).unwrap().layout_id, want, "{id}");
        }
        for (flag, bad) in [("--profile", "0"), ("--profile", "4"), ("--profile", "Account"), ("--layout", "0"), ("--layout", "6"), ("--layout", "control")] {
            assert_eq!(parse_run(&with(flag, bad)).unwrap_err().exit_code, 64, "{flag} {bad}");
        }
    }

    // @spec NC-CORE-RT-040
    #[test]
    fn topology_stages_is_an_alias_for_the_three_partitions() {
        for (stages, want) in [("1", vec![3usize]), ("2", vec![2, 1]), ("3", vec![1, 1, 1])] {
            let mut a = args(&[]);
            let i = a.iter().position(|x| x == "--partition").unwrap();
            a.splice(i..i + 2, ["--topology-stages".to_string(), stages.to_string()]);
            assert_eq!(parse_run(&a).unwrap().partition, want, "--topology-stages {stages}");
            assert_eq!(parse_run(&with("--partition", &want.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","))).unwrap().partition, want);
        }
        for bad in ["0", "4", "1,1"] {
            let mut a = args(&[]);
            let i = a.iter().position(|x| x == "--partition").unwrap();
            a.splice(i..i + 2, ["--topology-stages".to_string(), bad.to_string()]);
            assert_eq!(parse_run(&a).unwrap_err().exit_code, 64, "--topology-stages {bad}");
        }
    }

    // @spec NC-CORE-RT-040
    #[test]
    fn operator_impl_defaults_to_native_and_accepts_c_ffi() {
        assert!(!parse_run(&args(&[])).unwrap().c_ffi);
        assert!(!parse_run(&args(&["--operator-impl", "native"])).unwrap().c_ffi);
        assert!(parse_run(&args(&["--operator-impl", "c-ffi"])).unwrap().c_ffi);
        assert_eq!(parse_run(&args(&["--operator-impl", "wasm"])).unwrap_err().exit_code, 64);
        let a = parse_run(&args(&["--batch", "7", "--ring", "2", "--stop-at-epoch", "3", "--verify-ownership"])).unwrap();
        assert_eq!((a.batch, a.ring, a.stop_at_epoch, a.verify_ownership), (7, 2, Some(3), true));
    }

    // @spec NC-CORE-RT-043
    #[test]
    fn batch_defaults_to_4096_and_ring_to_1024() {
        let a = parse_run(&args(&[])).unwrap();
        assert_eq!((a.batch, a.ring, a.stop_at_epoch, a.verify_ownership), (4096, 1024, None, false));
    }
}
