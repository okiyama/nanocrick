//! `AntSource`: initial records, frames, the ingress log, seek and continuation (ants-design §5.2).
mod common;
use common::*;
use nanocrick::abi::{status, NC_WIRE_RECORD_SIZE};
use nanocrick::prelude::*;
use nc_ants::command::{spawn_record, CMD_SET_RULES, CMD_SPAWN};
use nc_ants::consts::Params;
use nc_ants::controls::Controls;
use nc_ants::prng::SplitMix64;
use nc_ants::slots::{default_world, LAYOUT_ANT_COMMAND};
use nc_ants::source::{last_logged_tick, AntSource, SourceOpts};
use nc_ants::zoo::Zoo;
use std::path::Path;

fn zero() -> WireRecord {
    <WireRecord as bytemuck::Zeroable>::zeroed()
}

fn open(dir: &Path, p: &Params, last_tick: Option<u64>) -> (AntSource, Controls) {
    let z = Zoo::new(dir, *p, 0);
    let c = z.controls.clone();
    (AntSource::open(&dir.join("ingress.bin"), p, c.clone(), SourceOpts { last_tick, ..SourceOpts::default() }).unwrap(), c)
}

/// Pulls until the source returns 0; returns every record and the per-pull counts.
fn drain(s: &mut AntSource, bufsize: usize) -> (Vec<WireRecord>, Vec<Vec<WireRecord>>) {
    let mut buf = vec![zero(); bufsize];
    let mut all = Vec::new();
    let mut pulls = Vec::new();
    loop {
        let n = s.pull(&mut buf).unwrap();
        if n == 0 {
            return (all, pulls);
        }
        all.extend_from_slice(&buf[..n]);
        pulls.push(buf[..n].to_vec());
    }
}

fn log_records(dir: &Path) -> Vec<WireRecord> {
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

fn initial_oracle(p: &Params) -> Vec<WireRecord> {
    let w = default_world(p.tick_hz);
    let mut out = vec![nc_ants::command::set_rules_record(&w)];
    let mut r = SplitMix64(p.seed);
    let c = p.consts();
    let big_r = i64::from(w.nest_radius_mm);
    for i in 1..=p.ants {
        let colony = (i - 1) & 1;
        let nest = c.nest(colony);
        let (u1, u2, u3) = (r.next(), r.next(), r.next());
        let x = (i64::from(nest.0) + (u1 % (2 * big_r as u64 + 1)) as i64 - big_r).clamp(0, i64::from(c.arena_w_mm) - 1);
        let y = (i64::from(nest.1) + (u2 % (2 * big_r as u64 + 1)) as i64 - big_r).clamp(0, i64::from(c.arena_h_mm) - 1);
        out.push(spawn_record(i, x as i32, y as i32, colony, u3 as u32, nest));
    }
    for (k, r) in out.iter_mut().enumerate() {
        r.sequence_id = k as u64;
    }
    out
}

// @spec NC-ZOO-ANTS-SIM-020
#[test]
fn a_fresh_log_starts_with_set_rules_and_one_spawn_per_ant() {
    let dir = scratch("src-init");
    let mut p = params(300);
    p.arena_w_mm = 150_000; // nests near the walls, so clamping happens
    p.tick_hz = 30;
    let (mut s, _) = open(&dir, &p, Some(0));
    s.seek(0).unwrap();
    let (all, _) = drain(&mut s, 64);
    let want = initial_oracle(&p);
    assert_eq!(all.len(), want.len());
    assert_eq!(all, want);
    assert_eq!(all[0].category_code, CMD_SET_RULES);
    assert_eq!((all[0].primary_value as u64 >> 32) as u32, 1000 / 30, "dt_ms = 1000 / tick_hz");
    assert!(all[1..].iter().all(|r| r.category_code == CMD_SPAWN));
}

// @spec NC-ZOO-ANTS-SIM-021
#[test]
fn frames_carry_queued_commands_then_tick_then_due_checkpoint() {
    let dir = scratch("src-frames");
    let p = params(3); // checkpoint_every 4
    let (mut s, c) = open(&dir, &p, Some(9));
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 4096];
    let n = s.pull(&mut buf).unwrap();
    assert_eq!(n, 5, "initial records then TICK 1 end the first pull");
    assert_eq!(buf[4].status_flag, status::TICK);
    c.queue_command(spawn_record(10, 1, 1, 0, 1, (1, 1)));
    c.queue_command(spawn_record(11, 1, 1, 1, 1, (1, 1)));
    let (_, pulls) = drain(&mut s, 4096);
    let tick_ns = 1_000_000_000 / 20;
    let mut t = 2u64;
    for (k, pull) in pulls.iter().enumerate() {
        let mut recs = pull.as_slice();
        if k == 0 {
            assert_eq!(recs.len() >= 2, true);
            assert_eq!((recs[0].domain_id, recs[1].domain_id), (10, 11), "queued commands open the next frame");
            recs = &recs[2..];
        }
        assert_eq!(recs[0].status_flag, status::TICK);
        assert_eq!((recs[0].sequence_id, recs[0].timestamp_ns), (t, t * tick_ns));
        if t % 4 == 0 {
            assert_eq!(recs.len(), 2, "TICK {t} and its CHECKPOINT end one pull");
            assert_eq!(recs[1].status_flag, status::CHECKPOINT);
            assert_eq!((recs[1].sequence_id, recs[1].timestamp_ns), (t / 4, t * tick_ns));
        } else {
            assert_eq!(recs.len(), 1);
        }
        t += 1;
    }
    assert_eq!(t, 10, "input ends after TICK 9");
    // Control records carry zero in every field of the control zero-list and no CRC.
    for r in log_records(&dir).iter().filter(|r| r.status_flag != status::NORMAL) {
        assert!(r.layout_id == 0 && r.domain_id == 0 && r.category_code == 0 && r.primary_value == 0 && r.secondary_value == 0);
        assert!(r.payload.iter().all(|&b| b == 0) && r.record_flags == 0 && r.op_scratch == [0; 16]);
    }
}

