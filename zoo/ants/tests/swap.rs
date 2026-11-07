//! The `[H]` hot-swap `basic` → `berserker` (ants-design §8, §10.1).
mod common;
use common::*;
use nanocrick::abi::status;
use nanocrick::WireRecord;
use nc_ants::command::spawn_record;
use nc_ants::consts::{Params, RuleSet};
use nc_ants::zoo::{HeadlessOpts, Zoo};
use std::sync::{Arc, Mutex};

fn p() -> Params {
    let mut p = params(2_000);
    p.checkpoint_every = 3;
    p
}

fn log(dir: &std::path::Path) -> Vec<WireRecord> {
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

fn read(z: &Zoo, f: &str) -> Vec<u8> {
    std::fs::read(z.dir.join(f)).unwrap_or_default()
}

// @spec NC-ZOO-ANTS-SWAP-001
#[test]
fn a_hot_swap_request_ends_input_after_the_next_checkpoint() {
    let p = p();
    let z = Arc::new(fresh_zoo("swap-req", &p, 4));
    z.controls.pause();
    let z2 = z.clone();
    let h = std::thread::spawn(move || z2.run_headless(HeadlessOpts { ticks: Some(12), ..HeadlessOpts::default() }).unwrap());
    // Pause after tick 4 (mid-epoch 2), request the swap while paused.
    loop {
        assert!(z.controls.wait_quiescent());
        if z.controls.frames().with_newest(|t, _| t).unwrap_or(0) >= 4 {
            break;
        }
        z.controls.resume();
        z.controls.pause();
    }
    assert!(z.controls.hot_swap());
    assert!(!z.controls.hot_swap(), "ignored while a swap is pending");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(z.controls.is_quiescent(), "nothing flows while paused");
    z.controls.resume();
    let r = h.join().unwrap();
    assert_eq!((r.rules, r.ticks, r.last_epoch), (RuleSet::Berserker, 12, 4));
    assert!(!z.controls.hot_swap(), "ignored under berserker");
    // The first pipeline's input ended right after CHECKPOINT 2 (tick 6): the new pipeline's first
    // frame follows it with no END_OF_STREAM in between.
    let l = log(&z.dir);
    let cp2 = l.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 2).unwrap();
    assert_eq!((l[cp2 + 1].status_flag, l[cp2 + 1].sequence_id), (status::TICK, 7));
    assert!(l.iter().all(|r| r.status_flag != status::END_OF_STREAM));
}

// @spec NC-ZOO-ANTS-SWAP-002, NC-ZOO-ANTS-SWAP-003, NC-ZOO-ANTS-SWAP-004
#[test]
fn the_swap_rewrites_the_manifest_restores_epoch_e_untouched_and_sees_zero_slack() {
    let p = p();
    let z = fresh_zoo("swap-files", &p, 4);
    let before: Arc<Mutex<Option<(Vec<u8>, Vec<u8>, Vec<u8>)>>> = Arc::default();
    let first_tick: Arc<Mutex<Option<(u64, bool, Vec<u8>, Vec<u8>, String)>>> = Arc::default();
    let (b2, f2) = (before.clone(), first_tick.clone());
    let dir = z.dir.clone();
    let r = z
        .run_headless(HeadlessOpts {
            ticks: Some(9),
            swap_at: Some(2),
            between_runs: Some(Box::new(move |z: &Zoo| {
                *b2.lock().unwrap() = Some((read(z, "ants.a"), read(z, "ants.b"), read(z, "manifest")));
            })),
            probe_after_swap: Some(Box::new(move |tick, prev| {
                let mut f = f2.lock().unwrap();
                if f.is_none() {
                    let zero = prev[1..].iter().all(|a| a.rage == 0 && a.swarm_bias == 0);
                    let rd = |n: &str| std::fs::read(dir.join(n)).unwrap();
                    *f = Some((tick, zero, rd("ants.a"), rd("ants.b"), String::from_utf8(rd("manifest")).unwrap()));
                }
            })),
            ..HeadlessOpts::default()
        })
        .unwrap();
    assert_eq!((r.rules, r.ticks, r.last_epoch), (RuleSet::Berserker, 9, 3));
    let (a, b, m) = before.lock().unwrap().take().unwrap();
    assert!(String::from_utf8(m).unwrap().contains("rules=basic\n"), "manifest still basic when the first run returns");
    let (tick, zero, a2, b2, m2) = first_tick.lock().unwrap().take().unwrap();
    assert_eq!(tick, 7);
    assert!(m2.ends_with("rules=berserker\n"), "manifest rewritten before the new pipeline runs");
    assert!(zero, "bytes 40..48 are zero in every ant slot of the first berserker tick-start copy");
    assert!(!a.is_empty() && !b.is_empty());
    assert!(a == a2 && b == b2, "ants.a and ants.b are byte-identical before and after the restore");
    assert_eq!(nanocrick::savepoint::verify(&z.dir.join("ants.b")).unwrap().epoch_id, 2);
    assert_eq!(std::fs::read_to_string(z.dir.join("manifest")).unwrap(), Params { rules: RuleSet::Berserker, ..p }.manifest_text());
}

