//! Run constants (petri-design §2.4) and the manifest (§5.4).
use crate::slots::slot_count_for;

/// The constants fixed for the life of a run: recorded in the manifest and handed at
/// construction to `petri.command`, `PetriRules` and the renderer, never stored in a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    pub w: u32,
    pub h: u32,
    pub seed: u64,
    pub tick_hz: u32,
    pub checkpoint_every: u64,
    pub spawn_energy: u32,
    pub photosynthesis: u32,
    pub energy_cap: u32,
    pub longevity: u32,
    /// Weather draws per tick (`--weather`, `0` off).
    pub weather: u32,
}

/// The headless default grid (petri-design §7.1).
pub const HEADLESS_SIZE: (u32, u32) = (2560, 1440);
/// The default `--max-fps`.
pub const DEFAULT_MAX_FPS: u32 = 144;
/// `--size` range of each dimension.
pub const SIZE_RANGE: std::ops::RangeInclusive<u32> = 8..=16_384;
/// The windowed mode requires `slot_count < WINDOW_SLOT_LIMIT` (petri-design §2.1).
pub const WINDOW_SLOT_LIMIT: u64 = 1 << 26;
/// `--weather` upper bound, `2^20`.
pub const WEATHER_MAX: u32 = 1 << 20;
/// `--checkpoint-every` and `--timelapse-every` upper bound, `2^32 − 1`.
pub const TICKS_MAX: u64 = (1 << 32) - 1;

impl Default for Params {
    /// The headless defaults: `2560 × 1440` at `clamp(144, 20, 144)` Hz.
    fn default() -> Self {
        Params::with(HEADLESS_SIZE.0, HEADLESS_SIZE.1, DEFAULT_MAX_FPS)
    }
}