// @spec NC-ZOO-ANTS-SIM-022
#[test]
fn every_record_is_in_the_log_before_pull_returns_it() {
    let dir = scratch("src-log");
    let p = params(200);
    let (mut s, _) = open(&dir, &p, Some(12));
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 37];
    let mut returned = Vec::new();
    loop {
        let n = s.pull(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        returned.extend_from_slice(&buf[..n]);
        assert_eq!(log_records(&dir), returned, "the log holds exactly what was returned");
    }
}

// @spec NC-ZOO-ANTS-SIM-023
#[test]
fn seek_replays_continues_or_refuses() {
    let dir = scratch("src-seek");
    let p = params(10);
    let (mut s, _) = open(&dir, &p, Some(6));
    s.seek(0).unwrap();
    let (full, _) = drain(&mut s, 4096);
    drop(s);
    let len = full.len() as u64;
    // Below the log length: the logged records from i on, then generation.
    let (mut s, _) = open(&dir, &p, Some(8));
    s.seek(3).unwrap();
    let (got, _) = drain(&mut s, 4096);
    assert_eq!(&got[..full.len() - 3], &full[3..]);
    let t: Vec<u64> = got[full.len() - 3..].iter().filter(|r| r.status_flag == status::TICK).map(|r| r.sequence_id).collect();
    assert_eq!(t, vec![7, 8]);
    // Above the log length: the next pull returns 0.
    let dir2 = scratch("src-seek2");
    std::fs::copy(dir.join("ingress.bin"), dir2.join("ingress.bin")).unwrap();
    let (mut s, _) = open(&dir2, &p, Some(8));
    let l = log_records(&dir2).len() as u64;
    s.seek(l + 1).unwrap();
    let mut buf = vec![zero(); 16];
    assert_eq!(s.pull(&mut buf).unwrap(), 0);
    // Equal to it: generation at once.
    let (mut s, _) = open(&dir2, &p, Some(9));
    s.seek(l).unwrap();
    let n = s.pull(&mut buf).unwrap();
    assert!(n >= 1 && buf[0].sequence_id == 9 && buf[0].status_flag == status::TICK, "{:?}", &buf[..n]);
    let _ = len;
}

