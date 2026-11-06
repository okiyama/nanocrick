//! Topological upgrade benchmark (fraud-velocity-design §1.3): a savepoint committed by the
//! one-stage pipeline restores into a three-stage pipeline (`repartition`) and into a pipeline
//! with `fraud.slack` claiming the slack bytes (`slack`), and the time to resume is recorded.
//!
//! The upgrade baseline and the stop leg run through `nc-rust`; the restore runs and the slack
//! reference run in a child process of `fraud-bench` itself (the `__upgrade-leg` subcommand,
//! [`leg_main`]), because `nc-rust` knows only the reference operators.
use crate::clock::{mono_ns, raw_ns};
use crate::{median, Gate, Options};
use nc_conformance::cell::{json_field, one_line, stop_line, Digests, Exe, NotRun, RunDir, RunSpec, Tally};
use nc_core::nc_abi::{layout, profile, OpCtx, WireRecord};
use nc_core::pipeline::{FileSink, FileSource, OpInfo, Operator, Pipeline, RunReport, StopReason, Verdict};
use nc_core::state::StateTable;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

/// The internal subcommand of a leg child.
pub const LEG: &str = "__upgrade-leg";
/// The reference chain.
pub const THREE: &str = "fraud.spend,fraud.velocity,fraud.geo";
/// The chain with `fraud.slack` at index 2.
pub const FOUR: &str = "fraud.spend,fraud.velocity,fraud.slack,fraud.geo";
/// The header page of a savepoint file (and of its export) before slot 0.
const SLOTS_AT: usize = 4096;

/// The number of CHECKPOINT records of a fixture: one per `barrier` positions, plus a final one
/// when the last position is not a CHECKPOINT.
pub fn checkpoint_count(records: u64, barrier: u64) -> u64 {
    records.div_ceil(barrier)
}

/// The upgrade epoch: `given`, or `floor(C / 2)`; `Err` (a usage error) unless it lies in `1..=C-1`.
// @spec NC-GYM-FRAUD-014, NC-GYM-FRAUD-015
pub fn upgrade_epoch(given: Option<u64>, records: u64, barrier: u64) -> Result<u64, String> {
    let c = checkpoint_count(records, barrier);
    let e = given.unwrap_or(c / 2);
    if e == 0 || e >= c {
        let how = if given.is_some() { "--upgrade-epoch" } else { "--upgrade's default epoch floor(C / 2)" };
        return Err(format!("{how} {e} is outside 1..={} (C = {c} CHECKPOINT records in the fixture); --upgrade needs an epoch after E", c.saturating_sub(1)));
    }
    Ok(e)
}

/// The two restore variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The reference chain, partition `1,1,1`.
    Repartition,
    /// The chain with `fraud.slack`, partition `1,1,2`.
    Slack,
}

impl Variant {
    pub const ALL: [Variant; 2] = [Variant::Repartition, Variant::Slack];
    /// The `<leg>` of a kept run directory.
    pub fn slug(self) -> &'static str {
        match self {
            Variant::Repartition => "repartition",
            Variant::Slack => "slack",
        }
    }
    /// The `runtime` column of `results.tsv`.
    pub fn runtime(self) -> &'static str {
        match self {
            Variant::Repartition => "upgrade-repartition",
            Variant::Slack => "upgrade-slack",
        }
    }
    pub fn partition(self) -> &'static str {
        match self {
            Variant::Repartition => "1,1,1",
            Variant::Slack => "1,1,2",
        }
    }
    pub fn operators(self) -> &'static str {
        match self {
            Variant::Repartition => THREE,
            Variant::Slack => FOUR,
        }
    }
    /// The variant column of `RESULTS.md`.
    pub fn label(self) -> &'static str {
        match self {
            Variant::Repartition => "3 → 1,1,1",
            Variant::Slack => "3 → 1,1,2 + fraud.slack",
        }
    }
    /// The check column of a variant whose every run passed.
    pub fn passed(self) -> &'static str {
        match self {
            Variant::Repartition => "digests equal",
            Variant::Slack => "slots 0..39,48..63 equal baseline; 40..47 equal slack reference",
        }
    }
}

