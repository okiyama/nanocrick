//! Native run: file ingress, `dlq.bin`, the A/B `Store`, restore and the run report.
use crate::consts::{MAX_SLOT_COUNT, STATIC_SLOTS};
use crate::gen::{generate_bytes, Scenario};
use crate::sim::{Ingest, RestoreError, Sim};
use nc_abi::{bytemuck, profile, SavepointHeader, WireRecord};
use nc_core::forms::dlq_record;
use nc_core::pipeline::{FileSink, FileSource, RunReport as CoreReport, Sink, Source, StopReason};
use nc_core::restore::{check_ingress, prepare_sinks};
use nc_core::savepoint::{CommitHeader, Expect, Store};
use nc_core::state::DirtyBitmap;
use nc_core::NcError;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::Instant;

pub struct RunArgs {
    pub input: PathBuf,
    pub out: PathBuf,
    pub dlq: PathBuf,
    pub savepoint: PathBuf,
    pub slot_count: u32,
    pub stop_at_epoch: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct RunReport {
    pub records_in: u64,
    pub records_dlq: u64,
    pub records_control: u64,
    pub epochs_committed: u64,
    pub last_epoch: u64,
    pub last_tick: u64,
    pub state_root: [u8; 32],
    pub stop: StopReason,
}

const BATCH: usize = 256;

fn usage(detail: impl Into<String>) -> NcError {
    NcError::new("NC-E-USAGE", detail)
}

fn restore_error(e: RestoreError) -> NcError {
    match e {
        RestoreError::Config => NcError::new("NC-E-SAVEPOINT-CONFIG", "the savepoint's slot_count or profile differs from the configuration"),
        RestoreError::Invalid => NcError::new("NC-E-SAVEPOINT-INVALID", "the savepoint is structurally invalid"),
        RestoreError::Timestamp => NcError::new("NC-E-SAVEPOINT-INVALID", "the savepoint's barrier_timestamp_ns is not a multiple of the tick"),
        RestoreError::SlotBounds => NcError::new("NC-E-SAVEPOINT-INVALID", "a savepoint slot violates the profile 2 field bounds"),
    }
}

/// Pushes the buffered DLQ records, then syncs both sinks.
fn flush_sync(out: &mut FileSink, dlq: &mut FileSink, buf: &mut Vec<WireRecord>) -> Result<(), NcError> {
    dlq.push(buf)?;
    buf.clear();
    out.sync()?;
    dlq.sync()?;
    Ok(())
}

/// Runs the stream of `args.input` through a `Sim`, committing at every `CHECKPOINT` through the
/// A/B `Store`.
// @spec NC-ZOO-SP-002, NC-ZOO-SP-001, NC-ZOO-IN-013, NC-ZOO-IN-014, NC-ZOO-IN-015, NC-ZOO-ABI-007
pub fn run(args: &RunArgs) -> Result<RunReport, NcError> {
    let mut source = FileSource::open(&args.input)?;
    let mut out = FileSink::open_lazy(&args.out)?;
    let mut dlq = FileSink::open_lazy(&args.dlq)?;
    let mut sim = Sim::new(args.slot_count).ok_or_else(|| usage(format!("--slots {} is outside 1..={MAX_SLOT_COUNT}", args.slot_count)))?;
    let slot_count = args.slot_count as u64;
    let (mut store, restored) = Store::open(&args.savepoint, &Expect { slot_count, profile_id: profile::ENTITY }, sim.state_table())?;
    let rh: Option<SavepointHeader> = restored.map(|r| r.header);
    if let Some(h) = &rh {
        sim.adopt_restored(h).map_err(restore_error)?;
    }
    check_ingress(&mut source, rh.as_ref())?;
    prepare_sinks(&mut out, &mut dlq, rh.as_ref())?;
    if let Some(e) = args.stop_at_epoch {
        if e <= sim.epoch() {
            return Err(usage(format!("--stop-at-epoch {e} is not after the restored epoch {}", sim.epoch())));
        }
    }

    let (mut records_in, mut records_dlq, mut records_control, mut epochs_committed) = (0u64, 0u64, 0u64, 0u64);
    let mut buf: Vec<WireRecord> = vec![bytemuck::Zeroable::zeroed(); BATCH];
    let mut dlq_buf: Vec<WireRecord> = Vec::with_capacity(BATCH);
    let stop = 'run: loop {
        let n = match source.pull(&mut buf) {
            Ok(n) => n,
            Err(mut e) => {
                // Trailing partial record: every complete record before it was processed above.
                let _ = flush_sync(&mut out, &mut dlq, &mut dlq_buf);
                e.report = Some(Box::new(CoreReport {
                    records_in,
                    records_out: 0,
                    records_dlq,
                    records_dropped: 0,
                    records_control,
                    epochs_committed,
                    last_epoch: sim.epoch(),
                    stop: StopReason::Error,
                }));
                return Err(e);
            }
        };
        if n == 0 {
            flush_sync(&mut out, &mut dlq, &mut dlq_buf)?;
            break StopReason::EndOfInput;
        }
        for rec in &buf[..n] {
            records_in += 1;
            match sim.ingest(rec) {
                Ingest::DeadLettered { reason, op_index } => {
                    dlq_buf.push(dlq_record(rec, op_index, reason));
                    records_dlq += 1;
                }
                Ingest::Tick => records_control += 1,
                Ingest::Applied | Ingest::Replayed | Ingest::Stopped => {}
                Ingest::EndOfStream => {
                    records_control += 1;
                    flush_sync(&mut out, &mut dlq, &mut dlq_buf)?;
                    break 'run StopReason::EndOfStream;
                }
                Ingest::Barrier => {
                    records_control += 1;
                    flush_sync(&mut out, &mut dlq, &mut dlq_buf)?;
                    let image = sim.committed_image().ok_or_else(|| NcError::new("NC-E-INVARIANT", "a barrier left no committed image"))?;
                    let h: SavepointHeader = bytemuck::pod_read_unaligned(&image[..128]);
                    let mut all = DirtyBitmap::new(slot_count);
                    for domain_id in (0..args.slot_count).step_by(64) {
                        all.mark(domain_id);
                    }
                    store.merge_barrier(&mut [all]);
                    store.commit(
                        sim.state_table(),
                        &CommitHeader {
                            epoch_id: h.epoch_id,
                            ingress_record_offset: h.ingress_record_offset,
                            egress_record_offset: h.egress_record_offset,
                            dlq_record_offset: h.dlq_record_offset,
                            barrier_timestamp_ns: h.barrier_timestamp_ns,
                        },
                    )?;
                    epochs_committed += 1;
                    if args.stop_at_epoch == Some(h.epoch_id) {
                        break 'run StopReason::StopAtEpoch(h.epoch_id);
                    }
                }
            }
        }
        dlq.push(&dlq_buf)?;
        dlq_buf.clear();
    };
    Ok(RunReport {
        records_in,
        records_dlq,
        records_control,
        epochs_committed,
        last_epoch: sim.epoch(),
        last_tick: sim.current_tick(),
        state_root: sim.state_root(),
        stop,
    })
}

