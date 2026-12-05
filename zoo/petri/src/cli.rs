//! Flags, the start-up order and the manifest checks (petri-design §5.4, §7.1), the headless
//! entry point, and `nc-petri png` (§6.5).
use crate::colour::picture_into;
use crate::consts::{default_spawn_energy, parse_size, Params, DEFAULT_MAX_FPS, HEADLESS_SIZE, SIZE_RANGE, TICKS_MAX, WEATHER_MAX, WINDOW_SLOT_LIMIT};
use crate::frames::DEFAULT_FRAME_QUEUE;
use crate::png::{write_png, Pixels};
use crate::slots::PROFILE_CELL;
use crate::source::last_logged_tick;
use crate::zoo::{restorable, RunOpts, Zoo, RUN_FILES};
use nanocrick::savepoint;
use std::io::Write;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

/// Parsed flags; `None` means the flag was not given.
#[derive(Clone, Debug, Default)]
pub struct Flags {
    pub size: Option<(u32, u32)>,
    pub max_fps: Option<u32>,
    pub fps: Option<u32>,
    pub seed: Option<u64>,
    pub checkpoint_every: Option<u64>,
    pub spawn_energy: Option<u32>,
    pub photosynthesis: Option<u32>,
    pub energy_cap: Option<u32>,
    pub longevity: Option<u32>,
    pub weather: Option<u32>,
    pub timelapse_every: Option<u64>,
    pub frame_queue: Option<usize>,
    pub dir: Option<PathBuf>,
    pub fresh: bool,
    pub headless: bool,
    pub ticks: Option<u64>,
    pub png: Option<PathBuf>,
}

/// The monitor the start-up logic reads (§7.1): the primary monitor, else the first available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Monitor {
    /// Physical size in pixels.
    pub w: u32,
    pub h: u32,
    /// Refresh rate in millihertz, when the monitor reports one.
    pub refresh_mhz: Option<u32>,
}

/// The windowed mode's entry point: runs `nc-petri` with parsed flags (step 1 done) and returns
/// the exit code.
pub type WindowedMain = fn(&Flags, &mut dyn Write, &mut dyn Write) -> i32;

const USAGE: &str = "usage: nc-petri [--size WxH] [--max-fps M] [--fps F] [--seed S] [--checkpoint-every C] [--spawn-energy E] [--photosynthesis P] [--energy-cap X] [--longevity L] [--weather K] [--timelapse-every N] [--frame-queue Q] [--dir D] [--fresh] [--headless --ticks T [--png PATH]]\n       nc-petri png [--dir D] OUT.png";

fn num<T: std::str::FromStr + PartialOrd + std::fmt::Display>(flag: &str, v: &str, lo: T, hi: T) -> Result<T, String> {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{flag} {v:?} is not a decimal number"));
    }
    let x: T = v.parse().map_err(|_| format!("{flag} {v} is out of range {lo}..={hi}"))?;
    if x < lo || x > hi {
        return Err(format!("{flag} {v} is out of range {lo}..={hi}"));
    }
    Ok(x)
}