/// The uninterrupted log of `p` up to tick `last`.
fn reference_log(p: &Params, last: u64) -> Vec<WireRecord> {
    let dir = scratch("src-ref");
    let (mut s, _) = open(&dir, p, Some(last));
    s.seek(0).unwrap();
    drain(&mut s, 4096);
    log_records(&dir)
}

// @spec NC-ZOO-ANTS-SIM-023
#[test]
fn generation_continues_a_cut_log() {
    let p = params(50);
    let want = reference_log(&p, 9);
    let ticks: Vec<usize> = (0..want.len()).filter(|&k| want[k].status_flag == status::TICK).collect();
    // Cut inside the initial records, at the end of them, right after a due TICK (no CHECKPOINT),
    // after a CHECKPOINT and after a plain TICK.
    let due = ticks[3]; // TICK 4
    let cuts = [0usize, 1, 17, 50, 51, due + 1, due + 2, ticks[4] + 1];
    for cut in cuts {
        let dir = scratch("src-cut");
        let bytes: &[u8] = bytemuck::cast_slice(&want[..cut]);
        std::fs::write(dir.join("ingress.bin"), bytes).unwrap();
        let (mut s, _) = open(&dir, &p, Some(9));
        s.seek(cut as u64).unwrap();
        drain(&mut s, 4096);
        assert_eq!(log_records(&dir), want, "cut at {cut}");
    }
}

// @spec NC-ZOO-ANTS-SIM-024
#[test]
fn opening_truncates_a_partial_trailing_record() {
    let p = params(5);
    let want = reference_log(&p, 2);
    let dir = scratch("src-trunc");
    let mut bytes = bytemuck::cast_slice::<WireRecord, u8>(&want[..4]).to_vec();
    bytes.extend_from_slice(&[0xAB; 77]);
    std::fs::write(dir.join("ingress.bin"), &bytes).unwrap();
    let (s, _) = open(&dir, &p, Some(2));
    assert_eq!(std::fs::metadata(dir.join("ingress.bin")).unwrap().len(), 4 * NC_WIRE_RECORD_SIZE as u64);
    drop(s);
    assert_eq!(last_logged_tick(&dir.join("ingress.bin")).unwrap(), None);
    let (mut s, _) = open(&dir, &p, Some(2));
    s.seek(4).unwrap();
    drain(&mut s, 4096);
    assert_eq!(log_records(&dir), want);
    assert_eq!(last_logged_tick(&dir.join("ingress.bin")).unwrap(), Some(2));
}

// @spec NC-ZOO-ANTS-SIM-027
#[test]
fn command_records_have_the_zoo_layout_index_sequence_ids_and_zero_reserved_fields() {
    let dir = scratch("src-cmd");
    let p = params(20);
    let (mut s, c) = open(&dir, &p, Some(5));
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 4096];
    s.pull(&mut buf).unwrap();
    // Viewer commands, one with garbage in the fields the source owns.
    let mut v = spawn_record(30, 5, 5, 1, 9, (5, 5));
    v.sequence_id = 999;
    v.timestamp_ns = 1234;
    c.queue_command(v);
    c.frames().publish(1, &vec![0u8; p.slot_count() as usize * 64]);
    assert_eq!(c.spawn(0, 1_000, 2_000), 64);
    drain(&mut s, 4096);
    let log = log_records(&dir);
    let mut cmds = 0;
    for (k, r) in log.iter().enumerate() {
        if r.status_flag == status::NORMAL {
            cmds += 1;
            assert_eq!((r.layout_id, r.sequence_id, r.timestamp_ns, r.record_flags), (LAYOUT_ANT_COMMAND, k as u64, 0, 0), "record {k}");
            assert_eq!((r.op_scratch, r.dlq_op_index, r.dlq_reason, r.record_crc32), ([0; 16], 0, 0, 0));
            let defined = if r.category_code == CMD_SPAWN { 8 } else { 32 };
            assert!(r.payload[defined..].iter().all(|&b| b == 0), "record {k}");
        }
    }
    assert!(cmds > 21 + 1, "the viewer commands were logged");
}
