#![cfg(feature = "native")]
//! Native run, restore equivalence and golden digests (NC-ZOO-CONF-001, 002, 004, 005, 006; SP-002, SP-005; IN-013, IN-014).
mod common;
use common::*;
use nc_abi::{status, WireRecord};
use nc_core::pipeline::StopReason;
use nc_core::savepoint;
use nc_zoo::consts::*;
use nc_zoo::gen::{generate, Scenario, Z1};
use nc_zoo::run::{run, RunArgs};
use nc_zoo::sim::{Ingest, Sim};
use std::path::PathBuf;
use std::sync::OnceLock;

/// A small scenario with the same structure as Z1.
const SMALL: Scenario = Scenario { seed: 0x5A53_4D41_4C4C, slot_count: 256, boids: 100, ticks: 120, checkpoint_every: 20, genesis_only: false };

fn z1() -> &'static Vec<WireRecord> {
    static Z: OnceLock<Vec<WireRecord>> = OnceLock::new();
    Z.get_or_init(|| generate(&Z1))
}

/// One run directory: `in.bin`, `out.bin`, `dlq.bin` and the savepoint base `sp`.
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
    fn args(&self, slot_count: u32, stop: Option<u64>) -> RunArgs {
        RunArgs { input: self.p("in.bin"), out: self.p("out.bin"), dlq: self.p("dlq.bin"), savepoint: self.p("sp"), slot_count, stop_at_epoch: stop }
    }
    fn cli_args(&self, slots: u32) -> Vec<String> {
        ["run", "--in", "in.bin", "--out", "out.bin", "--dlq", "dlq.bin", "--savepoint", "sp"]
            .iter()
            .map(|a| if a.contains('.') || *a == "sp" { self.p(a).display().to_string() } else { a.to_string() })
            .chain(["--slots".to_string(), slots.to_string()])
            .collect()
    }
    fn export(&self) -> Vec<u8> {
        let out = self.p("export.bin");
        savepoint::export(&self.p("sp"), &out).expect("savepoint export");
        std::fs::read(out).unwrap()
    }
    fn dlq(&self) -> Vec<u8> {
        std::fs::read(self.p("dlq.bin")).unwrap_or_default()
    }
    /// (export, dlq.bin) digests.
    fn digests(&self) -> ([u8; 32], [u8; 32]) {
        (sha(&self.export()), sha(&self.dlq()))
    }
}

/// `fixtures/z1.json` string value of `key`.
fn fixture(key: &str) -> String {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/z1.json")).expect("fixtures/z1.json");
    let at = text.find(&format!("\"{key}\"")).unwrap_or_else(|| panic!("fixture key {key}"));
    let rest = &text[at + key.len() + 2..];
    let open = rest.find('"').unwrap() + 1;
    let len = rest[open..].find('"').unwrap();
    rest[open..open + len].to_string()
}

/// The in-process simulation over a whole stream: the Sim, the barrier positions (stream indices),
/// and the committed image after each barrier.
struct InProcess {
    sim: Sim,
    images: Vec<Vec<u8>>,
    control: u64,
}
fn in_process(slots: u32, stream: &[WireRecord]) -> InProcess {
    let mut sim = Sim::new(slots).unwrap();
    let (mut images, mut control) = (Vec::new(), 0);
    for r in stream.iter() {
        match sim.ingest(r) {
            Ingest::Barrier => {
                images.push(sim.committed_image().unwrap().to_vec());
                control += 1;
            }
            Ingest::Tick => control += 1,
            Ingest::EndOfStream => control += 1,
            _ => {}
        }
    }
    InProcess { sim, images, control }
}

fn z1_digests_uninterrupted() -> &'static ([u8; 32], [u8; 32]) {
    static D: OnceLock<([u8; 32], [u8; 32])> = OnceLock::new();
    D.get_or_init(|| {
        let d = Dir::new("z1-baseline", z1());
        run(&d.args(4096, None)).expect("Z1 run");
        d.digests()
    })
}