const USAGE: &str = "usage: nc-zoo run --in PATH --out PATH --dlq PATH --savepoint BASE --slots N [--stop-at-epoch E]\n\
       nc-zoo gen --seed S --slots N --boids B [--bugs M] --ticks T --checkpoint-every K --out FILE [--genesis-only]\n\
       nc-zoo layout-json";

fn parse_num(flag: &str, s: &str) -> Result<u64, NcError> {
    let t: String = s.chars().filter(|&c| c != '_').collect();
    let r = match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16),
        None => t.parse(),
    };
    r.map_err(|_| usage(format!("{flag} expects a non-negative integer, got {s:?}")))
}

fn parse_u32(flag: &str, s: &str) -> Result<u32, NcError> {
    u32::try_from(parse_num(flag, s)?).map_err(|_| usage(format!("{flag} {s} is too large")))
}

/// Parses `run` flags; every failure is a usage error (exit 64).
fn parse_run(args: &[String]) -> Result<RunArgs, NcError> {
    let (mut input, mut out, mut dlq, mut sp, mut slots, mut stop) = (None, None, None, None, None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| usage(format!("{flag} needs a value")));
        match flag.as_str() {
            "--in" => input = Some(PathBuf::from(val()?)),
            "--out" => out = Some(PathBuf::from(val()?)),
            "--dlq" => dlq = Some(PathBuf::from(val()?)),
            "--savepoint" => sp = Some(PathBuf::from(val()?)),
            "--slots" => slots = Some(parse_u32("--slots", &val()?)?),
            "--stop-at-epoch" => stop = Some(parse_num("--stop-at-epoch", &val()?)?),
            other => return Err(usage(format!("unknown flag {other}"))),
        }
    }
    let req = |o: Option<PathBuf>, f: &str| o.ok_or_else(|| usage(format!("{f} is required")));
    let a = RunArgs {
        input: req(input, "--in")?,
        out: req(out, "--out")?,
        dlq: req(dlq, "--dlq")?,
        savepoint: req(sp, "--savepoint")?,
        slot_count: slots.ok_or_else(|| usage("--slots is required"))?,
        stop_at_epoch: stop,
    };
    if a.slot_count == 0 || a.slot_count > MAX_SLOT_COUNT {
        return Err(usage(format!("--slots {} is outside 1..={MAX_SLOT_COUNT}", a.slot_count)));
    }
    if a.stop_at_epoch == Some(0) {
        return Err(usage("--stop-at-epoch must be > 0"));
    }
    Ok(a)
}

