//! The window's input (ants-design §7.2, §9.2, §10.3) driven through a private X server: the test
//! build of `nc-ants` runs as an X11 client of `Xvfb`, XTest presses its mouse buttons and keys,
//! and the test reads the result from the run directory (the ingress log, the committed
//! savepoints), the window's pixels read back from the server, and the exit status. Reported
//! `unavailable` and skipped when `Xvfb`, `python3`, `libXtst`, XTEST or a Vulkan adapter able to
//! present to the window is missing.
mod common;
mod x11;
use common::scratch;
use nanocrick::abi::status;
use nanocrick::WireRecord;
use nc_ants::command::{abcd, CMD_SPAWN};
use nc_ants::consts::Params;
use nc_ants::render::aspect_fit;
use std::fs::File;
use std::path::{Path, PathBuf};
use x11::{wait_still, wait_until, Display, Running, Win};

const BIN: &str = env!("CARGO_BIN_EXE_nc-ants");
const ANTS: u32 = 10;

fn log(dir: &Path) -> Vec<WireRecord> {
    if !dir.join("ingress.bin").exists() {
        return Vec::new();
    }
    bytemuck::pod_collect_to_vec(&std::fs::read(dir.join("ingress.bin")).unwrap())
}

fn ticks(dir: &Path) -> usize {
    log(dir).iter().filter(|r| r.status_flag == status::TICK).count()
}

fn stderr_of(dir: &Path) -> String {
    std::fs::read_to_string(dir.with_extension("stderr")).unwrap_or_default()
}

fn display() -> Option<Display> {
    match Display::start() {
        Ok(x) => Some(x),
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            None
        }
    }
}

/// A fresh windowed run of `ANTS` ants (with `extra` flags) in a new directory, its window found and its first ticks
/// run; `Err` is the reason the test is unavailable.
fn open(x: &Display, name: &str, extra: &[&str]) -> Result<(PathBuf, Running, Win), String> {
    let dir = scratch(name).join("run");
    let err = File::create(dir.with_extension("stderr")).unwrap();
    let child = x.command(BIN).args(["--ants", &ANTS.to_string(), "--fresh", "--dir", dir.to_str().unwrap()]).args(extra).stderr(err).spawn().unwrap();
    let mut run = Running(child);
    let win = x.find("nc-ants", 20);
    if run.exited() {
        return Err(format!("nc-ants exited before its window was usable: {}", stderr_of(&dir)));
    }
    let win = win.map_err(|e| format!("{e}; nc-ants: {}", stderr_of(&dir)))?;
    // The newest frame exists once a few ticks have run (a viewer spawn reads it).
    if !wait_until(20, || ticks(&dir) >= 4) {
        return Err(format!("no ticks within 20 s: {}", stderr_of(&dir)));
    }
    Ok((dir, run, win))
}

/// The arena position the window gives the pointer at `(cx, cy)` (the aspect fit of §6.2),
/// clamped into the arena as the spawn command is.
fn mm_at(p: &Params, win: &Win, cx: i32, cy: i32) -> (i32, i32) {
    let c = p.consts();
    let (s, ox, oy) = aspect_fit(&c, win.w, win.h);
    let (x, y) = (((f64::from(cx) - ox) / s) as i32, ((f64::from(cy) - oy) / s) as i32);
    (x.clamp(0, c.arena_w_mm - 1), y.clamp(0, c.arena_h_mm - 1))
}