/// The fields of a generated command record.
struct Spawn {
    slot: u32,
    et: u16,
    anim: u16,
    pos: (i64, i64, i64),
    vel: (i64, i64, i64),
    amount: i32,
    player: u32,
    target_tick: u64,
    timestamp_ns: u64,
}
fn decode(r: &WireRecord) -> Spawn {
    let p: nc_abi::EcsCommandPayload = nc_abi::bytemuck::pod_read_unaligned(&r.payload);
    let pair = |v: u64| (v as u32 as i32 as i64, (v >> 32) as u32 as i32 as i64);
    let (x, y) = pair(r.primary_value as u64);
    let (vx, vy) = pair(r.secondary_value);
    Spawn {
        slot: r.domain_id,
        et: p.entity_type,
        anim: p.anim_state,
        pos: (x, y, p.pos_z_um as i64),
        vel: (vx, vy, p.vel_z_mm_s as i64),
        amount: p.amount,
        player: p.player_id,
        target_tick: p.target_tick,
        timestamp_ns: r.timestamp_ns,
    }
}

/// The tree placement of zoo-design 9 spelled out independently: `(x, y, species)` per tree and
/// the generator state after the trees.
fn oracle_trees(seed: u64) -> (Vec<(i64, i64, u16)>, nc_datagen::SplitMix64) {
    let mut rng = nc_datagen::SplitMix64::new(seed);
    let m = 30u64 * (1 << 20) + 1;
    let mut trees: Vec<(i64, i64, u16)> = Vec::new();
    let draw = |rng: &mut nc_datagen::SplitMix64| {
        let x = (rng.next() % m) as i64 - 15 * (1 << 20);
        let y = (rng.next() % m) as i64 - 15 * (1 << 20);
        (x, y)
    };
    for _ in 0..N_TREES {
        let mut placed = None;
        for _ in 0..64 {
            let (x, y) = draw(&mut rng);
            let r2 = x * x + y * y;
            let apart = trees.iter().all(|t| (x - t.0).pow(2) + (y - t.1).pow(2) >= (3i64 << 20).pow(2));
            if (4i64 << 20).pow(2) <= r2 && r2 < (15i64 << 20).pow(2) && apart {
                placed = Some((x, y));
                break;
            }
        }
        let (x, y) = placed.unwrap_or_else(|| draw(&mut rng)); // the 65th draw is accepted unchecked
        let species = (rng.next() % 4) as u16;
        trees.push((x, y, species));
    }
    (trees, rng)
}

/// Checks the genesis structure of `recs` for `boids` boids and returns the number of genesis ticks.
fn check_genesis(recs: &[WireRecord], seed: u64, boids: u32) -> u64 {
    let total = N_TREES + boids;
    let g = total.div_ceil(256) as u64;
    assert!(recs.len() as u64 >= total as u64 + g, "the genesis holds {} records, expected {} spawns and {g} ticks", recs.len(), total);
    // Batches of 256 SPAWNs (trees first, then boids), batch k targeting tick k and followed by TICK k.
    let mut at = 0usize;
    let mut spawns = Vec::new();
    for k in 0..g {
        let n = (total as u64 - k * 256).min(256) as usize;
        for r in &recs[at..at + n] {
            assert_eq!((r.status_flag, r.layout_id, r.category_code), (status::NORMAL, 3, SPAWN), "batch {k}");
            let s = decode(r);
            assert_eq!((s.target_tick, s.timestamp_ns), (k, k * TICK_NS), "batch {k} targets tick {k}");
            spawns.push(s);
        }
        let t = &recs[at + n];
        assert_eq!((t.status_flag, t.sequence_id, t.timestamp_ns), (status::TICK, k, k * TICK_NS), "TICK after batch {k}");
        at += n + 1;
    }
    assert_eq!(spawns.len() as u32, total);
    // Trees: slots 0..28, placed by the documented procedure.
    let (want, _) = oracle_trees(seed);
    let ground = |x: i64, y: i64| common::refsim::r_ground(x, y);
    for (n, s) in spawns[..N_TREES as usize].iter().enumerate() {
        assert_eq!((s.slot, s.et, s.amount, s.player, s.vel), (n as u32, TREE, 1, 1, (0, 0, 0)), "tree {n}");
        assert!(s.anim < 4, "species {}", s.anim);
        assert_eq!((s.pos.0, s.pos.1, s.anim), (want[n].0, want[n].1, want[n].2), "tree {n} placement");
        assert_eq!(s.pos.2, ground(s.pos.0, s.pos.1) + (1 << 22), "tree {n} altitude = ground + 2^22");
        let r2 = s.pos.0.pow(2) + s.pos.1.pow(2);
        assert!((4i64 << 20).pow(2) <= r2 && r2 < (15i64 << 20).pow(2), "tree {n} lies 4 m to 15 m from the origin");
        for m in 0..n {
            let o = &spawns[m];
            assert!((s.pos.0 - o.pos.0).pow(2) + (s.pos.1 - o.pos.1).pow(2) >= (3i64 << 20).pow(2), "trees {m} and {n} closer than 3 m");
        }
    }
    // Boids: slots 64.., health 3, inner 80 % of the world, altitude within 2 m of Z_CRUISE.
    for (k, s) in spawns[N_TREES as usize..].iter().enumerate() {
        assert_eq!((s.slot, s.et, s.amount, s.player), (STATIC_SLOTS + k as u32, BOID, 3, 1), "boid {k}");
        assert!(s.pos.0.abs() <= W * 8 / 10 && s.pos.1.abs() <= W * 8 / 10, "boid {k} position {:?}", s.pos);
        assert!((s.pos.2 - Z_CRUISE).abs() <= 2 << 20, "boid {k} altitude {}", s.pos.2);
        let sp = ((s.vel.0.pow(2) + s.vel.1.pow(2)) as f64).sqrt();
        assert!((sp - 1500.0).abs() <= 15.0, "boid {k} horizontal speed {sp}");
        assert_eq!(s.vel.2, 0, "boid {k}: the sine-table direction is horizontal");
    }
    g
}

