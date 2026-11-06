//! Crash-recovery harness for nc-rust (NC-DST-CONF-023). Run with
//! `cargo test -p nc-cli --features fault-inject --test crash`.
mod common;
use common::*;
use std::os::unix::process::ExitStatusExt;
use std::process::Command;
use std::time::{Duration, Instant};

const CREATION_POINTS: [&str; 4] = ["tmp_written", "tmp_synced", "renamed", "dir_synced"];
const IN_PLACE_POINTS: [&str; 3] = ["payload_partial", "header_written", "synced"];

/// The uninterrupted `--operator-impl native --partition 3` baseline of K1.
fn baseline() -> ((Vec<u8>, Vec<u8>, Vec<u8>), Duration) {
    let d = RunDir::new("k1-baseline", &nc_datagen::k1());
    let t = Instant::now();
    let o = d.run("3", &["--operator-impl", "native"]);
    let took = t.elapsed();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    (d.artifacts(), took)
}

/// After a crash: garbage beyond the committed cursors, restart, run to END_OF_STREAM.
fn recover_and_compare(d: &RunDir, partition: &str, want: &(Vec<u8>, Vec<u8>, Vec<u8>), what: &str) {
    append_garbage(&d.p("out.bin"));
    append_garbage(&d.p("dlq.bin"));
    let o = d.run(partition, &[]);
    assert!(o.status.success(), "{what}: restart failed: {}", String::from_utf8_lossy(&o.stderr));
    let got = d.artifacts();
    assert!(got.0 == want.0, "{what}: egress differs from the baseline");
    assert!(got.1 == want.1, "{what}: DLQ differs from the baseline");
    assert!(got.2 == want.2, "{what}: export differs from the baseline");
}

// @spec NC-DST-CONF-023
#[test]
#[cfg_attr(not(feature = "fault-inject"), ignore = "requires --features fault-inject")]
fn every_named_fault_point_recovers_to_the_baseline() {
    let (want, _) = baseline();
    let cases = CREATION_POINTS.iter().flat_map(|p| [(*p, 1u64), (*p, 2)]).chain(IN_PLACE_POINTS.iter().flat_map(|p| [(*p, 3u64), (*p, 6)]));
    for (point, epoch) in cases {
        let d = RunDir::new("k1-fault", &nc_datagen::k1());
        let o = Command::new(EXE)
            .args(d.run_args("3", &[]))
            .env("NC_FAULT_POINT", point)
            .env("NC_FAULT_EPOCH", epoch.to_string())
            .output()
            .unwrap();
        assert_eq!(o.status.signal(), Some(9), "{point}@{epoch} must SIGKILL the process");
        recover_and_compare(&d, "3", &want, &format!("{point}@{epoch}"));
    }
}

// @spec NC-DST-CONF-023
#[test]
#[cfg_attr(not(feature = "fault-inject"), ignore = "requires --features fault-inject")]
fn random_kill_loop_recovers_to_the_baseline() {
    let (want, took) = baseline();
    let mut rng = nc_datagen::SplitMix64::new(0x4352_4153_485F_4B31); // fixed seed
    let window = took.as_micros().max(1) as u64 * 2;
    for it in 0..50 {
        let partition = ["3", "2,1", "1,1,1"][it % 3];
        let d = RunDir::new("k1-random", &nc_datagen::k1());
        let mut child = Command::new(EXE).args(d.run_args(partition, &[])).stderr(std::process::Stdio::null()).spawn().unwrap();
        std::thread::sleep(Duration::from_micros(rng.next() % window));
        let _ = child.kill(); // SIGKILL; may arrive after a normal exit
        let _ = child.wait();
        recover_and_compare(&d, partition, &want, &format!("iteration {it} ({partition})"));
    }
}