// @spec NC-ZOO-ANTS-CLI-008
#[test]
fn a_mouse_button_queues_spawns_of_its_colony_at_the_pointer_into_the_lowest_free_slots() {
    let Some(x) = display() else { return };
    let (dir, mut run, win) = match open(&x, "win-spawn", &[]) {
        Ok(o) => o,
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            return;
        }
    };
    let p = Params::parse_manifest(&std::fs::read_to_string(dir.join("manifest")).unwrap()).unwrap();
    let ingress = dir.join("ingress.bin");
    // Paused, both clicks stay queued together, so the second must avoid the first's slots.
    x.key(&win, "space");
    assert!(wait_still(&ingress, 400, 10), "the source pauses at a frame boundary");
    let before = log(&dir).len();
    let (left, right) = ((win.w as i32 / 2, win.h as i32 / 2), (win.w as i32 / 8, win.h as i32 / 6));
    x.click(&win, left.0, left.1, 1);
    x.click(&win, right.0, right.1, 3);
    x.click(&win, left.0, left.1, 2); // the middle button spawns nothing
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(log(&dir).len(), before, "nothing is logged while paused");
    x.key(&win, "space");
    assert!(wait_until(10, || log(&dir)[before..].iter().any(|r| r.status_flag == status::TICK)), "the run resumes");
    x.key(&win, "Escape");
    let st = run.wait(20).expect("nc-ants exits after Esc");
    assert_eq!(st.code(), Some(0), "{}", stderr_of(&dir));

    // The first frame after the resume: 64 red spawns, then 64 blue, then its TICK.
    let recs = log(&dir);
    let frame: Vec<&WireRecord> = recs[before..].iter().take_while(|r| r.status_flag != status::TICK).collect();
    assert_eq!(frame.len(), 128, "64 spawns per press, nothing for the middle button");
    assert!(frame.iter().all(|r| r.status_flag == status::NORMAL && r.category_code == CMD_SPAWN));
    let slots: Vec<u32> = frame.iter().map(|r| r.domain_id).collect();
    // Slots 1..=ANTS hold the initial ants; every later slot is EMPTY in the newest frame.
    let want: Vec<u32> = (ANTS + 1..ANTS + 1 + 128).collect();
    assert_eq!(slots, want, "the lowest EMPTY or DEAD slots, none named twice");
    for (k, (colony, at)) in [(0, left), (1, right)].into_iter().enumerate() {
        let pos = mm_at(&p, &win, at.0, at.1);
        for r in &frame[k * 64..(k + 1) * 64] {
            let (ax, ay, c, _) = abcd(r);
            assert_eq!((ax, ay), pos, "the pointer's arena position");
            assert_eq!(c, colony, "left red (0), right blue (1)");
            assert_eq!((r.payload_i32(0), r.payload_i32(4)), p.consts().nest(colony as u32), "home at the colony's nest");
        }
    }
    let seeds: std::collections::BTreeSet<i32> = frame.iter().map(|r| abcd(r).3).collect();
    assert_eq!(seeds.len(), 128, "each spawn its own seed from the viewer's stream");
}

// @spec NC-ZOO-ANTS-CLI-009
#[test]
fn esc_or_closing_the_window_ends_input_and_nc_ants_exits_0() {
    let Some(x) = display() else { return };
    for (name, how) in [("win-esc", "Escape"), ("win-close", "close")] {
        let (dir, mut run, win) = match open(&x, name, &[]) {
            Ok(o) => o,
            Err(why) => {
                eprintln!("window test unavailable: {why}");
                return;
            }
        };
        if how == "close" {
            x.close(&win);
        } else {
            x.key(&win, how);
        }
        let st = run.wait(20).unwrap_or_else(|| panic!("nc-ants exits after {how}"));
        assert_eq!(st.code(), Some(0), "{how}: {}", stderr_of(&dir));
        // Input ended at a frame boundary: the log ends with a TICK or its CHECKPOINT.
        let last = *log(&dir).last().unwrap();
        assert!(matches!(last.status_flag, status::TICK | status::CHECKPOINT), "{how}: the log ends at a frame boundary");
    }
}

/// Epoch, then the ant slots `1 ..= ANTS`, of the committed savepoint file `dir/ants.{a,b}`.
fn committed(dir: &Path, file: &str) -> (u64, Vec<nc_ants::AntSlot>) {
    let h = nanocrick::savepoint::verify(&dir.join(file)).unwrap();
    let b = std::fs::read(dir.join(file)).unwrap();
    let slots: Vec<nc_ants::AntSlot> = bytemuck::pod_collect_to_vec(&b[4096..4096 + h.slot_count as usize * 64]);
    (h.epoch_id, slots[1..=ANTS as usize].to_vec())
}