// @spec NC-ZOO-ANTS-SWAP-005
#[test]
fn a_swapped_run_agrees_with_basic_up_to_the_swap_epoch() {
    let p = p();
    let e = 3;
    for k in 1..=e {
        let z = fresh_zoo("swap-eq", &p, 0);
        z.run_headless(HeadlessOpts { swap_at: Some(e), stop_at_epoch: Some(k), ..HeadlessOpts::default() }).unwrap();
        assert!(export(&z.dir) == export_at(&p, k), "epoch {k}");
    }
    // Every savepoint basic commits has zero slack bytes 40..64 in every ant slot.
    for k in 1..=e {
        let img = export_at(&p, k);
        let region = slot_region(&img, p.slot_count());
        assert!(region.chunks(64).skip(1).all(|s| s[40..64].iter().all(|&b| b == 0)), "epoch {k}");
    }
    // After the swap the timeline is berserker's (nests close enough for the colonies to meet).
    let p = Params { arena_w_mm: 200_000, ..p };
    let z = fresh_zoo("swap-after", &p, 0);
    let r = z.run_headless(HeadlessOpts { swap_at: Some(1), stop_at_epoch: Some(3), ..HeadlessOpts::default() }).unwrap();
    assert_eq!((r.rules, r.last_epoch), (RuleSet::Berserker, 3));
    assert!(export(&z.dir) != export_at(&p, 3));
}

// @spec NC-ZOO-ANTS-SWAP-006
#[test]
fn headless_swap_at_reports_berserker_and_the_resume_time() {
    let p = p();
    let z = fresh_zoo("swap-json", &p, 4);
    let r = z.run_headless(HeadlessOpts { ticks: Some(9), swap_at: Some(2), ..HeadlessOpts::default() }).unwrap();
    assert_eq!(r.rules, RuleSet::Berserker);
    assert!(r.swap_resume_ns.is_some());
    let j = r.json();
    assert!(j.contains("\"rules\":\"berserker\"") && j.contains("\"swap_resume_ns\":"), "{j}");
    // The DVR ring survives the swap: epochs before and after it.
    let ring = z.controls.dvr().lock().unwrap();
    let epochs: Vec<u64> = (0..ring.len()).map(|k| ring.get(k).0).collect();
    assert_eq!(epochs, vec![1, 2, 3]);
}

// @spec NC-ZOO-ANTS-SWAP-007
#[test]
fn commands_queued_across_the_swap_open_the_new_pipelines_first_frame() {
    let p = p();
    let z = fresh_zoo("swap-cmds", &p, 0);
    z.run_headless(HeadlessOpts {
        ticks: Some(7),
        swap_at: Some(2),
        between_runs: Some(Box::new(|z: &Zoo| {
            z.controls.queue_command(spawn_record(2_040, 50, 50, 1, 5, (50, 50)));
            z.controls.queue_command(spawn_record(2_041, 60, 60, 0, 6, (60, 60)));
        })),
        ..HeadlessOpts::default()
    })
    .unwrap();
    let l = log(&z.dir);
    let cp2 = l.iter().position(|r| r.status_flag == status::CHECKPOINT && r.sequence_id == 2).unwrap();
    assert_eq!((l[cp2 + 1].domain_id, l[cp2 + 2].domain_id), (2_040, 2_041));
    assert_eq!((l[cp2 + 3].status_flag, l[cp2 + 3].sequence_id), (status::TICK, 7));
    let img = export(&z.dir);
    let _ = img;
}