impl Params {
    /// The defaults for a `w × h` grid at `tick_hz` (`checkpoint_every = tick_hz × 300`).
    pub fn with(w: u32, h: u32, tick_hz: u32) -> Params {
        Params {
            w,
            h,
            seed: 1,
            tick_hz,
            checkpoint_every: u64::from(tick_hz) * 300,
            spawn_energy: default_spawn_energy(w, h, 65_535),
            photosynthesis: 1,
            energy_cap: 65_535,
            longevity: 65_536,
            weather: default_weather(w, h),
        }
    }
    /// `W × H`.
    pub fn cells(&self) -> u64 {
        u64::from(self.w) * u64::from(self.h)
    }
    /// `round_up(W × H, 1024)`.
    pub fn slot_count(&self) -> u64 {
        slot_count_for(self.cells())
    }
    /// `10^9 / tick_hz`: the virtual nanoseconds per tick.
    pub fn tick_ns(&self) -> u64 {
        1_000_000_000 / u64::from(self.tick_hz)
    }
    /// The manifest line of `key`, rendered in the manifest's format.
    pub fn manifest_value(&self, key: &str) -> String {
        match key {
            "size" => format!("{}x{}", self.w, self.h),
            "seed" => self.seed.to_string(),
            "slot_count" => self.slot_count().to_string(),
            "tick_hz" => self.tick_hz.to_string(),
            "checkpoint_every" => self.checkpoint_every.to_string(),
            "spawn_energy" => self.spawn_energy.to_string(),
            "photosynthesis" => self.photosynthesis.to_string(),
            "energy_cap" => self.energy_cap.to_string(),
            "longevity" => self.longevity.to_string(),
            "weather" => self.weather.to_string(),
            _ => unreachable!("manifest key {key}"),
        }
    }
    /// The manifest keys, in file order.
    pub const KEYS: [&'static str; 10] = ["size", "seed", "slot_count", "tick_hz", "checkpoint_every", "spawn_energy", "photosynthesis", "energy_cap", "longevity", "weather"];

    /// The manifest text: one `key=value` line per key, in order, in decimal.
    pub fn manifest_text(&self) -> String {
        Params::KEYS.iter().map(|k| format!("{k}={}\n", self.manifest_value(k))).collect()
    }

    /// Parses a manifest written by `manifest_text`; `Err` names the problem.
    pub fn parse_manifest(text: &str) -> Result<Params, String> {
        // Every key once, in order, in decimal: the text must be exactly the canonical rendering.
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() != Params::KEYS.len() {
            return Err(format!("manifest has {} lines, expected {}", lines.len(), Params::KEYS.len()));
        }
        let mut vals = Vec::new();
        for (line, key) in lines.iter().zip(Params::KEYS) {
            let v = line.strip_prefix(key).and_then(|r| r.strip_prefix('=')).ok_or_else(|| format!("manifest line {line:?} is not {key}=..."))?;
            vals.push(v);
        }
        let num = |i: usize| vals[i].parse::<u64>().map_err(|_| format!("manifest {}={} is not a decimal", Params::KEYS[i], vals[i]));
        let n32 = |i: usize| num(i).and_then(|v| u32::try_from(v).map_err(|_| format!("manifest {}={} is out of range", Params::KEYS[i], vals[i])));
        let (w, h) = parse_size(vals[0]).ok_or_else(|| format!("manifest size={} is not WxH", vals[0]))?;
        let p = Params {
            w,
            h,
            seed: num(1)?,
            tick_hz: n32(3)?,
            checkpoint_every: num(4)?,
            spawn_energy: n32(5)?,
            photosynthesis: n32(6)?,
            energy_cap: n32(7)?,
            longevity: n32(8)?,
            weather: n32(9)?,
        };
        if p.manifest_text() != text {
            return Err("manifest is not in canonical form".to_string());
        }
        p.check().map_err(|m| format!("manifest: {m}"))?;
        Ok(p)
    }

    /// The weather draws per tick (§2.4, §4.2).
    pub fn weather_draws(&self) -> u64 {
        u64::from(self.weather)
    }
    /// The ranges of petri-design §2.4 for the run constants, `spawn_energy <= energy_cap`
    /// included (manifest validation, §5.4).
    pub fn check(&self) -> Result<(), String> {
        if !SIZE_RANGE.contains(&self.w) || !SIZE_RANGE.contains(&self.h) {
            return Err(format!("size {}x{} is outside 8..=16384 in a dimension", self.w, self.h));
        }
        if !(1..=1000).contains(&self.tick_hz) {
            return Err(format!("tick_hz {} is outside 1..=1000", self.tick_hz));
        }
        if !(1..=TICKS_MAX).contains(&self.checkpoint_every) {
            return Err(format!("checkpoint_every {} is outside 1..=2^32-1", self.checkpoint_every));
        }
        if self.weather > WEATHER_MAX {
            return Err(format!("weather {} is outside 0..=2^20", self.weather));
        }
        if self.photosynthesis > 65_535 || self.energy_cap == 0 || self.longevity == 0 || self.spawn_energy == 0 {
            return Err("a run constant is out of range".into());
        }
        if self.spawn_energy > self.energy_cap {
            return Err(format!("spawn_energy {} exceeds energy_cap {}", self.spawn_energy, self.energy_cap));
        }
        Ok(())
    }
}

/// Parses `WxH` (decimal).
pub fn parse_size(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    let ok = |v: &str| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit());
    if !ok(w) || !ok(h) {
        return None;
    }
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// The default weather draws, `max(8, 256 × W × H / (2560 × 1440))`.
pub fn default_weather(w: u32, h: u32) -> u32 {
    (256 * u64::from(w) * u64::from(h) / 3_686_400).max(8) as u32
}

/// The default spawn energy, `min(energy_cap, 16 × (W + H))` (§2.4).
pub fn default_spawn_energy(w: u32, h: u32, energy_cap: u32) -> u32 {
    (16 * (u64::from(w) + u64::from(h))).min(u64::from(energy_cap)) as u32
}