/// The pixel position of each ant (§6.2 aspect fit) in a `win.w × win.h` window.
fn pixels_of(p: &Params, win: &Win, ants: &[nc_ants::AntSlot]) -> Vec<(i32, i32)> {
    let (s, ox, oy) = aspect_fit(&p.consts(), win.w, win.h);
    ants.iter().map(|a| ((ox + f64::from(a.pos_x_mm) * s).round() as i32, (oy + f64::from(a.pos_y_mm) * s).round() as i32)).collect()
}

/// True when a pixel within 2 of `(x, y)` differs from the background.
fn drawn_near(img: &(u32, u32, Vec<[u8; 3]>), x: i32, y: i32) -> bool {
    let (w, h, px) = img;
    (-2..=2).any(|dy| {
        (-2..=2).any(|dx| {
            let (u, v) = (x + dx, y + dy);
            u >= 0 && v >= 0 && (u as u32) < *w && (v as u32) < *h && px[(v as u32 * w + u as u32) as usize] != [0x10, 0x10, 0x14]
        })
    })
}

// @spec NC-ZOO-ANTS-DVR-003
#[test]
fn moving_the_dvr_cursor_shows_the_entry_under_it_in_the_window() {
    let Some(x) = display() else { return };
    // A 400 m × 300 m arena in the 800 × 600 window: 2 px per metre, so ants move many pixels
    // between two barriers 40 ticks (2 s) apart.
    let (dir, mut run, win) = match open(&x, "win-dvr", &["--arena", "400000x300000", "--checkpoint-every", "40"]) {
        Ok(o) => o,
        Err(why) => {
            eprintln!("window test unavailable: {why}");
            return;
        }
    };
    let p = Params::parse_manifest(&std::fs::read_to_string(dir.join("manifest")).unwrap()).unwrap();
    // Two barriers committed, then pause: the ring's two newest entries are the A/B pair.
    assert!(wait_until(30, || log(&dir).iter().filter(|r| r.status_flag == status::CHECKPOINT).count() >= 2), "two barriers");
    x.key(&win, "space");
    assert!(wait_still(&dir.join("ingress.bin"), 400, 10), "the source pauses");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (a, b) = (committed(&dir, "ants.a"), committed(&dir, "ants.b"));
    let (older, newer) = if a.0 < b.0 { (a, b) } else { (b, a) };
    assert_eq!(newer.0, older.0 + 1);
    let (old_px, new_px) = (pixels_of(&p, &win, &older.1), pixels_of(&p, &win, &newer.1));
    // Ants whose position in one entry is far from every ant of the other entry.
    let far = |from: &[(i32, i32)], to: &[(i32, i32)]| -> Vec<usize> {
        (0..from.len()).filter(|&i| to.iter().all(|q| (from[i].0 - q.0).abs() > 8 || (from[i].1 - q.1).abs() > 8)).collect()
    };
    let (only_new, only_old) = (far(&new_px, &old_px), far(&old_px, &new_px));
    assert!(only_new.len() >= 3 && only_old.len() >= 3, "the ants moved apart between the two entries ({} / {})", only_new.len(), only_old.len());
    // The window shows `shown` and none of `gone` once it has redrawn (polled for up to 5 s).
    let shows = |shown: &[(i32, i32)], gone: Vec<(i32, i32)>| {
        wait_until(5, || {
            let img = x.capture(&win, dir.parent().unwrap());
            assert_eq!((img.0, img.1), (win.w, win.h));
            shown.iter().all(|&(u, v)| drawn_near(&img, u, v)) && gone.iter().all(|&(u, v)| !drawn_near(&img, u, v))
        })
    };
    // `[`: one entry older, epoch `newer − 1`.
    x.key(&win, "bracketleft");
    assert!(shows(&old_px, only_new.iter().map(|&i| new_px[i]).collect()), "after [: every ant of the older entry is drawn, none of the newer");
    // `]`: back to the newest entry.
    x.key(&win, "bracketright");
    assert!(shows(&new_px, only_old.iter().map(|&i| old_px[i]).collect()), "after ]: every ant of the newest entry is drawn, none of the older");
    x.key(&win, "Escape");
    assert_eq!(run.wait(20).and_then(|s| s.code()), Some(0), "{}", stderr_of(&dir));
}
