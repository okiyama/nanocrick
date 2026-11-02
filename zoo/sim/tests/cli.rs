#![cfg(feature = "native")]
//! The `nc-zoo` binary: flags, exit codes, the JSON stop line (NC-ZOO-ABI-007, NC-ZOO-IN-015, NC-ZOO-CONF-001).
mod common;
use common::*;
use nc_abi::WireRecord;
use nc_zoo::gen::{generate, Scenario};
use nc_zoo::sim::Sim;
use std::path::PathBuf;
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_nc-zoo");
/// Slot count of the CLI runs: the static region (64) plus room for the test boids.
const SLOTS: u32 = 128;

fn nc(args: &[String]) -> Output {
    Command::new(EXE).args(args).output().unwrap()
}
fn s(a: &[&str]) -> Vec<String> {
    a.iter().map(|x| x.to_string()).collect()
}
fn code(o: &Output) -> i32 {
    o.status.code().unwrap_or(-1)
}
fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
/// The last non-empty stderr line (the JSON stop line).
fn stop_line(o: &Output) -> String {
    stderr(o).lines().rev().find(|l| l.trim_start().starts_with('{')).unwrap_or_else(|| panic!("no JSON stop line in: {}", stderr(o))).to_string()
}
/// Raw text of `key` in a flat JSON object line (string values without their quotes).
fn field(line: &str, key: &str) -> String {
    let at = line.find(&format!("\"{key}\"")).unwrap_or_else(|| panic!("key {key} in {line}"));
    let rest = line[at + key.len() + 2..].trim_start_matches([' ', ':']);
    let rest = rest.trim_start();
    if let Some(q) = rest.strip_prefix('"') {
        q[..q.find('"').unwrap()].to_string()
    } else {
        rest[..rest.find([',', '}']).unwrap()].trim().to_string()
    }
}
fn num(line: &str, key: &str) -> u64 {
    field(line, key).parse().unwrap_or_else(|_| panic!("{key} in {line}"))
}

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str, recs: &[WireRecord]) -> Dir {
        let d = tmpdir(name);
        nc_datagen::write_file(&d.join("in.bin"), recs).unwrap();
        Dir(d)
    }
    fn p(&self, f: &str) -> PathBuf {
        self.0.join(f)
    }
    fn args(&self, slots: u32, extra: &[&str]) -> Vec<String> {
        let mut a = vec!["run".to_string()];
        for (flag, f) in [("--in", "in.bin"), ("--out", "out.bin"), ("--dlq", "dlq.bin"), ("--savepoint", "sp")] {
            a.push(flag.to_string());
            a.push(self.p(f).display().to_string());
        }
        a.push("--slots".into());
        a.push(slots.to_string());
        a.extend(extra.iter().map(|x| x.to_string()));
        a
    }
    fn run(&self, slots: u32, extra: &[&str]) -> Output {
        nc(&self.args(slots, extra))
    }
}

/// 3 boids, one poison record, ticks `0..ticks`, optional checkpoint after `cp_at` ticks, optional EOS.
fn stream(ticks: u64, cp_at: Option<u64>, eos: bool) -> Vec<WireRecord> {
    let mut enc = nc_zoo::encode::Encoder::new();
    let mut v = genesis(&mut enc, 0xC11, 3, 0, 0, 1 << 20);
    v.push(enc.poison());
    for t in 0..ticks {
        if cp_at == Some(t) {
            v.push(cp_rec(&mut enc, 1, t));
        }
        v.push(tick_rec(&mut enc, t));
    }
    if eos {
        v.push(eos_rec(&mut enc));
    }
    v
}

fn in_process_root(recs: &[WireRecord], slots: u32) -> String {
    let mut sim = Sim::new(slots).unwrap();
    for r in recs {
        sim.ingest(r);
    }
    hex(&sim.state_root())
}

