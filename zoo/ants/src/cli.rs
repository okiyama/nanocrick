//! Flags, start-up order and the manifest checks (ants-design §5.4, §9.1).
use crate::consts::{parse_arena, Params, RuleSet};
use crate::source::last_logged_tick;
use crate::zoo::{HeadlessOpts, Zoo, RUN_FILES};
use std::io::Write;
use std::path::PathBuf;

/// Parsed flags; `None` means the flag was not given.
#[derive(Clone, Debug, Default)]
pub struct Flags {
    pub ants: Option<u32>,
    pub seed: Option<u64>,
    pub arena: Option<(u32, u32)>,
    pub tick_hz: Option<u32>,
    pub checkpoint_every: Option<u32>,
    pub spawn_health: Option<u32>,
    pub rules: Option<RuleSet>,
    pub dir: Option<PathBuf>,
    pub fresh: bool,
    pub dvr_depth: Option<usize>,
    pub ant_px: Option<u32>,
    pub headless: bool,
    pub ticks: Option<u64>,
    pub swap_at: Option<u64>,
}

const USAGE: &str = "usage: nc-ants [--ants N] [--seed S] [--arena WxH] [--tick-hz F] [--checkpoint-every C] [--spawn-health H] [--rules basic|berserker] [--dir D] [--fresh] [--dvr-depth D] [--ant-px P] [--headless --ticks T [--swap-at E]]";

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

/// Step 1 of the start-up order: flag parsing and ranges.
// @spec NC-ZOO-ANTS-CLI-001
pub fn parse_flags(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().map(String::as_str).ok_or_else(|| format!("{a} needs a value"));
        match a.as_str() {
            "--ants" => f.ants = Some(num(a, val()?, 1u32, 16_777_215)?),
            "--seed" => f.seed = Some(num(a, val()?, 0u64, u64::MAX)?),
            "--arena" => {
                let v = val()?;
                let (w, h) = parse_arena(v).ok_or_else(|| format!("--arena {v:?} is not WxH"))?;
                let (ws, hs) = v.split_once('x').unwrap();
                num("--arena width", ws, 1u32, 1 << 30)?;
                num("--arena height", hs, 1u32, 1 << 30)?;
                f.arena = Some((w, h));
            }
            "--tick-hz" => f.tick_hz = Some(num(a, val()?, 1u32, 1000)?),
            "--checkpoint-every" => f.checkpoint_every = Some(num(a, val()?, 1u32, 1 << 20)?),
            "--spawn-health" => f.spawn_health = Some(num(a, val()?, 1u32, 1 << 30)?),
            "--rules" => {
                let v = val()?;
                f.rules = Some(RuleSet::parse(v).ok_or_else(|| format!("--rules {v:?} is neither basic nor berserker"))?);
            }
            "--dir" => f.dir = Some(PathBuf::from(val()?)),
            "--fresh" => f.fresh = true,
            "--dvr-depth" => f.dvr_depth = Some(num(a, val()?, 0usize, 64)?),
            "--ant-px" => f.ant_px = Some(num(a, val()?, 1u32, 16)?),
            "--headless" => f.headless = true,
            "--ticks" => f.ticks = Some(num(a, val()?, 1u64, 1 << 63)?),
            "--swap-at" => f.swap_at = Some(num(a, val()?, 1u64, u64::MAX)?),
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    if f.headless && f.ticks.is_none() {
        return Err("--headless needs --ticks T".into());
    }
    if f.swap_at.is_some() && !f.headless {
        return Err("--swap-at needs --headless".into());
    }
    Ok(f)
}

impl Flags {
    /// The run parameters from the flags and the defaults.
    pub fn params(&self) -> Params {
        let d = Params::default();
        let (w, h) = self.arena.unwrap_or((d.arena_w_mm, d.arena_h_mm));
        Params {
            ants: self.ants.unwrap_or(d.ants),
            seed: self.seed.unwrap_or(d.seed),
            tick_hz: self.tick_hz.unwrap_or(d.tick_hz),
            checkpoint_every: self.checkpoint_every.unwrap_or(d.checkpoint_every),
            arena_w_mm: w,
            arena_h_mm: h,
            spawn_health: self.spawn_health.unwrap_or(d.spawn_health),
            rules: self.rules.unwrap_or(d.rules),
        }
    }
    /// The manifest keys this invocation names, with their values rendered in manifest format.
    fn named(&self) -> Vec<(&'static str, String)> {
        let p = self.params();
        let mut v = Vec::new();
        let mut put = |given: bool, k: &'static str| {
            if given {
                v.push((k, p.manifest_value(k)));
            }
        };
        put(self.ants.is_some(), "ants");
        put(self.seed.is_some(), "seed");
        put(self.tick_hz.is_some(), "tick_hz");
        put(self.checkpoint_every.is_some(), "checkpoint_every");
        put(self.arena.is_some(), "arena");
        put(self.spawn_health.is_some(), "spawn_health");
        put(self.rules.is_some(), "rules");
        v
    }
}

