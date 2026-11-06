//! The property suite runner (sim-design §3.1, §9): every case runs, failed cases are shrunk and
//! reported with their reproduction line, and with `NC_SIM_RESULTS=1` the summary line is
//! appended to `RESULTS.md`.
use crate::case::{case_strategy, Case, CaseResult};
use crate::seeds::{case_runner, case_seeds, SimEnv};
use crate::world::Counters;
use proptest::strategy::{Strategy, ValueTree};
use std::time::{Duration, Instant};

/// Shrink steps per failed case (each step runs the case once).
pub const SHRINK_STEPS: usize = 64;

/// A failed case as reported.
#[derive(Clone, Debug)]
pub struct Failure {
    /// The case index.
    pub index: u64,
    /// The case seed.
    pub seed: u64,
    /// The shrunk case.
    pub case: Case,
    /// The shrunk case's violations.
    pub failures: Vec<String>,
}

/// The outcome of a suite.
#[derive(Clone, Debug)]
pub struct Report {
    /// The suite's seed and case count.
    pub env: SimEnv,
    /// Cases run (every case runs).
    pub ran: u64,
    /// Failed cases, shrunk.
    pub failed: Vec<Failure>,
    /// Faults and detections over every case.
    pub counters: Counters,
    /// Wall time of the suite.
    pub wall: Duration,
}

impl Report {
    /// The report lines of every failed case (sim-design §3.1): `nc-dst: case <i> failed: seed
    /// <seed> (<hex>)`, the shrunk case's summary and violations, and the reproduction line.
    // @spec NC-DST-SIM-RUN-006
    pub fn failure_lines(&self, test: &str) -> Vec<String> {
        let mut v = Vec::new();
        for f in &self.failed {
            v.push(format!("nc-dst: case {} failed: seed {} ({:#x})", f.index, f.seed, f.seed));
            v.push(format!("  shrunk case: {}", f.case.summary()));
            v.extend(f.failures.iter().take(8).map(|m| format!("  {m}")));
            v.push(format!("  reproduce: NC_SIM_SEED={} NC_SIM_CASES=1 cargo test -p nanocrick-dst --test sim {test}", f.seed));
        }
        v
    }

    /// The `RESULTS.md` line (sim-design §9).
    pub fn results_line(&self, platform: &str) -> String {
        let c = &self.counters;
        format!(
            "{} cases, seed {}, faults {} crash / {} torn / {} flip / {} stall, detected {}/{}, mismatches {}, {platform}, {:.1} s",
            self.ran,
            self.env.seed,
            c.crashes,
            c.torn,
            c.flips,
            c.stalls,
            c.detected,
            c.flips,
            self.failed.len(),
            self.wall.as_secs_f64()
        )
    }
}

/// `WSL2` when `/proc/version` names Microsoft, else `native Linux`.
pub fn platform() -> &'static str {
    match std::fs::read_to_string("/proc/version") {
        Ok(v) if v.to_lowercase().contains("microsoft") => "WSL2",
        _ => "native Linux",
    }
}

/// Runs `env.cases` cases through `run`: every case runs even after a failure; then each failed
/// case is shrunk (its value tree's `simplify` / `complicate`, at most [`SHRINK_STEPS`] runs).
// @spec NC-DST-SIM-RUN-004, NC-DST-SIM-RUN-005, NC-DST-SIM-RUN-012
pub fn run_suite(env: SimEnv, run: &dyn Fn(&Case) -> CaseResult) -> Report {
    let t0 = Instant::now();
    let strategy = case_strategy();
    let mut counters = Counters::default();
    let mut failed_trees = Vec::new();
    let mut ran = 0;
    for (i, seed) in case_seeds(env.seed, env.cases).into_iter().enumerate() {
        let mut runner = case_runner(seed);
        let tree = strategy.new_tree(&mut runner).expect("the case strategy generates a case");
        let r = run(&tree.current());
        ran += 1;
        counters += r.counters;
        if r.failed() {
            failed_trees.push((i as u64, seed, tree, r));
        }
    }
    let mut failed = Vec::new();
    for (index, seed, mut tree, r) in failed_trees {
        let (mut case, mut failures) = (tree.current(), r.failures);
        for _ in 0..SHRINK_STEPS {
            if !tree.simplify() {
                break;
            }
            let c = tree.current();
            let r = run(&c);
            if r.failed() {
                (case, failures) = (c, r.failures);
            } else if !tree.complicate() {
                break;
            }
        }
        failed.push(Failure { index, seed, case, failures });
    }
    Report { env, ran, failed, counters, wall: t0.elapsed() }
}

/// Appends `line` to `crates/nanocrick-dst/RESULTS.md`.
// @spec NC-DST-SIM-RUN-009
pub fn append_results(line: &str) -> std::io::Result<()> {
    use std::io::Write;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("RESULTS.md");
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path)?;
    writeln!(f, "{line}")
}
