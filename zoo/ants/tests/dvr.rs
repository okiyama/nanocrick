//! The DVR ring, scrubbing and forks (ants-design §7, §10.1).
mod common;
use common::*;
use nanocrick::abi::status;
use nanocrick::{StateTable, TickHandler, WireRecord};
use nc_ants::command::spawn_record;
use nc_ants::consts::{Params, RuleSet};
use nc_ants::rules::AntRules;
use nc_ants::zoo::{HeadlessOpts, HeadlessReport, Zoo};
use std::sync::Arc;

/// Runs `z` headless in a thread (stop at epoch `k`); returns the join handle.
fn spawn_run(z: Arc<Zoo>, k: Option<u64>, ticks: Option<u64>) -> std::thread::JoinHandle<HeadlessReport> {
    std::thread::spawn(move || z.run_headless(HeadlessOpts { stop_at_epoch: k, ticks, ..HeadlessOpts::default() }).unwrap())
}

fn p() -> Params {
    let mut p = params(1_500);
    p.rules = RuleSet::Berserker;
    p.checkpoint_every = 3;
    p
}

/// Pauses, then single-steps frames until the ring holds `entries` entries (or the run ends).
fn pause_at_entries(z: &Zoo, entries: usize) -> bool {
    loop {
        if !z.controls.wait_quiescent() {
            return false;
        }
        if z.controls.dvr().lock().unwrap().len() >= entries {
            return true;
        }
        z.controls.resume();
        z.controls.pause();
    }
}

// @spec NC-ZOO-ANTS-DVR-001
#[test]
fn the_ring_holds_the_committed_slot_regions_and_drops_the_oldest() {
    let p = p();
    let sc = p.slot_count();
    let z = fresh_zoo("dvr-ring", &p, 3);
    run_to_epoch(&z, 5);
    let ring = z.controls.dvr().lock().unwrap();
    assert_eq!(ring.len(), 3);
    for (k, epoch) in [(0usize, 3u64), (1, 4), (2, 5)] {
        let (e, t, bytes) = ring.get(k);
        assert_eq!((e, t), (epoch, epoch * 3));
        assert!(bytes == slot_region(&export_at(&p, epoch), sc), "entry {k} is the export at epoch {epoch}");
    }
    // Depth 0 disables the ring.
    let z = fresh_zoo("dvr-off", &p, 0);
    run_to_epoch(&z, 2);
    assert_eq!(z.controls.dvr().lock().unwrap().len(), 0);
}

// @spec NC-ZOO-ANTS-DVR-002
#[test]
fn the_cursor_moves_only_while_paused_and_quiescent_and_stops_at_the_ends() {
    let p = p();
    let z = Arc::new(fresh_zoo("dvr-cursor", &p, 4));
    assert_eq!(z.controls.step_back(), None, "not running");
    z.controls.pause();
    assert_eq!(z.controls.step_back(), None, "pause requested, not yet quiescent");
    let h = spawn_run(z.clone(), None, Some(40));
    assert!(pause_at_entries(&z, 3));
    let n = z.controls.dvr().lock().unwrap().len();
    assert_eq!(z.controls.dvr_cursor(), Some(n - 1), "the cursor starts at the newest entry");
    assert_eq!(z.controls.step_forward(), Some(n - 1), "stops at the newest");
    assert_eq!(z.controls.step_back(), Some(n - 2));
    for _ in 0..10 {
        z.controls.step_back();
    }
    assert_eq!(z.controls.dvr_cursor(), Some(0), "stops at the oldest");
    for _ in 0..10 {
        z.controls.step_forward();
    }
    assert_eq!(z.controls.dvr_cursor(), Some(n - 1));
    z.controls.resume();
    assert_eq!(z.controls.step_back(), None, "ignored once resumed");
    h.join().unwrap();
}