/// `gen`: writes the scenario stream to `--out`. The boids, the bugs, the harrier and the static
/// region must fit the slots: `64 + boids + bugs + 1 <= slots`, else a usage error.
// @spec NC-ZOO-ABI-010
fn gen_cmd(args: &[String]) -> Result<(), NcError> {
    let (mut seed, mut slots, mut boids, mut bugs, mut ticks, mut every, mut out, mut genesis_only) = (None, None, None, None, None, None, None, false);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--genesis-only" {
            genesis_only = true;
            continue;
        }
        let mut val = || it.next().cloned().ok_or_else(|| usage(format!("{flag} needs a value")));
        match flag.as_str() {
            "--seed" => seed = Some(parse_num("--seed", &val()?)?),
            "--slots" => slots = Some(parse_u32("--slots", &val()?)?),
            "--boids" => boids = Some(parse_u32("--boids", &val()?)?),
            "--bugs" => bugs = Some(parse_u32("--bugs", &val()?)?),
            "--ticks" => ticks = Some(parse_num("--ticks", &val()?)?),
            "--checkpoint-every" => every = Some(parse_num("--checkpoint-every", &val()?)?),
            "--out" => out = Some(PathBuf::from(val()?)),
            other => return Err(usage(format!("unknown flag {other}"))),
        }
    }
    let need = |present: bool, f: &str| if present { Ok(()) } else { Err(usage(format!("{f} is required"))) };
    need(seed.is_some(), "--seed")?;
    need(slots.is_some(), "--slots")?;
    need(boids.is_some(), "--boids")?;
    // A genesis has no tick count and no barriers (zoo-design.md section 9).
    need(genesis_only || ticks.is_some(), "--ticks")?;
    need(genesis_only || every.is_some(), "--checkpoint-every")?;
    need(out.is_some(), "--out")?;
    let sc = Scenario {
        seed: seed.unwrap_or(0),
        slot_count: slots.unwrap_or(0),
        boids: boids.unwrap_or(0),
        bugs: bugs.unwrap_or(0),
        ticks: ticks.unwrap_or(0),
        checkpoint_every: every.unwrap_or(0),
        genesis_only,
    };
    if !sc.fits() {
        return Err(usage(format!(
            "{STATIC_SLOTS} static slots + --boids {} + --bugs {} + 1 harrier exceed --slots {}",
            sc.boids, sc.bugs, sc.slot_count
        )));
    }
    let out = out.unwrap_or_default();
    std::fs::write(&out, generate_bytes(&sc)).map_err(|e| NcError::io(out.display(), e))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn stop_name(s: StopReason) -> &'static str {
    match s {
        StopReason::EndOfInput => "end_of_input",
        StopReason::EndOfStream => "end_of_stream",
        StopReason::StopAtEpoch(_) => "stop_at_epoch",
        StopReason::Error => "error",
    }
}

