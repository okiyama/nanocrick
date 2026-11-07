//! The observer's picture keeping (petri-design §6.4) driven by a test observer, and the
//! `Controls` handle (§7.2), without a GPU.
mod common;
use common::*;
use nanocrick::{StateTable, TickHandler};
use nc_petri::bitmap::SeedHints;
use nc_petri::colour::{colour, ColourMirror};
use nc_petri::controls::Controls;
use nc_petri::frames::channel;
use nc_petri::observe::Pictures;
use nc_petri::png::{encode, frame_path, Pixels};
use nc_petri::rules::{PetriRules, RulesOpts};
use nc_petri::slots::{kind, CellSlot};
use nc_petri::zoo::{RunOpts, Zoo};
use std::sync::Arc;

fn expected_mirror(t: &StateTable, w: u32, h: u32) -> Vec<u8> {
    let b = t.as_bytes();
    (0..(w * h) as usize).flat_map(|i| {
        let c = colour(&b[i * 64..i * 64 + 4]);
        [c[0], c[1], c[2], 255]
    })
    .collect()
}

// @spec NC-ZOO-PETRI-VIEW-009
#[test]
fn colours_are_the_live_colour_dimmed_remains_and_black_otherwise() {
    let live = CellSlot { kind: kind::LIVE, color: [200, 100, 3], ..CellSlot::default() };
    let rem = CellSlot { kind: kind::REMAINS, color: [200, 100, 3], energy: 5, ..CellSlot::default() };
    let odd = CellSlot { kind: 9, color: [200, 100, 3], ..CellSlot::default() };
    assert_eq!(colour(&live.to_bytes()), [200, 100, 3]);
    assert_eq!(colour(&rem.to_bytes()), [110, 55, 1], "REMAINS: channel × 55 / 100");
    assert_eq!(colour(&odd.to_bytes()), [0, 0, 0]);
    assert_eq!(colour(&CellSlot::default().to_bytes()), [0, 0, 0]);
}

// @spec NC-ZOO-PETRI-VIEW-011, NC-ZOO-PETRI-VIEW-014, NC-ZOO-PETRI-VIEW-013, NC-ZOO-PETRI-VIEW-028, NC-ZOO-PETRI-VIEW-024
#[test]
fn the_observer_keeps_the_colour_mirror_and_writes_timelapse_and_p_pictures_once() {
    let mut p = params(64, 36);
    p.weather = 8;
    let dir = scratch("observe");
    let sc = p.slot_count();
    let t = StateTable::new(sc);
    let (publ, mut obs) = channel(sc, 64);
    let controls = Controls::new(p);
    let mut pics = Pictures::new(&dir, p.w, p.h, 10, controls.clone());
    let mut h = PetriRules::new(&p, Arc::new(SeedHints::new()), Some(publ), RulesOpts::default());
    let mut want = std::collections::BTreeMap::new();
    for tick in 1..=40u64 {
        if tick == 13 || tick == 20 {
            controls.png(); // P at 13, and at 20 together with the timelapse
        }
        h.on_tick(tick, 0, &t);
        while obs.with_next(|f| pics.on_frame(f)).is_some() {}
        pics.poll(&obs);
        assert_eq!(pics.mirror.rgba, expected_mirror(&t, p.w, p.h), "the colour mirror after tick {tick}");
        if tick % 10 == 0 || tick == 13 {
            let rgb: Vec<u8> = pics.mirror.rgba.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect();
            want.insert(tick, encode(p.w, p.h, &rgb, Pixels::Rgb));
        }
    }
    let errs = pics.finish();
    assert!(errs.is_empty(), "{errs:?}");
    let written = pics.written();
    assert_eq!(written.len(), 5, "ticks 10, 13, 20, 30, 40, each once: {written:?}");
    for (tick, bytes) in want {
        assert_eq!(std::fs::read(frame_path(&dir, tick)).unwrap(), bytes, "tick {tick}");
    }
    assert!(frame_path(&dir, 13).ends_with("00000000000000000013.png"));
}

// @spec NC-ZOO-PETRI-VIEW-013
#[test]
fn p_is_ignored_while_the_observer_awaits_a_full_frame() {
    let p = params(64, 36);
    let dir = scratch("observe-p");
    let (_publ, obs) = channel(p.slot_count(), 4);
    let controls = Controls::new(p);
    let mut pics = Pictures::new(&dir, p.w, p.h, 0, controls.clone());
    controls.png();
    pics.poll(&obs); // nothing applied yet: awaiting the FULL frame
    assert!(pics.finish().is_empty());
    assert!(pics.written().is_empty());
    assert!(!controls.take_png_request(), "the request was consumed and dropped");
    let _ = ColourMirror::new(1, 1);
}

// @spec NC-ZOO-PETRI-CLI-023, NC-ZOO-PETRI-CLI-014
#[test]
fn the_controls_handle_drives_a_headless_run() {
    let mut p = params(64, 36);
    p.weather = 8;
    let z = fresh_zoo("controls", &p);
    let c = z.controls.clone();
    assert!(!c.finished(), "not finished before run");
    assert!(c.seed(30, 20));
    c.checkpoint();
    c.png();
    let rep = z.run_headless(RunOpts { ticks: Some(5), ..RunOpts::default() }).unwrap();
    assert!(c.finished(), "finished once run has returned");
    assert_eq!(rep.last_epoch, 1, "the checkpoint request after TICK 1");
    let recs = log(&z.dir);
    assert_eq!(recs[0].category_code, nc_petri::command::CMD_SEED);
    assert_eq!(recs[0].domain_id, 20 * 64 + 30);
    assert!(frame_path(&z.dir, 1).exists(), "P is served by the headless handler at the next tick");
    // Quit ends a headless run after a final checkpoint.
    let z2 = fresh_zoo("controls-quit", &p);
    z2.controls.quit();
    let rep = z2.run_headless(RunOpts { ticks: Some(100), ..RunOpts::default() }).unwrap();
    assert_eq!((rep.ticks, rep.last_epoch), (1, 1));
    let _ = Zoo::new(&z2.dir, p);
}