/// Step 1 of the start-up order: flag parsing and ranges, and the headless-only flags.
// @spec NC-ZOO-PETRI-CLI-001, NC-ZOO-PETRI-CLI-026
pub fn parse_flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().map(String::as_str).ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--size" => {
                let v = val()?;
                let (w, h) = parse_size(v).ok_or_else(|| format!("--size {v:?} is not WxH"))?;
                if !SIZE_RANGE.contains(&w) || !SIZE_RANGE.contains(&h) {
                    return Err(format!("--size {v} is outside 8..=16384 in a dimension"));
                }
                f.size = Some((w, h));
            }
            "--max-fps" => f.max_fps = Some(num(a, val()?, 20u32, 1000)?),
            "--fps" => f.fps = Some(num(a, val()?, 1u32, 1000)?),
            "--seed" => f.seed = Some(num(a, val()?, 0u64, u64::MAX)?),
            "--checkpoint-every" => f.checkpoint_every = Some(num(a, val()?, 1u64, TICKS_MAX)?),
            "--spawn-energy" => f.spawn_energy = Some(num(a, val()?, 1u32, u32::MAX)?),
            "--photosynthesis" => f.photosynthesis = Some(num(a, val()?, 0u32, 65_535)?),
            "--energy-cap" => f.energy_cap = Some(num(a, val()?, 1u32, u32::MAX)?),
            "--longevity" => f.longevity = Some(num(a, val()?, 1u32, u32::MAX)?),
            "--weather" => f.weather = Some(num(a, val()?, 0u32, WEATHER_MAX)?),
            "--timelapse-every" => f.timelapse_every = Some(num(a, val()?, 0u64, TICKS_MAX)?),
            "--frame-queue" => f.frame_queue = Some(num(a, val()?, 1usize, 65_536)?),
            "--dir" => f.dir = Some(PathBuf::from(val()?)),
            "--fresh" => f.fresh = true,
            "--headless" => f.headless = true,
            "--ticks" => f.ticks = Some(num(a, val()?, 1u64, 1 << 63)?),
            "--png" => f.png = Some(PathBuf::from(val()?)),
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    if f.headless && f.ticks.is_none() {
        return Err("--headless needs --ticks T".into());
    }
    if !f.headless && f.ticks.is_some() {
        return Err("--ticks needs --headless".into());
    }
    if !f.headless && f.png.is_some() {
        return Err("--png needs --headless".into());
    }
    Ok(f)
}

impl Flags {
    /// The run directory (`--dir`, default `petri-run`).
    pub fn dir(&self) -> PathBuf {
        self.dir.clone().unwrap_or_else(|| PathBuf::from("petri-run"))
    }
    /// The run constants of a fresh start from the flags and the defaults of §7.1; `monitor`
    /// gives the windowed defaults of size and tick rate, the headless ones apply without it.
    // @spec NC-ZOO-PETRI-CLI-002, NC-ZOO-PETRI-CLI-003, NC-ZOO-PETRI-CLI-026, NC-ZOO-PETRI-CLI-027
    pub fn params(&self, monitor: Option<&Monitor>, windowed: bool) -> Params {
        let max = self.max_fps.unwrap_or(DEFAULT_MAX_FPS);
        let (w, h) = self.size.unwrap_or_else(|| monitor.map_or(HEADLESS_SIZE, |m| (m.w, m.h)));
        let hz = self.fps.unwrap_or_else(|| {
            if windowed {
                let mhz = monitor.and_then(|m| m.refresh_mhz).unwrap_or(60_000);
                ((u64::from(mhz) + 500) / 1000).clamp(20, u64::from(max)) as u32
            } else {
                144u32.clamp(20, max)
            }
        });
        let mut p = Params::with(w, h, hz);
        self.overlay(&mut p);
        if self.spawn_energy.is_none() {
            p.spawn_energy = default_spawn_energy(p.w, p.h, p.energy_cap);
        }
        p
    }
    /// Replaces the values of `p` that a flag gives.
    fn overlay(&self, p: &mut Params) {
        if let Some((w, h)) = self.size {
            (p.w, p.h) = (w, h);
        }
        if let Some(v) = self.fps {
            p.tick_hz = v;
        }
        if let Some(v) = self.seed {
            p.seed = v;
        }
        if let Some(v) = self.checkpoint_every {
            p.checkpoint_every = v;
        }
        if let Some(v) = self.spawn_energy {
            p.spawn_energy = v;
        }
        if let Some(v) = self.photosynthesis {
            p.photosynthesis = v;
        }
        if let Some(v) = self.energy_cap {
            p.energy_cap = v;
        }
        if let Some(v) = self.longevity {
            p.longevity = v;
        }
        if let Some(v) = self.weather {
            p.weather = v;
        }
    }
    /// The manifest keys this invocation names, with the flag spelling and the value rendered
    /// in manifest format.
    fn named(&self) -> Vec<(&'static str, &'static str, String)> {
        let mut p = Params::default();
        self.overlay(&mut p);
        let mut v = Vec::new();
        let mut put = |given: bool, k: &'static str, flag: &'static str| {
            if given {
                v.push((k, flag, p.manifest_value(k)));
            }
        };
        put(self.size.is_some(), "size", "--size");
        put(self.seed.is_some(), "seed", "--seed");
        put(self.fps.is_some(), "tick_hz", "--fps");
        put(self.checkpoint_every.is_some(), "checkpoint_every", "--checkpoint-every");
        put(self.spawn_energy.is_some(), "spawn_energy", "--spawn-energy");
        put(self.photosynthesis.is_some(), "photosynthesis", "--photosynthesis");
        put(self.energy_cap.is_some(), "energy_cap", "--energy-cap");
        put(self.longevity.is_some(), "longevity", "--longevity");
        put(self.weather.is_some(), "weather", "--weather");
        v
    }
    /// The run options of these flags.
    pub fn run_opts(&self) -> RunOpts {
        RunOpts { ticks: self.ticks, png: self.png.clone(), timelapse_every: self.timelapse_every.unwrap_or(0), frame_queue: self.frame_queue.unwrap_or(DEFAULT_FRAME_QUEUE), ..RunOpts::default() }
    }
}