/// One (distribution, variant) row of the upgrade table.
pub struct Row {
    pub dist: String,
    pub variant: Variant,
    pub epoch: u64,
    /// Resume times (`CLOCK_MONOTONIC_RAW` ns) of the runs that passed.
    pub resume_ns: Vec<u64>,
    /// Restore validation times (ns, converted to `CLOCK_MONOTONIC_RAW`) of the runs that passed;
    /// `None` when the child reported no `restore` phase.
    pub restore_ns: Vec<Option<f64>>,
    /// `None` when every run passed; else the failure or unavailable reasons.
    pub problem: Option<String>,
    pub unavailable: bool,
}

impl Row {
    fn new(dist: &str, variant: Variant, epoch: u64) -> Row {
        Row { dist: dist.into(), variant, epoch, resume_ns: vec![], restore_ns: vec![], problem: None, unavailable: false }
    }
    fn fail(&mut self, why: String) {
        self.problem = Some(match self.problem.take() {
            Some(p) => format!("{p}; {why}"),
            None => why,
        });
    }
}

/// Every slot's bytes `0..39` and `48..63` of `got` (a savepoint export) equal `baseline`'s, and
/// its bytes `40..47` equal `reference`'s. Header bytes are not compared.
// @spec NC-GYM-FRAUD-022, NC-GYM-FRAUD-023
pub fn slack_check(got: &[u8], baseline: &[u8], reference: &[u8], slots: u64) -> Result<(), String> {
    let need = SLOTS_AT + slots as usize * 64;
    for (name, f) in [("export", got), ("baseline export", baseline), ("slack reference export", reference)] {
        if f.len() < need {
            return Err(format!("{name} is {} bytes, shorter than the {need} of {slots} slots", f.len()));
        }
    }
    let mut bad_fraud = None;
    let mut bad_slack = None;
    let (mut n_fraud, mut n_slack) = (0u64, 0u64);
    for i in 0..slots as usize {
        let at = SLOTS_AT + i * 64;
        let (g, b, r) = (&got[at..at + 64], &baseline[at..at + 64], &reference[at..at + 64]);
        if g[..40] != b[..40] || g[48..] != b[48..] {
            n_fraud += 1;
            bad_fraud.get_or_insert_with(|| {
                let which = if g[..40] != b[..40] { "0..39" } else { "48..63" };
                format!("slot {i} bytes {which} differ from the baseline")
            });
        }
        if g[40..48] != r[40..48] {
            n_slack += 1;
            bad_slack.get_or_insert_with(|| {
                let v = |s: &[u8]| u64::from_le_bytes(s[40..48].try_into().unwrap());
                format!("slot {i} bytes 40..47 ({}) differ from the slack reference ({})", v(g), v(r))
            });
        }
    }
    let mut why = vec![];
    if let Some(f) = bad_fraud {
        why.push(format!("{f} ({n_fraud} slots)"));
    }
    if let Some(s) = bad_slack {
        why.push(format!("{s} ({n_slack} slots)"));
    }
    if why.is_empty() {
        Ok(())
    } else {
        Err(why.join("; "))
    }
}

// ---------------------------------------------------------------------------------------------
// The leg child

/// Delegates to the operator at chain index 0 and reads `CLOCK_MONOTONIC_RAW` once, at its first
/// call after the restore.
struct FirstCall {
    inner: Box<dyn Operator>,
    seen: bool,
    at: Arc<AtomicU64>,
}

impl FirstCall {
    #[inline]
    fn mark(&mut self) {
        if !self.seen {
            self.seen = true;
            self.at.store(raw_ns(), Relaxed);
        }
    }
}

impl Operator for FirstCall {
    fn info(&self) -> OpInfo {
        self.inner.info()
    }
    fn apply(&mut self, ctx: &OpCtx, rec: &mut WireRecord, slot: nc_core::pipeline::SlotRef<'_>) -> Verdict {
        self.mark();
        self.inner.apply(ctx, rec, slot)
    }
    fn apply_batch(&mut self, ctx: &OpCtx, recs: &mut [WireRecord], state: &StateTable, verdicts: &mut [Verdict]) -> usize {
        self.mark();
        self.inner.apply_batch(ctx, recs, state, verdicts)
    }
}

struct LegArgs {
    input: PathBuf,
    dir: PathBuf,
    operators: Vec<String>,
    partition: Vec<usize>,
    slots: u64,
}

