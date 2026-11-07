//! Determinism and restore (ants-design §10.1, per-epoch comparison).
mod common;
use common::*;
use nanocrick::abi::status;
use nanocrick::WireRecord;
use nc_ants::consts::RuleSet;
use nc_ants::zoo::{HeadlessOpts, Zoo};

// @spec NC-ZOO-ANTS-SIM-025
#[test]
fn two_fresh_runs_agree_at_every_epoch() {
    for rules in [RuleSet::Basic, RuleSet::Berserker] {
        let mut p = params(2_000);
        p.rules = rules;
        for k in 1..=4 {
            let a = export_at(&p, k);
            let b = export_at(&p, k);
            assert!(a == b, "{rules:?} epoch {k}");
        }
        let mut q = p;
        q.seed = 8;
        assert!(export_at(&p, 2) != export_at(&q, 2), "the seed matters");
    }
}

// @spec NC-ZOO-ANTS-SIM-026
#[test]
fn a_run_resumed_after_stop_at_epoch_agrees_with_the_uninterrupted_run() {
    let mut p = params(2_000);
    p.rules = RuleSet::Berserker;
    let e = 2;
    for k in 3..=5 {
        let z = fresh_zoo("resume", &p, 0);
        run_to_epoch(&z, e);
        let dir = z.dir.clone();
        drop(z);
        let z2 = Zoo::new(&dir, p, 0);
        let r = run_to_epoch(&z2, k);
        assert_eq!(r.last_epoch, k);
        assert!(export(&dir) == export_at(&p, k), "epoch {k}");
    }
}

// @spec NC-ZOO-ANTS-SIM-026, NC-ZOO-ANTS-SIM-023
#[test]
fn a_run_ended_between_barriers_restarts_to_the_same_frame() {
    let p = params(2_000); // checkpoint_every 4
    let z = fresh_zoo("between", &p, 0);
    let a = z.run_headless(HeadlessOpts { ticks: Some(10), ..HeadlessOpts::default() }).unwrap();
    assert_eq!((a.ticks, a.last_epoch), (10, 2));
    let dir = z.dir.clone();
    drop(z);
    let b = Zoo::new(&dir, p, 0).run_headless(HeadlessOpts { ticks: Some(10), ..HeadlessOpts::default() }).unwrap();
    assert_eq!(b.ticks, 10);
    assert_eq!(a.state_root, b.state_root, "replaying ticks 9 and 10 reproduces the frame");
    let c = fresh_zoo("between-ref", &p, 0).run_headless(HeadlessOpts { ticks: Some(10), ..HeadlessOpts::default() }).unwrap();
    assert_eq!(a.state_root, c.state_root);
}

fn log(dir: &std::path::Path) -> Vec<WireRecord> {
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

// @spec NC-ZOO-ANTS-SIM-026, NC-ZOO-ANTS-SIM-023
#[test]
fn cut_logs_resume_to_the_uninterrupted_exports() {
    let p = params(2_000);
    let reference = fresh_zoo("cut-ref", &p, 0);
    run_to_epoch(&reference, 3);
    let full = log(&reference.dir);
    // Cut inside the initial spawns, with no savepoint beside the log.
    for cut in [700usize, 2_000] {
        for k in 1..=2 {
            let z = fresh_zoo("cut-init", &p, 0);
            std::fs::write(z.dir.join("ingress.bin"), bytemuck::cast_slice::<WireRecord, u8>(&full[..cut])).unwrap();
            run_to_epoch(&z, k);
            assert!(export(&z.dir) == export_at(&p, k), "cut {cut} epoch {k}");
        }
    }
    // After TICK 8 (due for CHECKPOINT 2) with epoch 1 committed: the completion rule appends it.
    let due = full.iter().position(|r| r.status_flag == status::TICK && r.sequence_id == 8).unwrap();
    for k in 2..=3 {
        let z = fresh_zoo("cut-due", &p, 0);
        run_to_epoch(&z, 1);
        std::fs::write(z.dir.join("ingress.bin"), bytemuck::cast_slice::<WireRecord, u8>(&full[..due + 1])).unwrap();
        let dir = z.dir.clone();
        drop(z);
        run_to_epoch(&Zoo::new(&dir, p, 0), k);
        assert!(export(&dir) == export_at(&p, k), "epoch {k}");
    }
}
