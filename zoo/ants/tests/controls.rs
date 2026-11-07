//! Pacing, pause, viewer spawns, quit and the frame handoff (ants-design §5.3, §6.1, §9.2).
mod common;
use common::*;
use nanocrick::abi::status;
use nanocrick::prelude::*;
use nc_ants::command::CMD_SPAWN;
use nc_ants::frames::Frames;
use nc_ants::slots::{pack_cas, state, AntSlot};
use nc_ants::source::{AntSource, SourceOpts};
use nc_ants::zoo::{HeadlessOpts, Zoo};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn zero() -> WireRecord {
    <WireRecord as bytemuck::Zeroable>::zeroed()
}

// @spec NC-ZOO-ANTS-CLI-006
#[test]
fn windowed_frames_are_paced_and_replayed_records_are_not() {
    let mut p = params(10);
    p.tick_hz = 50; // 20 ms per tick
    let dir = scratch("pace");
    let z = Zoo::new(&dir, p, 0);
    let mut s = AntSource::open(&dir.join("ingress.bin"), &p, z.controls.clone(), SourceOpts { paced: true, last_tick: Some(8), ..SourceOpts::default() }).unwrap();
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 4096];
    s.pull(&mut buf).unwrap(); // initial records and TICK 1
    let t0 = Instant::now();
    let mut ticks = 0;
    while s.pull(&mut buf).unwrap() > 0 {
        ticks += 1;
    }
    assert_eq!(ticks, 7);
    let el = t0.elapsed();
    assert!(el >= Duration::from_millis(7 * 20 - 5), "7 generated ticks took {el:?}");
    // The same log replayed: unpaced.
    let mut s = AntSource::open(&dir.join("ingress.bin"), &p, z.controls.clone(), SourceOpts { paced: true, last_tick: Some(8), ..SourceOpts::default() }).unwrap();
    s.seek(0).unwrap();
    let t0 = Instant::now();
    let mut n = 0;
    while s.pull(&mut buf).unwrap() > 0 {
        n += 1;
    }
    assert_eq!(n, 8);
    assert!(t0.elapsed() < Duration::from_millis(60), "replay took {:?}", t0.elapsed());
}

// @spec NC-ZOO-ANTS-CLI-007
#[test]
fn pause_finishes_the_frame_then_blocks_until_resume_or_quit() {
    let p = params(10); // checkpoint_every 4
    let dir = scratch("pause");
    let z = Zoo::new(&dir, p, 0);
    let c = z.controls.clone();
    let mut s = AntSource::open(&dir.join("ingress.bin"), &p, c.clone(), SourceOpts::default()).unwrap();
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 4096];
    for _ in 0..3 {
        s.pull(&mut buf).unwrap(); // through TICK 3
    }
    c.pause();
    // The request lands at a frame boundary (after TICK 3), so the next pull blocks.
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || {
        let mut buf = vec![zero(); 4096];
        let n = s.pull(&mut buf).unwrap();
        tx.send(buf[..n].to_vec()).unwrap();
        let n2 = s.pull(&mut buf).unwrap();
        (s, n2)
    });
    std::thread::sleep(Duration::from_millis(80));
    assert!(rx.try_recv().is_err(), "pull returned while paused");
    assert!(c.is_quiescent());
    c.resume();
    let got = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!((got[0].status_flag, got[0].sequence_id, got[1].status_flag), (status::TICK, 4, status::CHECKPOINT));
    let (mut s, n2) = h.join().unwrap();
    assert!(n2 > 0);
    // Pausing, then quitting: the blocked pull returns 0.
    c.pause();
    let h = std::thread::spawn(move || {
        let mut buf = vec![zero(); 4096];
        s.pull(&mut buf).unwrap()
    });
    std::thread::sleep(Duration::from_millis(50));
    assert!(c.wait_quiescent());
    c.quit();
    assert_eq!(h.join().unwrap(), 0);
}