// @spec NC-ZOO-ABI-007
#[test]
fn usage_errors_exit_64_with_a_json_stop_line() {
    let d = Dir::new("usage", &stream(1, None, true));
    let good = d.args(SLOTS, &[]);
    let without = |flag: &str| {
        let mut a = good.clone();
        let i = a.iter().position(|x| x == flag).unwrap();
        a.drain(i..i + 2);
        a
    };
    let mut bad_flag = good.clone();
    bad_flag.push("--bogus".into());
    let mut bad_value = good.clone();
    *bad_value.last_mut().unwrap() = "many".into();
    let mut missing_value = good.clone();
    missing_value.push("--stop-at-epoch".into());
    let cases = vec![
        ("no arguments", vec![]),
        ("unknown subcommand", s(&["frobnicate"])),
        ("run without flags", s(&["run"])),
        ("missing --in", without("--in")),
        ("missing --out", without("--out")),
        ("missing --dlq", without("--dlq")),
        ("missing --savepoint", without("--savepoint")),
        ("missing --slots", without("--slots")),
        ("unknown flag", bad_flag),
        ("non-numeric --slots", bad_value),
        ("flag without value", missing_value),
    ];
    for (what, args) in cases {
        let o = nc(&args);
        assert_eq!(code(&o), 64, "{what}: {}", stderr(&o));
        let line = stop_line(&o);
        assert_eq!(field(&line, "code"), "NC-E-USAGE", "{what}");
        assert_eq!(field(&line, "stop"), "error", "{what}");
    }
    assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists(), "a usage error creates no sink file");
}