// @spec NC-ZOO-CONF-001
#[test]
fn gen_is_deterministic_and_streams_z1_in_the_documented_shape() {
    let (a, b) = (generate(&Z1), generate(&Z1));
    assert!(records_bytes(&a) == records_bytes(&b), "two calls must give byte-identical streams");
    let mut other = Z1;
    other.seed ^= 1;
    assert!(records_bytes(&generate(&other)) != records_bytes(&a), "the seed must matter");
    let g = check_genesis(&a, Z1.seed, Z1.boids);
    assert_eq!(g, 9, "ceil((28 + 2048) / 256) genesis ticks");
    assert_eq!(a.last().unwrap().status_flag, status::END_OF_STREAM);
    let ticks: Vec<u64> = a.iter().filter(|r| r.status_flag == status::TICK).map(|r| r.sequence_id).collect();
    assert_eq!(ticks, (0..400).collect::<Vec<_>>());
    // Checkpoints: epochs 1..=9, exactly 40 ticks apart, stamped with the tick they precede.
    let mut seen_ticks = 0u64;
    let mut epochs = Vec::new();
    for r in a.iter() {
        match r.status_flag {
            status::TICK => seen_ticks += 1,
            status::CHECKPOINT => {
                epochs.push(r.sequence_id);
                assert_eq!(r.sequence_id * 40, seen_ticks, "epoch {} after {seen_ticks} ticks", r.sequence_id);
                assert_eq!(r.timestamp_ns, seen_ticks * TICK_NS);
            }
            _ => {}
        }
    }
    assert_eq!(epochs, (1..=9).collect::<Vec<_>>(), "Z1 commits 9 epochs");
    assert!(a.iter().any(|r| r.status_flag == status::POISON), "a poison record");
}

// @spec NC-ZOO-CONF-001
#[test]
fn the_shipped_genesis_scenario_has_the_same_structure() {
    // `nc-zoo gen --seed 7 --slots 8192 --boids 4096 --genesis-only`, the exhibit's startup file.
    let sc = Scenario { seed: 7, slot_count: 8192, boids: 4096, ticks: 400, checkpoint_every: 40, genesis_only: true };
    let g = generate(&sc);
    let ticks = check_genesis(&g, 7, 4096);
    assert_eq!(ticks, 17);
    assert_eq!(g.len() as u64, (N_TREES as u64 + 4096) + 17);
    assert!(g.iter().all(|r| r.status_flag != status::END_OF_STREAM && r.status_flag != status::CHECKPOINT));
}