/// A start-up failure: exit code and message.
pub struct Exit(pub i32, pub String);

fn usage(m: impl Into<String>) -> Exit {
    Exit(64, m.into())
}

/// Steps 2–5 of the start-up order (ants-design §5.4); returns the zoo, ready to run.
// @spec NC-ZOO-ANTS-CLI-002, NC-ZOO-ANTS-CLI-003, NC-ZOO-ANTS-CLI-004, NC-ZOO-ANTS-CLI-010, NC-ZOO-ANTS-CLI-011, NC-ZOO-ANTS-VIEW-007
pub fn startup(f: &Flags) -> Result<Zoo, Exit> {
    let dir = f.dir.clone().unwrap_or_else(|| PathBuf::from("ants-run"));
    let manifest = dir.join("manifest");
    let read_manifest = || -> Result<Option<Params>, Exit> {
        match std::fs::read_to_string(&manifest) {
            Ok(t) => Params::parse_manifest(&t).map(Some).map_err(|m| Exit(65, format!("{}: {m}", manifest.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Exit(74, format!("{}: {e}", manifest.display()))),
        }
    };
    // 2. The adapter check of the window mode, before any file is touched.
    if !f.headless {
        let sc = if f.fresh { f.params().slot_count() } else { read_manifest().ok().flatten().unwrap_or_else(|| f.params()).slot_count() };
        crate::render::probe_adapter(sc).map_err(|m| Exit(69, m))?;
    }
    // 3. --fresh deletes exactly the six run files.
    if f.fresh {
        for name in RUN_FILES {
            match std::fs::remove_file(dir.join(name)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(Exit(74, format!("{}: {e}", dir.join(name).display()))),
            }
        }
    }
    // 4. The run-directory checks.
    let (params, fresh_start) = match read_manifest()? {
        Some(m) => {
            for (k, v) in f.named() {
                let line = m.manifest_value(k);
                if v != line {
                    return Err(usage(format!("--{} {v} conflicts with the manifest's {k}={line}", k.replace('_', "-"))));
                }
            }
            (m, false)
        }
        None => {
            if let Some(name) = RUN_FILES[..5].iter().find(|n| dir.join(n).exists()) {
                return Err(usage(format!("{} holds {name} but no manifest", dir.display())));
            }
            (f.params(), true)
        }
    };
    let dvr_depth = f.dvr_depth.unwrap_or(64);
    let zoo = Zoo::new(&dir, params, dvr_depth);
    if let Some(t) = f.ticks {
        let last = last_logged_tick(&dir.join("ingress.bin")).map_err(|e| Exit(e.exit_code, e.to_string()))?;
        if let Some(l) = last.filter(|&l| t < l) {
            return Err(usage(format!("--ticks {t} is below the last logged tick {l}")));
        }
    }
    if let Some(e) = f.swap_at {
        if params.rules == RuleSet::Berserker {
            return Err(usage("--swap-at: the run already uses rules=berserker"));
        }
        let restored = zoo.restorable().map_or(0, |h| h.epoch_id);
        if e <= restored {
            return Err(usage(format!("--swap-at {e} is not above the epoch {restored} the run restores")));
        }
        let t = f.ticks.unwrap_or(0);
        if e.checked_mul(u64::from(params.checkpoint_every)).is_none_or(|x| x > t) {
            return Err(usage(format!("--swap-at {e} × checkpoint_every {} is beyond --ticks {t}", params.checkpoint_every)));
        }
    }
    // 5. A fresh start writes the manifest.
    if fresh_start {
        zoo.write_manifest(&params).map_err(|e| Exit(e.exit_code, e.to_string()))?;
    }
    Ok(zoo)
}

/// Runs `nc-ants` with `args` (without the program name); returns the exit code.
// @spec NC-ZOO-ANTS-CLI-001, NC-ZOO-ANTS-CLI-005, NC-ZOO-ANTS-SWAP-006
pub fn main_with(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let f = match parse_flags(args) {
        Ok(f) => f,
        Err(m) => {
            let _ = writeln!(err, "nc-ants: {m}\n{USAGE}");
            return 64;
        }
    };
    let zoo = match startup(&f) {
        Ok(z) => z,
        Err(Exit(code, m)) => {
            let _ = writeln!(err, "nc-ants: {m}");
            return code;
        }
    };
    let r = if f.headless {
        zoo.run_headless(HeadlessOpts { ticks: f.ticks, swap_at: f.swap_at, ..HeadlessOpts::default() }).map(|rep| {
            let _ = writeln!(out, "{}", rep.json());
        })
    } else {
        crate::render::run_window(&zoo, f.ant_px.unwrap_or(2))
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "nc-ants: {e}");
            e.exit_code
        }
    }
}