// @spec NC-ZOO-ANTS-CLI-008
#[test]
fn a_viewer_spawn_fills_the_lowest_free_slots_of_the_newest_frame() {
    let p = params(10);
    let sc = p.slot_count() as usize;
    let z = Zoo::new(&scratch("spawn"), p, 0);
    let mut frame = vec![AntSlot::default(); sc];
    for (i, a) in frame.iter_mut().enumerate().take(200).skip(1) {
        a.colony_and_state = pack_cas(0, state::FORAGE, 0);
        a.health = 5;
        if i % 3 == 0 {
            a.colony_and_state = pack_cas(1, state::DEAD, 0);
        }
    }
    z.controls.frames().publish(7, bytemuck::cast_slice(&frame));
    let n = z.controls.spawn(1, 12_345, 67_890);
    assert_eq!(n, 64);
    let m = z.controls.spawn(0, 1, 2);
    assert_eq!(m, 64);
    let q = queued(&z);
    let slots: Vec<u32> = q.iter().map(|r| r.domain_id).collect();
    let mut want: Vec<u32> = (1..200u32).filter(|i| i % 3 == 0).collect();
    want.extend(200..300);
    want.truncate(128);
    // `(1..200).filter(..)` gives 66 DEAD slots; then the EMPTY slots from 200.
    assert_eq!(slots, want);
    let blue_nest = p.consts().blue_nest();
    for r in &q[..64] {
        let (a, b, c, _) = nc_ants::command::abcd(r);
        assert_eq!((r.category_code, a, b, c), (CMD_SPAWN, 12_345, 67_890, 1));
        assert_eq!((r.payload_i32(0), r.payload_i32(4)), blue_nest);
    }
    let red_nest = p.consts().red_nest();
    assert!(q[64..].iter().all(|r| nc_ants::command::abcd(r).2 == 0 && (r.payload_i32(0), r.payload_i32(4)) == red_nest));
    let seeds: std::collections::BTreeSet<i32> = q.iter().map(|r| nc_ants::command::abcd(r).3).collect();
    assert!(seeds.len() > 100, "seeds come from the viewer's stream");
}

fn queued(z: &Zoo) -> Vec<WireRecord> {
    // Drain through a source: the queued commands open its first frame.
    let dir = scratch("spawn-src");
    let mut p = z.params;
    p.ants = 1;
    let mut s = AntSource::open(&dir.join("ingress.bin"), &p, z.controls.clone(), SourceOpts::default()).unwrap();
    s.seek(0).unwrap();
    let mut buf = vec![zero(); 4096];
    let n = s.pull(&mut buf).unwrap();
    buf[2..n].iter().filter(|r| r.status_flag == status::NORMAL).copied().collect()
}

// @spec NC-ZOO-ANTS-CLI-009
#[test]
fn quit_ends_input_at_the_next_pull_and_the_run_returns() {
    let p = params(500);
    let z = Arc::new(fresh_zoo("quit", &p, 0));
    let z2 = z.clone();
    let h = std::thread::spawn(move || z2.run_headless(HeadlessOpts::default()).unwrap());
    while z.controls.frames().with_newest(|t, _| t).unwrap_or(0) < 6 {
        std::thread::sleep(Duration::from_millis(1));
    }
    z.controls.quit();
    let r = h.join().unwrap();
    assert_eq!(r.stop, StopReason::EndOfInput);
    assert!(r.ticks >= 6);
}

// @spec NC-ZOO-ANTS-VIEW-001
#[test]
fn the_handler_publishes_each_tick_into_the_triple_buffer_newest_wins() {
    let f = Arc::new(Frames::new(128));
    assert!(f.with_newest(|t, _| t).is_none());
    f.publish(1, &[1u8; 128]);
    f.publish(2, &[2u8; 128]);
    assert_eq!(f.take_new(|t, b| (t, b[0])), Some((2, 2)), "the reader takes the newest complete frame");
    assert_eq!(f.take_new(|t, _| t), None);
    assert_eq!(f.with_newest(|t, b| (t, b[127])), Some((2, 2)));
    // The writer never waits: a reader holding a frame does not stop publication.
    let f2 = f.clone();
    let reader = std::thread::spawn(move || {
        f2.with_newest(|_, _| std::thread::sleep(Duration::from_millis(100)));
    });
    std::thread::sleep(Duration::from_millis(10));
    let t0 = Instant::now();
    for t in 3..1_000 {
        f.publish(t, &[t as u8; 128]);
    }
    assert!(t0.elapsed() < Duration::from_millis(80));
    reader.join().unwrap();
    assert_eq!(f.take_new(|t, b| (t, b[0])), Some((999, 999u64 as u8)));
    // Through the pipeline: the last published frame is the tick the handler last ran.
    let p = params(300);
    let z = fresh_zoo("frames", &p, 0);
    z.run_headless(HeadlessOpts { ticks: Some(5), ..HeadlessOpts::default() }).unwrap();
    assert_eq!(z.controls.frames().with_newest(|t, _| t), Some(5));
}
