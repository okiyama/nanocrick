//! Determinism and restore by per-epoch comparison (petri-design §8.1, ants-design §10.1).
mod common;
use common::*;
use nc_petri::consts::Params;
use nc_petri::zoo::{RunOpts, Zoo};

fn p() -> Params {
    let mut p = params(64, 36);
    p.weather = 8;
    p.longevity = 300;
    p.photosynthesis = 5;
    p
}

// @spec NC-ZOO-PETRI-SIM-043
#[test]
fn two_fresh_runs_agree_at_every_epoch() {
    let p = p();
    for k in 1..=6 {
        assert!(export_at(&p, k) == export_at(&p, k), "epoch {k}");
    }
    let mut q = p;
    q.seed = 8;
    assert!(export_at(&p, 4) != export_at(&q, 4), "the seed matters");
}

// @spec NC-ZOO-PETRI-SIM-044
#[test]
fn a_run_resumed_after_stop_at_epoch_agrees_with_the_uninterrupted_run() {
    let p = p();
    let e = 2;
    for k in 3..=6 {
        let z = fresh_zoo("resume", &p);
        run_to_epoch(&z, e);
        let dir = z.dir.clone();
        drop(z);
        let r = run_to_epoch(&Zoo::new(&dir, p), k);
        assert_eq!(r.last_epoch, k);
        assert!(export(&dir) == export_at(&p, k), "epoch {k}");
    }
}

// @spec NC-ZOO-PETRI-SIM-045
#[test]
fn a_run_ended_between_barriers_restarts_to_the_same_state() {
    let mut p = p(); // checkpoint_every 8
    p.longevity = 20; // deaths within the run
    let ticks = |t| RunOpts { ticks: Some(t), ..RunOpts::default() };
    let z = fresh_zoo("between", &p);
    let a = z.run_headless(ticks(21)).unwrap();
    assert_eq!((a.ticks, a.last_epoch), (21, 2));
    let dir = z.dir.clone();
    drop(z);
    let b = Zoo::new(&dir, p).run_headless(ticks(30)).unwrap();
    let c = fresh_zoo("between-ref", &p).run_headless(ticks(30)).unwrap();
    assert_eq!((b.ticks, b.state_root, b.live, b.remains), (c.ticks, c.state_root, c.live, c.remains));
    assert!(c.live > 0 && c.remains > 0);
}

// @spec NC-ZOO-PETRI-SIM-044, NC-ZOO-PETRI-SIM-040
#[test]
fn logs_cut_after_a_due_tick_or_inside_seeds_resume_to_the_uninterrupted_exports() {
    let p = p();
    // A reference run with ten viewer seeds in its first frame.
    let seeded = |z: &Zoo, k: u64| {
        for x in 20..30 {
            z.controls.seed(x, 20);
        }
        run_to_epoch(z, k);
    };
    let reference = fresh_zoo("cut-ref", &p);
    seeded(&reference, 3);
    let full = log(&reference.dir);
    let want = export(&reference.dir);
    // Cut after TICK 16 (due for CHECKPOINT 2), with epoch 1 committed.
    let due = full.iter().position(|r| r.status_flag == nanocrick::abi::status::TICK && r.sequence_id == 16).unwrap();
    let z = fresh_zoo("cut-due", &p);
    seeded(&z, 1);
    std::fs::write(z.dir.join("ingress.bin"), bytemuck::cast_slice::<nanocrick::WireRecord, u8>(&full[..due + 1])).unwrap();
    let dir = z.dir.clone();
    drop(z);
    run_to_epoch(&Zoo::new(&dir, p), 3);
    assert!(export(&dir) == want, "the completion rule");
    // Cut inside the seeds of the first frame (after 4 of 10).
    let first = full.iter().position(|r| r.status_flag == nanocrick::abi::status::NORMAL).unwrap();
    let z = fresh_zoo("cut-seeds", &p);
    std::fs::write(z.dir.join("ingress.bin"), bytemuck::cast_slice::<nanocrick::WireRecord, u8>(&full[..first + 4])).unwrap();
    // The six commands that were not logged are queued again (as the same records).
    let dir = z.dir.clone();
    drop(z);
    let z = Zoo::new(&dir, p);
    for r in &full[first + 4..first + 10] {
        z.controls.queue_command(*r);
    }
    run_to_epoch(&z, 3);
    assert!(export(&dir) == want, "a frame cut inside its seeds continues");
}