fn json_line(code: &str, rep: Option<&RunReport>, err: Option<&NcError>, elapsed_ns: u128) -> String {
    let (ri, rd, rc, ec, le, lt, root, stop) = match (rep, err.and_then(|e| e.report.as_deref())) {
        (Some(r), _) => (r.records_in, r.records_dlq, r.records_control, r.epochs_committed, r.last_epoch, r.last_tick, r.state_root, stop_name(r.stop)),
        (None, Some(r)) => (r.records_in, r.records_dlq, r.records_control, r.epochs_committed, r.last_epoch, 0, [0; 32], "error"),
        (None, None) => (0, 0, 0, 0, 0, 0, [0; 32], if err.is_some() { "error" } else { "end_of_input" }),
    };
    format!(
        "{{\"code\":\"{code}\",\"records_in\":{ri},\"records_dlq\":{rd},\"records_control\":{rc},\"epochs_committed\":{ec},\"last_epoch\":{le},\"last_tick\":{lt},\"state_root\":\"{}\",\"stop\":\"{stop}\",\"elapsed_ns\":{elapsed_ns}}}",
        hex(&root)
    )
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    match (payload.downcast_ref::<&str>(), payload.downcast_ref::<String>()) {
        (Some(s), _) => s.to_string(),
        (_, Some(s)) => s.clone(),
        _ => "non-string panic payload".to_string(),
    }
}

/// `run | gen | layout-json`; returns the process exit code. Every failure prints one JSON stop
/// line on stderr; `run` prints one on success as well.
// @spec NC-ZOO-ABI-007, NC-ZOO-CONF-001
pub fn main_with_args(args: &[String]) -> i32 {
    let t = Instant::now();
    let dispatched = catch_unwind(AssertUnwindSafe(|| match args.first().map(String::as_str) {
        Some("run") => parse_run(&args[1..]).and_then(|a| run(&a)).map(Some),
        Some("gen") => gen_cmd(&args[1..]).map(|_| None),
        Some("layout-json") if args.len() == 1 => {
            println!("{}", crate::layout::layout_json());
            Ok(None)
        }
        _ => Err(usage(USAGE)),
    }));
    let elapsed = t.elapsed().as_nanos();
    match dispatched {
        Ok(Ok(rep)) => {
            if rep.is_some() || args.first().map(String::as_str) == Some("run") {
                eprintln!("{}", json_line("NC-OK", rep.as_ref(), None, elapsed));
            }
            0
        }
        Ok(Err(e)) => {
            eprintln!("nc-zoo: {e}");
            eprintln!("{}", json_line(e.code, None, Some(&e), elapsed));
            e.exit_code
        }
        Err(payload) => {
            let e = NcError::new("NC-E-INVARIANT", panic_message(payload.as_ref()));
            eprintln!("nc-zoo: panic: {}", e.detail);
            eprintln!("{}", json_line(e.code, None, Some(&e), elapsed));
            e.exit_code
        }
    }
}