/// Slots of the export at the barrier after a fork from entry `k`, and the reference computed
/// by loading that entry and running the same ticks.
// @spec NC-ZOO-ANTS-DVR-004
#[test]
fn resuming_from_an_older_entry_forks_the_timeline_from_it() {
    let p = p();
    let sc = p.slot_count();
    let z = Arc::new(fresh_zoo("dvr-fork", &p, 8));
    z.controls.pause();
    let h = spawn_run(z.clone(), Some(4), None);
    assert!(pause_at_entries(&z, 3)); // epochs 1, 2, 3 captured; paused after tick 9
    assert_eq!(z.controls.dvr().lock().unwrap().len(), 3);
    z.controls.step_back();
    z.controls.step_back();
    assert_eq!(z.controls.dvr_cursor(), Some(0));
    let snap = {
        let ring = z.controls.dvr().lock().unwrap();
        let (e, _, b) = ring.get(0);
        assert_eq!(e, 1);
        b.to_vec()
    };
    z.controls.resume();
    let r = h.join().unwrap();
    assert_eq!(r.last_epoch, 4);
    {
        let ring = z.controls.dvr().lock().unwrap();
        let epochs: Vec<u64> = (0..ring.len()).map(|k| ring.get(k).0).collect();
        assert_eq!(epochs, vec![1, 4], "entries newer than the fork point are discarded");
    }
    // Reference: load entry 0 and run the three ticks of epoch 4.
    let t = StateTable::new(sc);
    t.load(&snap);
    let bytes = sc as usize * 64;
    let mut rules = AntRules::new(RuleSet::Berserker, p.consts(), sc, 3, Arc::new(std::sync::Mutex::new(nc_ants::dvr::DvrRing::new(0, bytes))), Arc::new(nc_ants::frames::Frames::new(bytes)));
    for tick in 10..=12 {
        rules.on_tick(tick, 0, &t);
    }
    assert!(slot_region(&export(&z.dir), sc) == &t.as_bytes()[..bytes], "the barrier commits the forked state");
    assert!(slot_region(&export(&z.dir), sc) != slot_region(&export_at(&p, 4), sc), "the fork differs from the unforked timeline");
}

// @spec NC-ZOO-ANTS-DVR-005
#[test]
fn the_first_frame_after_a_fork_carries_no_command() {
    let p = p();
    let z = Arc::new(fresh_zoo("dvr-cmd", &p, 8));
    z.controls.pause();
    let h = spawn_run(z.clone(), Some(4), None);
    assert!(pause_at_entries(&z, 2));
    z.controls.step_back();
    z.controls.queue_command(spawn_record(1_600, 10, 10, 0, 1, (10, 10)));
    z.controls.resume();
    h.join().unwrap();
    let log: Vec<WireRecord> = bytemuck::pod_collect_to_vec(&std::fs::read(z.dir.join("ingress.bin")).unwrap());
    let cmd = log.iter().position(|r| r.status_flag == status::NORMAL && r.domain_id == 1_600).expect("command logged");
    assert_eq!(log[cmd - 1].status_flag, status::TICK, "the command waits for the frame after the fork's first frame");
    let first_after = log[..cmd - 1].iter().rposition(|r| r.status_flag == status::CHECKPOINT).unwrap();
    assert_eq!(cmd - 1, first_after + 1, "exactly one frame (a bare TICK) precedes the command");
}

// @spec NC-ZOO-ANTS-DVR-006
#[test]
fn pausing_and_scrubbing_back_to_the_newest_entry_changes_nothing() {
    let p = p();
    for k in 1..=5 {
        let z = Arc::new(fresh_zoo("dvr-scrub", &p, 8));
        z.controls.pause();
        let h = spawn_run(z.clone(), Some(k), None);
        let mut danced = false;
        loop {
            if !z.controls.wait_quiescent() {
                break;
            }
            if !danced && z.controls.dvr().lock().unwrap().len() >= 2 {
                z.controls.step_back();
                z.controls.step_forward();
                danced = true;
                z.controls.resume();
                continue;
            }
            z.controls.resume();
            if !danced {
                z.controls.pause();
            }
        }
        h.join().unwrap();
        assert_eq!(danced, k > 2, "epoch {k}");
        assert!(export(&z.dir) == export_at(&p, k), "epoch {k}");
    }
}