/// A start-up failure: exit code and message.
#[derive(Debug)]
pub struct Exit(pub i32, pub String);

fn usage(m: impl Into<String>) -> Exit {
    Exit(64, m.into())
}

/// Reads and validates `<dir>/manifest` (§5.4): `Ok(None)` when absent, exit 65 when malformed.
// @spec NC-ZOO-PETRI-CLI-018
pub fn read_manifest(dir: &Path) -> Result<Option<Params>, Exit> {
    let manifest = dir.join("manifest");
    match std::fs::read_to_string(&manifest) {
        Ok(t) => Params::parse_manifest(&t).map(Some).map_err(|m| Exit(65, format!("{}: {m}", manifest.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Exit(65, format!("{}: {e}", manifest.display()))),
    }
}

/// Steps 1 (manifest part) to 5 of the start-up order (§5.4); returns the zoo, ready to run.
/// In windowed mode `monitor` is the monitor (`None` when there is none) and
/// `adapter_check(slot_count)` the window's checks of its adapter and surface (`Err` names what
/// is missing, exit 69); headless passes `None` and a check that is never called.
// @spec NC-ZOO-PETRI-CLI-004, NC-ZOO-PETRI-CLI-005, NC-ZOO-PETRI-CLI-006, NC-ZOO-PETRI-CLI-007, NC-ZOO-PETRI-CLI-008, NC-ZOO-PETRI-CLI-009, NC-ZOO-PETRI-CLI-017, NC-ZOO-PETRI-CLI-021, NC-ZOO-PETRI-CLI-024, NC-ZOO-PETRI-CLI-025
pub fn startup(f: &Flags, monitor: Option<Monitor>, adapter_check: &mut dyn FnMut(u64) -> Result<(), String>) -> Result<Zoo, Exit> {
    let dir = f.dir();
    // 1. The manifest, when resuming: validated, and the source of every value not flagged.
    let manifest = if f.fresh { None } else { read_manifest(&dir)? };
    let windowed = !f.headless;
    let mut params = match &manifest {
        Some(m) => {
            let mut p = *m;
            f.overlay(&mut p);
            p
        }
        None => {
            // 2. A windowed fresh start reads the monitor for the values not flagged.
            if windowed && f.size.is_none() {
                match monitor {
                    None => return Err(usage("no monitor is available; give --size")),
                    Some(m) if !SIZE_RANGE.contains(&m.w) || !SIZE_RANGE.contains(&m.h) => {
                        return Err(usage(format!("the monitor's size {}x{} is outside 8..=16384; give --size", m.w, m.h)));
                    }
                    Some(_) => {}
                }
            }
            f.params(if windowed { monitor.as_ref() } else { None }, windowed)
        }
    };
    if windowed {
        if params.slot_count() >= WINDOW_SLOT_LIMIT {
            return Err(usage(format!("a {}x{} grid needs {} slots; the window takes fewer than 2^26", params.w, params.h, params.slot_count())));
        }
        adapter_check(params.slot_count()).map_err(|m| Exit(69, m))?;
    }
    // 3. --fresh deletes exactly the six run files and frames/.
    if f.fresh {
        for name in RUN_FILES {
            match std::fs::remove_file(dir.join(name)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(Exit(74, format!("{}: {e}", dir.join(name).display()))),
            }
        }
        match std::fs::remove_dir_all(dir.join("frames")) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(Exit(74, format!("{}: {e}", dir.join("frames").display()))),
        }
    }
    // 4. The run-directory checks.
    let fresh_start = match &manifest {
        Some(m) => {
            for (k, flag, v) in f.named() {
                let line = m.manifest_value(k);
                if v != line {
                    return Err(usage(format!("{flag} {v} conflicts with the manifest's {k}={line}")));
                }
            }
            params = *m;
            false
        }
        None => {
            if let Some(name) = RUN_FILES[..5].iter().find(|n| dir.join(n).exists()) {
                return Err(usage(format!("{} holds {name} but no manifest", dir.display())));
            }
            true
        }
    };
    if params.spawn_energy > params.energy_cap {
        return Err(usage(format!("spawn_energy {} exceeds energy_cap {}", params.spawn_energy, params.energy_cap)));
    }
    if let Some(t) = f.ticks {
        let last = last_logged_tick(&dir.join("ingress.bin")).map_err(|e| Exit(e.exit_code, e.to_string()))?;
        if let Some(l) = last.filter(|&l| t <= l) {
            return Err(usage(format!("--ticks {t} is not above the last logged tick {l}")));
        }
    }
    let zoo = Zoo::new(&dir, params);
    // 5. A fresh start creates the directory and writes the manifest.
    if fresh_start {
        zoo.write_manifest().map_err(|e| Exit(e.exit_code, e.to_string()))?;
    }
    Ok(zoo)
}

/// Runs `nc-petri` with `args` (without the program name); returns the exit code.
pub fn main_with(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    main_with_window(args, out, err, Some(windowed_main))
}

/// `main_with` with the windowed entry point injected (`None`: windowed mode exits 69; tests).
// @spec NC-ZOO-PETRI-CLI-001, NC-ZOO-PETRI-CLI-010, NC-ZOO-PETRI-CLI-019
pub fn main_with_window(args: &[String], out: &mut dyn Write, err: &mut dyn Write, windowed: Option<WindowedMain>) -> i32 {
    if args.first().map(String::as_str) == Some("png") {
        return png_main(&args[1..], err);
    }
    let f = match parse_flags(args) {
        Ok(f) => f,
        Err(m) => {
            let _ = writeln!(err, "nc-petri: {m}\n{USAGE}");
            return 64;
        }
    };
    if !f.headless {
        return match windowed {
            Some(run) => run(&f, out, err),
            None => {
                let _ = writeln!(err, "nc-petri: the windowed mode is not available in this build");
                69
            }
        };
    }
    let zoo = match startup(&f, None, &mut |_| Ok(())) {
        Ok(z) => z,
        Err(Exit(code, m)) => {
            let _ = writeln!(err, "nc-petri: {m}");
            return code;
        }
    };
    match zoo.run_headless(f.run_opts()) {
        Ok(rep) => {
            let _ = writeln!(out, "{}", rep.json());
            0
        }
        Err(e) => {
            let _ = writeln!(err, "nc-petri: {e}");
            e.exit_code
        }
    }
}

/// `nc-petri png [--dir D] OUT.png` (§6.5).
// @spec NC-ZOO-PETRI-VIEW-016, NC-ZOO-PETRI-VIEW-017, NC-ZOO-PETRI-VIEW-018, NC-ZOO-PETRI-VIEW-026, NC-ZOO-PETRI-VIEW-027
pub fn png_main(args: &[String], err: &mut dyn Write) -> i32 {
    let fail = |err: &mut dyn Write, code: i32, m: String| {
        let _ = writeln!(err, "nc-petri png: {m}");
        code
    };
    // 1. At most --dir D and exactly one output path.
    let out = |o: &String| !o.starts_with("--");
    let (dir, outp) = match args {
        [o] if out(o) => (PathBuf::from("petri-run"), PathBuf::from(o)),
        [a, d, o] if a == "--dir" && out(o) => (PathBuf::from(d), PathBuf::from(o)),
        [o, a, d] if a == "--dir" && out(o) => (PathBuf::from(d), PathBuf::from(o)),
        _ => return fail(err, 64, format!("expected at most --dir D and exactly one output path\n{USAGE}")),
    };
    // 2. The manifest.
    let p = match read_manifest(&dir) {
        Ok(Some(p)) => p,
        Ok(None) => return fail(err, 65, format!("{} holds no manifest", dir.display())),
        Err(Exit(_, m)) => return fail(err, 65, m),
    };
    // 3. The valid file with the greater epoch, of the run's profile and slot count.
    let Some((file, h)) = restorable(&dir) else {
        return fail(err, 66, format!("{} holds no valid savepoint", dir.display()));
    };
    if h.profile_id != PROFILE_CELL || h.slot_count != p.slot_count() {
        return fail(err, 65, format!("{}: profile {:#06x} with {} slots is not the manifest's run", file.display(), h.profile_id, h.slot_count));
    }
    // 4. The slot region, checked against the header's state_root.
    let mut region = vec![0u8; p.slot_count() as usize * 64];
    let read = std::fs::File::open(&file).and_then(|fh| fh.read_exact_at(&mut region, 4096));
    if let Err(e) = read {
        return fail(err, 65, format!("{}: {e}", file.display()));
    }
    if savepoint::merkle_root(&region) != h.state_root {
        return fail(err, 65, format!("{}: the slot region does not match state_root", file.display()));
    }
    // 5. The picture.
    let mut pic = vec![0u8; p.cells() as usize * 3];
    picture_into(&region, p.w, p.h, &mut pic);
    match write_png(&outp, p.w, p.h, &pic, Pixels::Rgb) {
        Ok(()) => 0,
        Err(e) => fail(err, 74, format!("{}: {e}", outp.display())),
    }
}

/// The windowed mode (§7.2): opens the window, runs steps 2–5 of the start-up order inside the
/// event loop with the primary monitor and the window adapter's check, then runs the dish paced
/// with the window as the observer. Returns the exit code.
// @spec NC-ZOO-PETRI-CLI-011, NC-ZOO-PETRI-CLI-015
pub fn windowed_main(f: &Flags, _out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    use crate::frames::channel;
    use crate::observe::Pictures;
    use crate::render::{run_window, Session, WindowExit};
    let opts = f.run_opts();
    let r = run_window(|monitor, check| {
        let zoo = startup(f, monitor, check).map_err(|Exit(c, m)| WindowExit::new(c, m))?;
        let p = zoo.params;
        let (publisher, observer) = channel(p.slot_count(), opts.frame_queue);
        let pictures = Pictures::new(&zoo.dir, p.w, p.h, opts.timelapse_every, zoo.controls.clone());
        let controls = zoo.controls.clone();
        let sim = Box::new(move || zoo.run_windowed(publisher).map(|_| ()).map_err(|e| WindowExit::new(e.exit_code, e.to_string())));
        Ok(Session { w: p.w, h: p.h, slot_count: p.slot_count(), observer, controls, pictures, sim })
    });
    match r {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "nc-petri: {}", e.message);
            e.code
        }
    }
}
