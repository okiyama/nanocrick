//! Run constants and run parameters (ants-design §2.3, §5.4, §9.1).
use crate::slots::slot_count_for;

/// The two rule sets (ants-design §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleSet {
    /// "Basic Movement": `move`.
    Basic,
    /// "Berserker Rage + PheromoneSwarm": `move`, `combat`, `pheromone`.
    Berserker,
}

impl RuleSet {
    /// The manifest spelling.
    pub fn name(self) -> &'static str {
        match self {
            RuleSet::Basic => "basic",
            RuleSet::Berserker => "berserker",
        }
    }
    /// Parses the manifest spelling.
    pub fn parse(s: &str) -> Option<RuleSet> {
        match s {
            "basic" => Some(RuleSet::Basic),
            "berserker" => Some(RuleSet::Berserker),
            _ => None,
        }
    }
}

/// Constants fixed for the life of a run and handed to the operator, the handler and the
/// renderer at construction, never stored in a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConsts {
    pub arena_w_mm: i32,
    pub arena_h_mm: i32,
    pub spawn_health: i32,
}

impl RunConsts {
    /// The red nest `(w / 4, h / 2)`.
    pub fn red_nest(&self) -> (i32, i32) {
        ((self.arena_w_mm as u64 / 4) as i32, self.arena_h_mm / 2)
    }
    /// The blue nest `(3 w / 4, h / 2)`, the product in `u64`.
    pub fn blue_nest(&self) -> (i32, i32) {
        ((3 * self.arena_w_mm as u64 / 4) as i32, self.arena_h_mm / 2)
    }
    /// The nest of `colony`.
    pub fn nest(&self, colony: u32) -> (i32, i32) {
        if colony == 0 {
            self.red_nest()
        } else {
            self.blue_nest()
        }
    }
    /// `0 <= x < w` and `0 <= y < h`.
    pub fn inside(&self, x: i32, y: i32) -> bool {
        (0..self.arena_w_mm).contains(&x) && (0..self.arena_h_mm).contains(&y)
    }
}

/// The run parameters recorded in the manifest (ants-design §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    pub ants: u32,
    pub seed: u64,
    pub tick_hz: u32,
    pub checkpoint_every: u32,
    pub arena_w_mm: u32,
    pub arena_h_mm: u32,
    pub spawn_health: u32,
    pub rules: RuleSet,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            ants: 200_000,
            seed: 1,
            tick_hz: 20,
            checkpoint_every: 20,
            arena_w_mm: 1_600_000,
            arena_h_mm: 900_000,
            spawn_health: 100,
            rules: RuleSet::Basic,
        }
    }
}

impl Params {
    /// `round_up(ants + 1, 1024)`.
    pub fn slot_count(&self) -> u64 {
        slot_count_for(self.ants)
    }
    /// The run constants.
    pub fn consts(&self) -> RunConsts {
        RunConsts { arena_w_mm: self.arena_w_mm as i32, arena_h_mm: self.arena_h_mm as i32, spawn_health: self.spawn_health as i32 }
    }
    /// `10^9 / tick_hz`: the virtual nanoseconds per tick.
    pub fn tick_ns(&self) -> u64 {
        1_000_000_000 / u64::from(self.tick_hz)
    }
    /// The manifest line of `key`, rendered in the manifest's format.
    pub fn manifest_value(&self, key: &str) -> String {
        match key {
            "ants" => self.ants.to_string(),
            "seed" => self.seed.to_string(),
            "slot_count" => self.slot_count().to_string(),
            "tick_hz" => self.tick_hz.to_string(),
            "checkpoint_every" => self.checkpoint_every.to_string(),
            "arena" => format!("{}x{}", self.arena_w_mm, self.arena_h_mm),
            "spawn_health" => self.spawn_health.to_string(),
            "rules" => self.rules.name().to_string(),
            _ => unreachable!("manifest key {key}"),
        }
    }
    /// The manifest keys, in file order.
    pub const KEYS: [&'static str; 8] = ["ants", "seed", "slot_count", "tick_hz", "checkpoint_every", "arena", "spawn_health", "rules"];

    /// The manifest text: one `key=value` line per key, in order.
    pub fn manifest_text(&self) -> String {
        Params::KEYS.iter().map(|k| format!("{k}={}\n", self.manifest_value(k))).collect()
    }

    /// Parses a manifest written by `manifest_text`; `Err` names the problem.
    pub fn parse_manifest(text: &str) -> Result<Params, String> {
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
        let (w, h) = parse_arena(vals[5]).ok_or_else(|| format!("manifest arena={} is not WxH", vals[5]))?;
        let p = Params {
            ants: num(0)? as u32,
            seed: num(1)?,
            tick_hz: num(3)? as u32,
            checkpoint_every: num(4)? as u32,
            arena_w_mm: w,
            arena_h_mm: h,
            spawn_health: num(6)? as u32,
            rules: RuleSet::parse(vals[7]).ok_or_else(|| format!("manifest rules={} is neither basic nor berserker", vals[7]))?,
        };
        if p.manifest_text() != text {
            return Err("manifest is not in canonical form".to_string());
        }
        Ok(p)
    }
}

/// Parses `WxH` (decimal millimetres).
pub fn parse_arena(s: &str) -> Option<(u32, u32)> {
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}