fn parse_leg(args: &[String]) -> Result<LegArgs, String> {
    let (mut input, mut dir, mut ops, mut part, mut slots) = (None, None, None, None, None);
    let mut it = args.iter();
    while let Some(f) = it.next() {
        let v = it.next().ok_or_else(|| format!("{LEG}: {f} needs a value"))?;
        match f.as_str() {
            "--in" => input = Some(PathBuf::from(v)),
            "--dir" => dir = Some(PathBuf::from(v)),
            "--operators" => ops = Some(v.split(',').map(str::to_owned).collect::<Vec<_>>()),
            "--partition" => part = Some(v.split(',').map(|x| x.parse::<usize>().map_err(|_| format!("{LEG}: --partition {v}"))).collect::<Result<Vec<_>, _>>()?),
            "--slots" => slots = Some(v.parse::<u64>().map_err(|_| format!("{LEG}: --slots {v}"))?),
            _ => return Err(format!("{LEG}: unknown flag {f}")),
        }
    }
    let need = |what: &str| format!("{LEG}: {what} is required");
    let a = LegArgs {
        input: input.ok_or_else(|| need("--in"))?,
        dir: dir.ok_or_else(|| need("--dir"))?,
        operators: ops.ok_or_else(|| need("--operators"))?,
        partition: part.ok_or_else(|| need("--partition"))?,
        slots: slots.ok_or_else(|| need("--slots"))?,
    };
    if let Some(bad) = a.operators.iter().find(|n| crate::slack::by_name(n).is_none()) {
        return Err(format!("{LEG}: unknown operator {bad}"));
    }
    Ok(a)
}

fn stop_json(code: &str, r: Option<&RunReport>) -> String {
    let z = RunReport { records_in: 0, records_out: 0, records_dlq: 0, records_dropped: 0, records_control: 0, epochs_committed: 0, last_epoch: 0, stop: StopReason::Error };
    let r = r.unwrap_or(&z);
    let stop = match r.stop {
        StopReason::EndOfInput => "end_of_input",
        StopReason::EndOfStream => "end_of_stream",
        StopReason::StopAtEpoch(_) => "stop_at_epoch",
        StopReason::Error => "error",
    };
    format!(
        "{{\"code\":\"{code}\",\"records_in\":{},\"records_out\":{},\"records_dlq\":{},\"records_dropped\":{},\"records_control\":{},\"epochs_committed\":{},\"last_epoch\":{},\"stop\":\"{stop}\"}}",
        r.records_in, r.records_out, r.records_dlq, r.records_dropped, r.records_control, r.epochs_committed, r.last_epoch
    )
}