// @spec NC-ZOO-ABI-007
#[test]
fn error_precedence_usage_then_missing_input_then_missing_sink_parent() {
    let d = Dir::new("precedence", &stream(1, None, true));
    // Input missing -> 66, sinks not created.
    std::fs::remove_file(d.p("in.bin")).unwrap();
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 66, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-INPUT-MISSING");
    assert!(!d.p("out.bin").exists() && !d.p("dlq.bin").exists());
    // Usage beats a missing input.
    let mut a = d.args(SLOTS, &[]);
    a.push("--bogus".into());
    assert_eq!(code(&nc(&a)), 64);
    // Input missing beats a missing sink parent.
    let mut a = d.args(SLOTS, &[]);
    let i = a.iter().position(|x| x == "--out").unwrap();
    a[i + 1] = d.p("no/such/dir/out.bin").display().to_string();
    assert_eq!(code(&nc(&a)), 66);
    // With the input present, the missing sink parent is an I/O error, 74.
    nc_datagen::write_file(&d.p("in.bin"), &stream(1, None, true)).unwrap();
    let o = nc(&a);
    assert_eq!(code(&o), 74, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-IO");
    assert!(!d.p("dlq.bin").exists());
}

// @spec NC-ZOO-ABI-007
#[test]
fn the_stop_line_carries_the_counters_of_the_run() {
    let recs = stream(3, None, true); // 3 spawns, 1 poison, 3 ticks, 1 EOS
    let d = Dir::new("stopline", &recs);
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let line = stop_line(&o);
    assert_eq!(field(&line, "code"), "NC-OK");
    assert_eq!(num(&line, "records_in"), 8, "every consumed record, control records and END_OF_STREAM included");
    assert_eq!(num(&line, "records_dlq"), 1);
    assert_eq!(num(&line, "records_control"), 4, "3 TICKs and the END_OF_STREAM");
    assert_eq!(num(&line, "epochs_committed"), 0);
    assert_eq!(num(&line, "last_epoch"), 0);
    assert_eq!(num(&line, "last_tick"), 3);
    assert_eq!(field(&line, "stop"), "end_of_stream");
    assert_eq!(field(&line, "state_root"), in_process_root(&recs, SLOTS));
    assert_eq!(field(&line, "state_root").len(), 64);
    let _ = num(&line, "elapsed_ns");
    assert_eq!(std::fs::metadata(d.p("out.bin")).unwrap().len(), 0, "out.bin stays empty");
    assert_eq!(std::fs::metadata(d.p("dlq.bin")).unwrap().len(), 128);
}

// @spec NC-ZOO-ABI-007
#[test]
fn end_of_input_and_stop_at_epoch_are_distinct_stops() {
    // No END_OF_STREAM: end_of_input.
    let d = Dir::new("eoi", &stream(3, None, false));
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let line = stop_line(&o);
    assert_eq!(field(&line, "stop"), "end_of_input");
    assert_eq!((num(&line, "records_in"), num(&line, "records_control")), (7, 3));
    // A checkpoint, then --stop-at-epoch 1.
    let recs = stream(4, Some(2), true);
    let d = Dir::new("sae", &recs);
    let o = d.run(SLOTS, &["--stop-at-epoch", "1"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let line = stop_line(&o);
    assert_eq!(field(&line, "stop"), "stop_at_epoch");
    assert_eq!((num(&line, "epochs_committed"), num(&line, "last_epoch"), num(&line, "last_tick")), (1, 1, 2));
    assert_eq!(num(&line, "records_in"), 3 + 1 + 2 + 1, "stops right after the barrier");
    // Resuming runs to the end of the stream and commits nothing at END_OF_STREAM.
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let line = stop_line(&o);
    assert_eq!(field(&line, "stop"), "end_of_stream");
    assert_eq!(num(&line, "records_in"), recs.len() as u64 - 7, "this run consumes only the records after the barrier");
    assert_eq!(num(&line, "epochs_committed"), 0);
    assert_eq!(num(&line, "last_epoch"), 1);
    assert_eq!(num(&line, "last_tick"), 4);
}

// @spec NC-ZOO-ABI-007
#[test]
fn restore_failures_exit_65_and_78_and_a_stale_stop_epoch_is_a_usage_error() {
    let recs = stream(6, Some(2), true);
    let make = |name: &str| {
        let d = Dir::new(name, &recs);
        assert_eq!(code(&d.run(SLOTS, &["--stop-at-epoch", "1"])), 0);
        d
    };
    // Different slot count: configuration, 78.
    let d = make("cfg");
    let o = d.run(32, &[]);
    assert_eq!(code(&o), 78, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-SAVEPOINT-CONFIG");
    // Corrupt savepoint (a slot byte), 65.
    let d = make("corrupt");
    let mut sp = std::fs::read(d.p("sp.a")).unwrap();
    sp[4096 + 5] ^= 0xFF;
    std::fs::write(d.p("sp.a"), sp).unwrap();
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 65, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-SAVEPOINT-INVALID");
    // The ingress file no longer holds the committed CHECKPOINT: input mismatch, 65.
    let d = make("mismatch");
    let mut other = recs.clone();
    let cp = other.iter().position(|r| r.status_flag == nc_abi::status::CHECKPOINT).unwrap();
    other.swap(cp - 1, cp);
    nc_datagen::write_file(&d.p("in.bin"), &other).unwrap();
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 65, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-INPUT-MISMATCH");
    // --stop-at-epoch not beyond the restored epoch: usage, 64 (evaluated after restore).
    let d = make("stale-stop");
    let o = d.run(SLOTS, &["--stop-at-epoch", "1"]);
    assert_eq!(code(&o), 64, "{}", stderr(&o));
}

// @spec NC-ZOO-IN-015
#[test]
fn end_of_stream_syncs_the_sinks_and_stops_without_committing() {
    // No CHECKPOINT before EOS: no savepoint file appears at all.
    let d = Dir::new("eos-nocp", &stream(5, None, true));
    let o = d.run(SLOTS, &[]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "stop"), "end_of_stream");
    assert!(!d.p("sp.a").exists() && !d.p("sp.b").exists(), "END_OF_STREAM must not commit a savepoint");
    assert!(d.p("out.bin").exists() && d.p("dlq.bin").exists(), "the sinks exist after the stop");
    // With a CHECKPOINT before it, only that one commit exists, at epoch 1, and the records after
    // the barrier (up to EOS) are not part of it.
    let recs = stream(5, Some(2), true);
    let d = Dir::new("eos-cp", &recs);
    assert_eq!(code(&d.run(SLOTS, &[])), 0);
    assert!(d.p("sp.a").exists() && !d.p("sp.b").exists());
    let h = nc_core::savepoint::verify(&d.p("sp.a")).unwrap();
    assert_eq!(h.epoch_id, 1);
    assert_eq!(h.barrier_timestamp_ns, 2 * nc_zoo::consts::TICK_NS);
    assert_eq!(h.ingress_record_offset, 3 + 1 + 2 + 1);
}

// @spec NC-ZOO-CONF-001
#[test]
fn gen_subcommand_writes_the_stream_of_the_library_generator() {
    let sc = Scenario { seed: 7, slot_count: 256, boids: 64, bugs: 0, ticks: 50, checkpoint_every: 10, genesis_only: false };
    let dir = tmpdir("gen");
    let out = dir.join("g.bin");
    let flags = |extra: &[&str]| {
        let mut a = s(&["gen", "--seed", "7", "--slots", "256", "--boids", "64", "--ticks", "50", "--checkpoint-every", "10", "--out"]);
        a.push(out.display().to_string());
        a.extend(extra.iter().map(|x| x.to_string()));
        a
    };
    let o = nc(&flags(&[]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(std::fs::read(&out).unwrap() == records_bytes(&generate(&sc)));
    let o = nc(&flags(&["--genesis-only"]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(std::fs::read(&out).unwrap() == records_bytes(&generate(&Scenario { genesis_only: true, ..sc })));
    // @spec NC-ZOO-ABI-010, NC-ZOO-VIEW-014: the exhibit's genesis command names no tick count.
    let o = nc(&s(&["gen", "--seed", "7", "--slots", "256", "--boids", "64", "--genesis-only", "--out", &out.to_string_lossy()]));
    assert_eq!(code(&o), 0, "--genesis-only needs no --ticks or --checkpoint-every: {}", stderr(&o));
    assert!(std::fs::read(&out).unwrap() == records_bytes(&generate(&Scenario { genesis_only: true, ..sc })));
    let o = nc(&s(&["gen", "--seed", "7", "--slots", "256", "--boids", "64", "--out", &out.to_string_lossy()]));
    assert_eq!(code(&o), 64, "a full stream needs --ticks and --checkpoint-every");
    let o = nc(&s(&["gen", "--seed", "7"]));
    assert_eq!(code(&o), 64, "gen without --out: usage");
    // --bugs adds bug spawns after the boids (default 0, the same stream as --bugs 0).
    let o = nc(&s(&["gen", "--seed", "7", "--slots", "256", "--boids", "64", "--bugs", "0", "--ticks", "50", "--checkpoint-every", "10", "--out", &out.to_string_lossy()]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(std::fs::read(&out).unwrap() == records_bytes(&generate(&sc)), "--bugs 0 is the default");
    let o = nc(&s(&["gen", "--seed", "7", "--slots", "256", "--boids", "64", "--bugs", "40", "--ticks", "50", "--checkpoint-every", "10", "--out", &out.to_string_lossy()]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(std::fs::read(&out).unwrap() == records_bytes(&generate(&Scenario { bugs: 40, ..sc })));
    assert!(std::fs::read(&out).unwrap() != records_bytes(&generate(&sc)), "bugs change the stream");
}

// @spec NC-ZOO-ABI-010
#[test]
fn gen_exits_64_when_the_entities_do_not_fit_the_slots() {
    // 64 static slots + boids + bugs + 1 harrier must not exceed --slots.
    let dir = tmpdir("gen-fit");
    let out = dir.join("g.bin");
    let gen = |slots: &str, boids: &str, bugs: Option<&str>, extra: &[&str]| {
        let mut a = s(&["gen", "--seed", "7", "--slots", slots, "--boids", boids, "--ticks", "10", "--checkpoint-every", "5", "--out", &out.to_string_lossy()]);
        if let Some(b) = bugs {
            a.extend(s(&["--bugs", b]));
        }
        a.extend(extra.iter().map(|x| x.to_string()));
        nc(&a)
    };
    // 64 + 300 + 40 + 1 = 405: exactly fits 405 slots, not 404.
    let o = gen("405", "300", Some("40"), &[]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let _ = std::fs::remove_file(&out);
    let o = gen("404", "300", Some("40"), &[]);
    assert_eq!(code(&o), 64, "{}", stderr(&o));
    assert_eq!(field(&stop_line(&o), "code"), "NC-E-USAGE");
    assert!(!out.exists(), "a usage error writes no file");
    // Without --bugs the harrier alone makes 64 + boids + 1.
    assert_eq!(code(&gen("365", "300", None, &[])), 0);
    let _ = std::fs::remove_file(&out);
    assert_eq!(code(&gen("364", "300", None, &[])), 64);
    // The same holds for a genesis-only stream.
    let g = |slots: &str, bugs: &str| nc(&s(&["gen", "--seed", "7", "--slots", slots, "--boids", "100", "--bugs", bugs, "--genesis-only", "--out", &out.to_string_lossy()]));
    assert_eq!(code(&g("200", "35")), 0);
    assert_eq!(code(&g("199", "35")), 64);
    // A bad or negative --bugs is a usage error too.
    assert_eq!(code(&gen("512", "10", Some("many"), &[])), 64);
    assert_eq!(code(&gen("512", "10", Some("-1"), &[])), 64);
}

// @spec NC-ZOO-ABI-007
#[test]
fn layout_json_lists_the_profile_2_fields() {
    let o = nc(&s(&["layout-json"]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let text = String::from_utf8(o.stdout).unwrap();
    assert!(text.trim_start().starts_with(['{', '[']));
    for (record, name, offset, _) in nc_abi::layout_listing() {
        if *record == "NC-STATE-SLOT" && name.starts_with("SSE-") {
            assert!(text.contains(name), "layout-json lacks {name}");
            assert!(text.contains(&offset.to_string()), "layout-json lacks offset {offset} of {name}");
        }
    }
}

// @spec NC-ZOO-ABI-010
#[test]
fn layout_json_is_the_library_listing_including_the_third_axis_rows() {
    let o = nc(&s(&["layout-json"]));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let text = String::from_utf8(o.stdout).unwrap();
    assert_eq!(text.trim_end(), nc_zoo::layout::layout_json(), "the CLI prints the JSON of nz_layout_json");
    assert_eq!(text.matches("\"field\"").count(), nc_abi::layout_listing().len(), "one object per listing row");
    for (record, field, offset, size) in [
        ("NC-STATE-SLOT", "SSE-POS-Z-UM", 40, 4),
        ("NC-STATE-SLOT", "SSE-VEL-Z-MM-S", 44, 4),
        ("NC-WIRE-RECORD", "WRE-POS-Z-UM", 88, 4),
        ("NC-WIRE-RECORD", "WRE-VEL-Z-MM-S", 92, 4),
        ("NC-AUDIO-EVENT", "AE-POS-Z-MM", 28, 4),
    ] {
        let obj = format!("{{\"record\":\"{record}\",\"field\":\"{field}\",\"offset\":{offset},\"size\":{size}}}");
        assert!(text.contains(&obj), "layout-json lacks {obj}");
    }
}

// @spec NC-ZOO-ABI-010, NC-ZOO-CONF-001
#[test]
fn gen_accepts_every_documented_flag_and_is_repeatable() {
    let dir = tmpdir("gen-flags");
    let (a, b) = (dir.join("a.bin"), dir.join("b.bin"));
    let run = |out: &PathBuf, extra: &[&str]| {
        let mut args = s(&["gen", "--seed", "0x4E43", "--slots", "512", "--boids", "300", "--ticks", "30", "--checkpoint-every", "7", "--out"]);
        args.push(out.display().to_string());
        args.extend(extra.iter().map(|x| x.to_string()));
        nc(&args)
    };
    for (out, extra) in [(&a, &[][..]), (&b, &[][..])] {
        let o = run(out, extra);
        assert_eq!(code(&o), 0, "{}", stderr(&o));
    }
    let (fa, fb) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    assert!(fa == fb, "repeated runs write identical streams");
    assert_eq!(fa.len() % 128, 0);
    let genesis_only = dir.join("g.bin");
    let o = run(&genesis_only, &["--genesis-only"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let g = std::fs::read(&genesis_only).unwrap();
    assert!(g.len() < fa.len() && fa.starts_with(&g), "--genesis-only writes the prefix of the full stream");
    assert_eq!(g.len() / 128, 28 + 300 + 1 + 2, "28 trees, 300 boids and the harrier in two batches of 256, each followed by its TICK");
    // --bugs: the bug spawns follow the boids, before the harrier (28 + 300 + 50 + 1 = 379 spawns, two batches).
    let with_bugs = dir.join("bugs.bin");
    let mut args = s(&["gen", "--seed", "0x4E43", "--slots", "512", "--boids", "300", "--bugs", "50", "--ticks", "30", "--checkpoint-every", "7", "--out"]);
    args.push(with_bugs.display().to_string());
    args.push("--genesis-only".into());
    assert_eq!(code(&nc(&args)), 0);
    let wb = std::fs::read(&with_bugs).unwrap();
    assert_eq!(wb.len() / 128, 28 + 300 + 50 + 1 + 2);
    let rec = |bytes: &[u8], k: usize| -> nc_abi::WireRecord { nc_abi::bytemuck::pod_read_unaligned(&bytes[k * 128..(k + 1) * 128]) };
    let payload = |bytes: &[u8], k: usize| -> nc_abi::EcsCommandPayload { nc_abi::bytemuck::pod_read_unaligned(&rec(bytes, k).payload) };
    // Record index of the k-th spawn: one TICK record follows each full batch of 256, so spawn 256 on sits one later.
    let at = |k: usize| k + k / 256;
    assert_eq!(payload(&wb, at(28 + 300 - 1)).entity_type, nc_zoo::consts::BOID);
    assert_eq!(payload(&wb, at(28 + 300)).entity_type, nc_zoo::consts::BUG, "the first bug follows the last boid");
    assert_eq!(rec(&wb, at(28 + 300)).domain_id, 64 + 300);
    assert_eq!((payload(&wb, at(28 + 300 + 50)).entity_type, payload(&wb, at(28 + 300 + 50)).anim_state), (nc_zoo::consts::PREDATOR, 1), "then the harrier");
    assert_eq!(rec(&wb, at(28 + 300 + 50)).domain_id, 64 + 300 + 50);
    // Each required flag is required; an unknown flag is a usage error.
    for skip in ["--seed", "--slots", "--boids", "--ticks", "--checkpoint-every", "--out"] {
        // (--bugs is the one optional flag: it defaults to 0.)
        let mut args = s(&["gen", "--seed", "1", "--slots", "512", "--boids", "10", "--ticks", "5", "--checkpoint-every", "2", "--out"]);
        args.push(dir.join("x.bin").display().to_string());
        let at = args.iter().position(|x| x == skip).unwrap();
        args.drain(at..at + 2);
        assert_eq!(code(&nc(&args)), 64, "gen without {skip}");
    }
    assert_eq!(code(&nc(&s(&["gen", "--bogus", "1"]))), 64);
}