// @spec NC-ZOO-CONF-001
#[test]
fn gen_scripts_late_commands_pulses_predators_and_the_three_kinds_of_bad_records() {
    let stream = generate(&SMALL);
    let mut sim = Sim::new(SMALL.slot_count).unwrap();
    let (mut replayed, mut reasons, mut barriers) = (0, std::collections::BTreeSet::new(), 0);
    let mut kinds = std::collections::BTreeSet::new();
    for (i, r) in stream.iter().enumerate() {
        assert!(r.domain_id < SMALL.slot_count || r.status_flag != status::NORMAL, "record {i} domain");
        if r.status_flag == status::NORMAL {
            kinds.insert(r.category_code);
        }
        match sim.ingest(r) {
            Ingest::Replayed => replayed += 1,
            Ingest::DeadLettered { reason, .. } => {
                reasons.insert(reason);
            }
            Ingest::Barrier => barriers += 1,
            Ingest::Stopped => panic!("record {i} after the end of the stream"),
            _ => {}
        }
    }
    assert!(sim.stopped());
    assert!(replayed > 0, "scripted late commands");
    assert_eq!(reasons, [1u16, 10, 11].into_iter().collect(), "poison record, malformed control record, command outside the window");
    assert_eq!(sim.dlq_count(), 3, "only the three deliberate bad records are dead-lettered");
    assert!(kinds.contains(&SPAWN) && kinds.contains(&ABILITY), "predator spawns and pulses: {kinds:?}");
    // No SPAWN of an entity type other than 0, 1 and 3 (2 is unassigned), in the scenario or in Z1.
    for r in stream.iter().chain(z1().iter()).filter(|r| r.status_flag == status::NORMAL && r.category_code == SPAWN) {
        assert!([BOID, PREDATOR, TREE].contains(&decode(r).et), "SPAWN of entity_type {}", decode(r).et);
    }
    assert!(barriers >= 5, "a checkpoint every 20 of 120 ticks, got {barriers}");
    assert_eq!(sim.epoch(), barriers);
    assert_eq!(sim.current_tick(), 120);
    assert_eq!(sim.alive(TREE), N_TREES, "every tree SPAWN is accepted by the gate");
    // The generator is a pure function of its scenario.
    assert!(records_bytes(&generate(&SMALL)) == records_bytes(&stream));
}

// @spec NC-ZOO-CONF-001
#[test]
fn genesis_only_is_the_spawn_prefix_of_the_full_stream() {
    // 9 batches (trees first), each followed by its TICK, and no END_OF_STREAM.
    let g = generate(&Scenario { genesis_only: true, ..Z1 });
    assert_eq!(g.len(), 28 + 2048 + 9);
    for (i, r) in g.iter().enumerate() {
        if i % 257 == 256 || i == g.len() - 1 {
            assert_eq!((r.status_flag, r.sequence_id), (status::TICK, if i == g.len() - 1 { 8 } else { (i / 257) as u64 }));
        } else {
            assert!(r.category_code == SPAWN && r.status_flag == status::NORMAL, "record {i}");
        }
    }
    assert!(records_bytes(&g) == records_bytes(&z1()[..g.len()]));
}

// @spec NC-ZOO-SP-002, NC-ZOO-IN-013, NC-ZOO-IN-014, NC-ZOO-ABI-007
#[test]
fn native_run_matches_the_in_process_simulation_and_reports_its_counters() {
    let stream = generate(&SMALL);
    let want = in_process(SMALL.slot_count, &stream);
    let d = Dir::new("small-run", &stream);
    let rep = run(&d.args(SMALL.slot_count, None)).expect("run");
    assert_eq!(rep.records_in, stream.len() as u64, "every consumed record, END_OF_STREAM included");
    assert_eq!(rep.records_dlq, want.sim.dlq_count());
    assert_eq!(rep.records_control, want.control);
    let m = want.images.len() as u64;
    assert!(m >= 5);
    assert_eq!(rep.epochs_committed, m);
    assert_eq!(rep.last_epoch, m);
    assert_eq!(rep.last_tick, 120);
    assert_eq!(rep.state_root, want.sim.state_root());
    assert_eq!(rep.stop, StopReason::EndOfStream);
    // IN-013: no egress; IN-014: dlq.bin is the DLQ forms in ingress order, digest-equal to the module's.
    assert_eq!(std::fs::metadata(d.p("out.bin")).unwrap().len(), 0);
    assert_eq!(sha(&d.dlq()), want.sim.dlq_digest());
    let forms = read_records(&d.p("dlq.bin"));
    assert_eq!(forms.len() as u64, want.sim.dlq_count());
    assert!(forms.iter().all(|f| f.dlq_reason != 0));
    // END_OF_STREAM commits no savepoint: the last export is the last CHECKPOINT's image.
    assert!(d.export() == *want.images.last().unwrap());
}