/// `fraud-bench __upgrade-leg --in F --dir D --operators LIST --partition P --slots N`: builds a
/// `Pipeline` over `F` with sinks `D/egress.bin`, `D/dlq.bin` and savepoint base `D/sp`, with the
/// native operators of LIST (the reference operators and `fraud.slack`), restores and runs it to
/// the end of the input. With `NC_PHASE_TIMERS` set, the phase timers are on. Writes to stdout one
/// line with the `CLOCK_MONOTONIC_RAW` reading of the first operator call after the restore, the
/// `restore` phase nanoseconds (`null` when the phase timers have no such phase) and both clocks
/// at the start and end, then the stop line; returns the exit code of the run.
// @spec NC-GYM-FRAUD-016, NC-GYM-FRAUD-020, NC-GYM-FRAUD-021, NC-GYM-FRAUD-025, NC-GYM-FRAUD-026
pub fn leg_main(args: &[String]) -> i32 {
    let (start_mono, start_raw) = (mono_ns(), raw_ns());
    let a = match parse_leg(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            println!("{}", stop_json("NC-E-USAGE", None));
            return 64;
        }
    };
    if std::env::var_os("NC_PHASE_TIMERS").is_some_and(|v| !v.is_empty()) {
        nc_core::phases::enable();
    }
    let first = Arc::new(AtomicU64::new(0));
    let result = (|| {
        let mut ops: Vec<Box<dyn Operator>> = a.operators.iter().map(|n| crate::slack::by_name(n).expect("checked at parse")).collect();
        let op0 = ops.remove(0);
        ops.insert(0, Box::new(FirstCall { inner: op0, seen: false, at: first.clone() }));
        Pipeline::builder()
            .source(FileSource::open(&a.input)?)
            .sink(FileSink::open_lazy(&a.dir.join("egress.bin"))?)
            .dlq(FileSink::open_lazy(&a.dir.join("dlq.bin"))?)
            .savepoint(a.dir.join("sp"))
            .operators(ops)
            .partition(&a.partition)
            .layout(layout::FRAUD_AUTH)
            .profile(profile::ACCOUNT)
            .slot_count(a.slots)
            .build()?
            .run()
    })();
    let (end_mono, end_raw) = (mono_ns(), raw_ns());
    let restore = nc_core::phases::snapshot().iter().find(|(p, _)| p.name() == "restore").map_or_else(|| "null".to_string(), |(_, ns)| ns.to_string());
    println!(
        "{{\"first_apply_raw_ns\":{},\"restore_ns\":{restore},\"start_mono_ns\":{start_mono},\"start_raw_ns\":{start_raw},\"end_mono_ns\":{end_mono},\"end_raw_ns\":{end_raw}}}",
        first.load(Relaxed)
    );
    match result {
        Ok(r) => {
            println!("{}", stop_json("NC-OK", Some(&r)));
            0
        }
        Err(e) => {
            eprintln!("{}: {}", e.code, e.detail);
            println!("{}", stop_json(e.code, e.report.as_deref()));
            e.exit_code
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The harness side

/// What one leg child reported.
struct LegOut {
    records_in: u64,
    first_raw: u64,
    restore_raw: Option<f64>,
}

/// Runs a leg child over `input` in `dir`; also returns the `CLOCK_MONOTONIC_RAW` reading taken
/// immediately before the spawn. `Err` on a non-zero exit or a missing report.
fn spawn_leg(o: &Options, input: &Path, dir: &Path, ops: &str, partition: &str) -> (Result<LegOut, String>, u64) {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return (Err(format!("current_exe: {e}")), 0),
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(LEG).arg("--in").arg(input).arg("--dir").arg(dir);
    cmd.args(["--operators", ops, "--partition", partition, "--slots", &o.slots.to_string()]);
    cmd.env("NC_PHASE_TIMERS", "1").stdin(std::process::Stdio::null());
    let t0 = raw_ns();
    let out = cmd.output();
    let r = (|| {
        let out = out.map_err(|e| format!("spawn {LEG}: {e}"))?;
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stop = stop_line(&stdout);
        if !out.status.success() {
            return Err(format!("leg exited {} ({}): {}", out.status, stop, crate::one_line_tail(&String::from_utf8_lossy(&out.stderr))));
        }
        let m = stdout.lines().find(|l| l.contains("\"first_apply_raw_ns\"")).ok_or("the leg reported no first operator call")?;
        let n = |k: &str| json_field(m, k).and_then(|v| v.parse::<u64>().ok());
        let first_raw = n("first_apply_raw_ns").filter(|&f| f > 0).ok_or("no operator call after the restore")?;
        let (sm, sr, em, er) = (n("start_mono_ns").unwrap_or(0), n("start_raw_ns").unwrap_or(0), n("end_mono_ns").unwrap_or(0), n("end_raw_ns").unwrap_or(0));
        let ratio = em.saturating_sub(sm) as f64 / er.saturating_sub(sr).max(1) as f64;
        let restore_raw = n("restore_ns").map(|ns| ns as f64 / if ratio > 0.0 { ratio } else { 1.0 });
        let records_in = json_field(&stop, "records_in").and_then(|v| v.parse().ok()).ok_or("no records_in in the leg's stop line")?;
        Ok(LegOut { records_in, first_raw, restore_raw })
    })();
    (r, t0)
}

/// Moves `dir` to `runs/mismatch/upgrade-<dist>-<leg>-run<k>/`.
fn keep(o: &Options, dir: &Path, dist: &str, leg: &str, k: usize) -> String {
    let kept = o.out.join("runs/mismatch").join(format!("upgrade-{dist}-{leg}-run{k}"));
    let _ = std::fs::remove_dir_all(&kept);
    match std::fs::create_dir_all(o.out.join("runs/mismatch")).and_then(|_| std::fs::rename(dir, &kept)) {
        Ok(()) => format!("kept in {}", kept.display()),
        Err(e) => format!("keeping {}: {e}", kept.display()),
    }
}

/// Copies the upgrade base's files into a fresh run directory.
fn copy_base(base: &Path, to: &Path) -> std::io::Result<()> {
    for e in std::fs::read_dir(base)? {
        let e = e?;
        let name = e.file_name();
        if e.file_type()?.is_file() && name != "export.bin" {
            std::fs::copy(e.path(), to.join(&name))?;
        }
    }
    Ok(())
}

/// The epoch-`e` savepoint file of base `sp`'s pair, verified.
fn epoch_header(dir: &Path, e: u64) -> Result<nc_core::nc_abi::SavepointHeader, String> {
    for f in ["sp.a", "sp.b"] {
        if let Ok(h) = nc_core::savepoint::verify(&dir.join(f)) {
            if h.epoch_id == e {
                return Ok(h);
            }
        }
    }
    Err(format!("no valid epoch-{e} savepoint file in {}", dir.display()))
}

/// Writes the records of `input` from `from` to its end to `out`.
fn write_suffix(input: &Path, from: u64, out: &Path) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(input)?;
    f.seek(SeekFrom::Start(from * 128))?;
    let mut w = std::fs::File::create(out)?;
    std::io::copy(&mut f, &mut w)?;
    w.sync_data()
}

/// The upgrade rows of a distribution whose `nc-rust` is unavailable.
// @spec NC-GYM-FRAUD-030
pub(crate) fn unavailable(dist: &str, epoch: u64, why: &NotRun, tsv: &mut dyn std::io::Write, tally: &mut Tally) -> Vec<Row> {
    Variant::ALL
        .iter()
        .map(|&v| {
            tally.total += 1;
            tally.not_run(v.runtime(), why, 1);
            let r = one_line(why.reason());
            let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tunavailable\t\t\t\t{r}\t", v.runtime(), v.partition());
            let mut row = Row::new(dist, v, epoch);
            row.unavailable = true;
            row.problem = Some(format!("unavailable: {r}"));
            row
        })
        .collect()
}

/// The upgrade legs of one distribution over its fixture `input`, given the upgrade baseline's
/// digests and kept export file.
// @spec NC-GYM-FRAUD-013, NC-GYM-FRAUD-016, NC-GYM-FRAUD-017, NC-GYM-FRAUD-020, NC-GYM-FRAUD-021, NC-GYM-FRAUD-024, NC-GYM-FRAUD-032
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_dist(
    o: &Options,
    gate: &Gate,
    exe: &Exe,
    dist: &str,
    input: &Path,
    epoch: u64,
    baseline: &Digests,
    baseline_export: &Path,
    tsv: &mut dyn std::io::Write,
    print: &mut dyn FnMut(&str),
    tally: &mut Tally,
) -> Vec<Row> {
    let up = o.out.join("runs/upgrade").join(dist);
    let mut rows: Vec<Row> = Variant::ALL.iter().map(|&v| Row::new(dist, v, epoch)).collect();
    tally.total += rows.len();
    let finish = |rows: Vec<Row>, tally: &mut Tally| {
        for r in &rows {
            if r.problem.is_some() {
                tally.failed += 1;
            } else {
                tally.passed += 1;
            }
        }
        rows
    };
    let fail_all = |mut rows: Vec<Row>, why: String, tally: &mut Tally, tsv: &mut dyn std::io::Write| {
        for r in rows.iter_mut() {
            r.fail(why.clone());
            let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tfailed\t\t\t\t{}\t", r.variant.runtime(), r.variant.partition(), one_line(&why));
        }
        finish(rows, tally)
    };
    let spec = RunSpec { chain: &nc_conformance::cell::FRAUD_CHAIN, slots: o.slots, partition: "3".into(), batch: None, ring: None, verify_ownership: false };
    // The stop leg: nc-rust --partition 3 --stop-at-epoch E over the reference chain.
    let stop = match RunDir::fresh(up.join("stop")) {
        Ok(d) => d,
        Err(e) => return fail_all(rows, format!("stop leg: {e}"), tally, tsv),
    };
    let mut cmd = stop.command(exe, input, &spec);
    cmd.args(["--stop-at-epoch", &epoch.to_string()]);
    let stopped = nc_conformance::cell::run_limited(&mut cmd, None).and_then(|f| {
        let line = stop_line(&f.stderr);
        if !f.status.success() {
            return Err(format!("exited {}: {line}", f.status));
        }
        if json_field(&line, "stop").as_deref() != Some("stop_at_epoch") || json_field(&line, "last_epoch") != Some(epoch.to_string()) {
            return Err(format!("did not stop at epoch {epoch}: {line}"));
        }
        epoch_header(&stop.0, epoch)
    });
    let h = match stopped {
        Ok(h) => h,
        Err(e) => {
            let why = format!("stop leg: {} ({})", one_line(&e), keep(o, &stop.0, dist, "stop", 1));
            print(&format!("FAILED upgrade {dist} {why}"));
            return fail_all(rows, why, tally, tsv);
        }
    };
    let offset = h.ingress_record_offset;
    print(&format!("upgrade {dist} stop leg: committed epoch {epoch} at ingress record {offset}"));
    let base_bytes = std::fs::read(baseline_export).map_err(|e| format!("{}: {e}", baseline_export.display()));
    // The slack reference: the four-operator chain, partition 4, over the post-E suffix.
    let reference: Result<Vec<u8>, String> = (|| {
        let suffix = up.join("suffix.bin");
        write_suffix(input, offset, &suffix).map_err(|e| format!("{}: {e}", suffix.display()))?;
        let d = RunDir::fresh(up.join("reference")).map_err(|e| e.to_string())?;
        let r = (|| {
            let out = spawn_leg(o, &suffix, &d.0, FOUR, "4").0?;
            print(&format!("upgrade {dist} reference: chain {FOUR} p=4 over records {offset}.. from a fresh base: records_in {}", out.records_in));
            let ex = d.export(exe, None)?;
            std::fs::read(&ex).map_err(|e| format!("{}: {e}", ex.display()))
        })();
        r.map_err(|e| format!("slack reference: {} ({})", one_line(&e), keep(o, &d.0, dist, "reference", 1)))
    })();
    if let Err(e) = &reference {
        print(&format!("FAILED upgrade {dist} {e}"));
    }
    for row in rows.iter_mut() {
        let v = row.variant;
        if v == Variant::Slack {
            if let Err(e) = &reference {
                row.fail(e.clone());
                let _ = writeln!(tsv, "{dist}\t{}\t{}\t\tfailed\t\t\t\t{}\t", v.runtime(), v.partition(), one_line(e));
                continue;
            }
        }
        for run in 1..=o.runs {
            let id = format!("{dist}\t{}\t{}\t{run}", v.runtime(), v.partition());
            let d = match RunDir::fresh(up.join(v.slug())).and_then(|d| copy_base(&stop.0, &d.0).map(|()| d)) {
                Ok(d) => d,
                Err(e) => {
                    row.fail(format!("run {run}: {e}"));
                    let _ = writeln!(tsv, "{id}\tfailed\t\t\t\t{}\t", one_line(&e.to_string()));
                    continue;
                }
            };
            let ((leg, t0), load) = gate.timed(|| spawn_leg(o, input, &d.0, v.operators(), v.partition()));
            let checked: Result<Result<LegOut, String>, String> = leg.and_then(|out| {
                let verdict = match v {
                    Variant::Repartition => {
                        let bad = d.digests(exe, None)?.differing(baseline);
                        if bad.is_empty() {
                            Ok(())
                        } else {
                            Err(format!("{} differ from the upgrade baseline", bad.join(",")))
                        }
                    }
                    Variant::Slack => {
                        let ex = d.export(exe, None)?;
                        let got = std::fs::read(&ex).map_err(|e| format!("{}: {e}", ex.display()))?;
                        let base = base_bytes.as_ref().map_err(Clone::clone)?;
                        slack_check(&got, base, reference.as_ref().expect("checked above"), o.slots)
                    }
                };
                Ok(verdict.map(|()| out))
            });
            match checked {
                Ok(Ok(out)) => {
                    let resume = out.first_raw.saturating_sub(t0);
                    let detail = out.restore_raw.map_or_else(String::new, |r| format!("restore_raw_ns={r:.0}"));
                    let _ = writeln!(tsv, "{id}\tmatch\t{resume}\t{}\t\t{detail}\t{load:.2}", out.records_in);
                    let _ = tsv.flush();
                    print(&format!("upgrade {dist} {} run {run}: resume {:.3} ms", v.slug(), resume as f64 / 1e6));
                    row.resume_ns.push(resume);
                    row.restore_ns.push(out.restore_raw);
                    let _ = std::fs::remove_dir_all(&d.0);
                }
                Ok(Err(why)) => {
                    let kept = keep(o, &d.0, dist, v.slug(), run);
                    print(&format!("MISMATCH upgrade {dist} {} run {run}: {why}; timing discarded; {kept}", v.slug()));
                    let _ = writeln!(tsv, "{id}\tmismatch\t\t\t\t{}\t{load:.2}", one_line(&why));
                    row.fail(format!("run {run}: {why}"));
                }
                Err(why) => {
                    let kept = keep(o, &d.0, dist, v.slug(), run);
                    let why = one_line(&why);
                    print(&format!("FAILED upgrade {dist} {} run {run}: {why}; {kept}", v.slug()));
                    let _ = writeln!(tsv, "{id}\tfailed\t\t\t\t{why}\t{load:.2}");
                    row.fail(format!("run {run}: {why}"));
                }
            }
        }
    }
    finish(rows, tally)
}

/// The "Topological upgrade" section of `RESULTS.md`.
// @spec NC-GYM-FRAUD-025, NC-GYM-FRAUD-026, NC-GYM-FRAUD-027
pub(crate) fn md(s: &mut String, rows: &[Row]) {
    use std::fmt::Write as _;
    let _ = writeln!(s, "\n## Topological upgrade (`--upgrade`)\n");
    let _ = writeln!(
        s,
        "`fraud-velocity-design.md` §1.3. Per distribution, `nc-rust --operator-impl native --partition 3 --stop-at-epoch E` over the fixture above stops after committing epoch `E` (the upgrade base); each timed run copies the upgrade base into a fresh directory and restarts from it in a new `fraud-bench` child process with the native operators, to the end of the fixture, with `NC_PHASE_TIMERS=1`. `3 → 1,1,1` restores the reference chain into three stages and must reproduce the upgrade baseline's egress, DLQ and export digests; `3 → 1,1,2 + fraud.slack` restores `fraud.spend,fraud.velocity,fraud.slack,fraud.geo` (`fraud.slack` owning slot bytes `40..47`) and must leave every slot's bytes `0..39,48..63` equal to the baseline export and its bytes `40..47` equal to a fresh four-operator run over the records after epoch `E`. **Resume time**: `CLOCK_MONOTONIC_RAW` from just before spawning the child (lock held, load checked) to the child's reading at the first call of the chain's index-0 operator after the restore, so it includes process start, the state-table allocation and the restore. **Restore validation**: the child's `restore` phase (selection, full verification of both savepoint files, loading the selected image), converted from `CLOCK_MONOTONIC` to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over the child's run. The restore runs read a copy of the upgrade base the harness has just written, so they measure a warm page cache. Platform: as declared above.\n"
    );
    let _ = writeln!(s, "| Distribution | Variant | E | Runs | Median resume (ms) | Min resume (ms) | Max resume (ms) | Median restore validation (ms) | Check |");
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|");
    for r in rows {
        let ms = |ns: f64| format!("{:.3}", ns / 1e6);
        let (med, lo, hi) = if r.resume_ns.is_empty() {
            ("–".to_string(), "–".to_string(), "–".to_string())
        } else {
            let v: Vec<f64> = r.resume_ns.iter().map(|&x| x as f64).collect();
            (ms(median(v.clone())), ms(v.iter().cloned().fold(f64::MAX, f64::min)), ms(v.iter().cloned().fold(0.0, f64::max)))
        };
        let restore = match r.restore_ns.iter().copied().collect::<Option<Vec<f64>>>() {
            Some(v) if !v.is_empty() => format!("{:.4}", median(v) / 1e6),
            _ => "–".to_string(),
        };
        let check = r.problem.clone().unwrap_or_else(|| r.variant.passed().to_string());
        let _ = writeln!(s, "| {} | {} | {} | {} | {med} | {lo} | {hi} | {restore} | {} |", r.dist, r.variant.label(), r.epoch, r.resume_ns.len(), crate::md_cell(&check));
    }
}