// @spec NC-ZOO-SP-005
#[test]
fn the_committed_image_at_epoch_e_equals_the_native_savepoint_export_at_epoch_e() {
    let stream = generate(&SMALL);
    let want = in_process(SMALL.slot_count, &stream);
    for e in 1..=want.images.len() as u64 {
        let d = Dir::new("sp005", &stream);
        let rep = run(&d.args(SMALL.slot_count, Some(e))).expect("run to stop epoch");
        assert_eq!(rep.stop, StopReason::StopAtEpoch(e));
        assert!(d.export() == want.images[e as usize - 1], "epoch {e}");
    }
}

// @spec NC-ZOO-CONF-002
#[test]
fn z1_final_export_and_dlq_digests_equal_the_committed_fixture() {
    let (export, dlq) = z1_digests_uninterrupted();
    let (want_export, want_dlq) = (fixture("export_sha256"), fixture("dlq_sha256"));
    assert!(want_export.chars().any(|c| c != '0'), "fixtures/z1.json still holds the placeholder export digest");
    assert!(want_dlq.chars().any(|c| c != '0'), "fixtures/z1.json still holds the placeholder dlq digest");
    assert_eq!(hex(export), want_export, "savepoint export digest");
    assert_eq!(hex(dlq), want_dlq, "dlq.bin digest");
}

// @spec NC-ZOO-CONF-004
#[test]
fn stopping_at_every_epoch_and_resuming_reproduces_the_uninterrupted_digests() {
    let want = z1_digests_uninterrupted();
    let epochs = z1().iter().filter(|r| r.status_flag == status::CHECKPOINT).count() as u64;
    assert!(epochs >= 9);
    for e in 1..=epochs {
        let d = Dir::new("z1-resume", z1());
        let first = run(&d.args(4096, Some(e))).unwrap_or_else(|err| panic!("stop at {e}: {err}"));
        assert_eq!(first.stop, StopReason::StopAtEpoch(e));
        assert_eq!(first.last_epoch, e);
        let second = run(&d.args(4096, None)).unwrap_or_else(|err| panic!("resume after {e}: {err}"));
        assert_eq!(second.stop, StopReason::EndOfStream);
        assert_eq!(second.last_epoch, epochs);
        assert_eq!(&d.digests(), want, "stop at epoch {e}");
    }
}

// @spec NC-ZOO-SP-002
#[test]
fn restore_checks_the_barrier_in_the_ingress_file_and_truncates_the_sinks() {
    let stream = generate(&SMALL);
    let d = Dir::new("small-restore", &stream);
    run(&d.args(SMALL.slot_count, Some(2))).unwrap();
    // Garbage past the committed offsets in the sinks is truncated away on resume.
    let mut dlq = d.dlq();
    let committed = dlq.len();
    dlq.extend_from_slice(&[0xAB; 128 * 3]);
    std::fs::write(d.p("dlq.bin"), &dlq).unwrap();
    std::fs::write(d.p("out.bin"), [0xCD; 128]).unwrap();
    run(&d.args(SMALL.slot_count, None)).unwrap();
    assert_eq!(std::fs::metadata(d.p("out.bin")).unwrap().len(), 0);
    assert_eq!(sha(&d.dlq()), in_process(SMALL.slot_count, &stream).sim.dlq_digest());
    assert!(d.dlq().len() >= committed);
    // An ingress file whose record before the cursor is not the committed CHECKPOINT is refused.
    let d = Dir::new("small-mismatch", &stream);
    run(&d.args(SMALL.slot_count, Some(2))).unwrap();
    let mut other = stream.clone();
    let barrier = other.iter().enumerate().filter(|(_, r)| r.status_flag == status::CHECKPOINT).nth(1).unwrap().0;
    other.swap(barrier - 1, barrier);
    nc_datagen::write_file(&d.p("in.bin"), &other).unwrap();
    let err = run(&d.args(SMALL.slot_count, None)).unwrap_err();
    assert_eq!((err.code, err.exit_code), ("NC-E-INPUT-MISMATCH", 65));
    // A different slot count is a configuration error.
    let d = Dir::new("small-config", &stream);
    run(&d.args(SMALL.slot_count, Some(1))).unwrap();
    let err = run(&d.args(128, None)).unwrap_err();
    assert_eq!((err.code, err.exit_code), ("NC-E-SAVEPOINT-CONFIG", 78));
}

const CREATION_POINTS: [&str; 4] = ["tmp_written", "tmp_synced", "renamed", "dir_synced"];
const IN_PLACE_POINTS: [&str; 3] = ["payload_partial", "header_written", "synced"];

// @spec NC-ZOO-CONF-005
#[test]
#[cfg_attr(not(feature = "fault-inject"), ignore = "requires --features fault-inject")]
fn sigkill_at_every_commit_fault_point_recovers_to_the_uninterrupted_digests() {
    use std::os::unix::process::ExitStatusExt;
    let want = z1_digests_uninterrupted();
    let cases = CREATION_POINTS.iter().flat_map(|p| [(*p, 1u64), (*p, 2)]).chain(IN_PLACE_POINTS.iter().flat_map(|p| [(*p, 3u64), (*p, 6)]));
    for (point, epoch) in cases {
        let d = Dir::new("z1-fault", z1());
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_nc-zoo"))
            .args(d.cli_args(4096))
            .env("NC_FAULT_POINT", point)
            .env("NC_FAULT_EPOCH", epoch.to_string())
            .output()
            .unwrap();
        assert_eq!(o.status.signal(), Some(9), "{point}@{epoch} must SIGKILL the process");
        // Torn sinks: garbage beyond the committed cursors.
        for f in ["out.bin", "dlq.bin"] {
            let mut bytes = std::fs::read(d.p(f)).unwrap_or_default();
            bytes.extend_from_slice(&[0x5A; 128 + 7]);
            std::fs::write(d.p(f), bytes).unwrap();
        }
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_nc-zoo")).args(d.cli_args(4096)).output().unwrap();
        assert!(o.status.success(), "{point}@{epoch}: restart failed: {}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(&d.digests(), want, "{point}@{epoch}");
    }
}

// @spec NC-ZOO-CONF-006, NC-ZOO-SP-003
#[test]
fn an_image_committed_in_memory_is_accepted_by_verify_and_restorable_by_a_native_run() {
    let stream = generate(&SMALL);
    let want = in_process(SMALL.slot_count, &stream);
    let full = Dir::new("conf006-full", &stream);
    run(&full.args(SMALL.slot_count, None)).unwrap();
    let want_digests = full.digests();
    for k in [0usize, 2, want.images.len() - 2] {
        let img = &want.images[k];
        let h = savepoint::validate_bytes(img).expect("module image passes validate_bytes");
        assert_eq!(h.epoch_id, k as u64 + 1);
        let d = Dir::new("conf006", &stream);
        std::fs::write(d.p("sp.a"), img).unwrap();
        let verified = savepoint::verify(&d.p("sp.a")).expect("savepoint verify");
        assert_eq!(verified.epoch_id, h.epoch_id);
        // The restore truncates dlq.bin to the image's dlq_record_offset, so that many records
        // must already exist (the module cannot write the file): supply the uninterrupted run's.
        let keep = h.dlq_record_offset as usize * 128;
        std::fs::write(d.p("dlq.bin"), &full.dlq()[..keep]).unwrap();
        // Resume the native run from the module's image: it must finish like the uninterrupted run.
        let rep = run(&d.args(SMALL.slot_count, None)).unwrap_or_else(|e| panic!("restore from image of epoch {}: {e}", k + 1));
        assert_eq!(rep.stop, StopReason::EndOfStream);
        assert_eq!(rep.last_epoch, want.images.len() as u64);
        assert_eq!(rep.records_in, stream.len() as u64 - h.ingress_record_offset, "reading resumes after the barrier");
        assert_eq!(d.digests(), want_digests, "final export and dlq.bin after restoring from epoch {}", k + 1);
    }
}
