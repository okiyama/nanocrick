//! Conformance matrix (conformance-design §6.1, §6.3): G1–G3 × runtime × partition × batch × ring ×
//! `--verify-ownership` over the fraud chain, and A1 × the two nc-rust forms × the two-operator
//! partitions × batch × ring × `--verify-ownership` over the application chain, each cell's digests
//! compared with the committed golden digests.
use crate::cell::{one_line, resolve, time_limit, Chain, Digests, NotRun, RunDir, RunSpec, Runtime, Tally, FRAUD_CHAIN, TALLY_CHAIN};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const FIXTURES: [&str; 4] = ["g1", "g2", "g3", "a1"];
/// The partitions of the three-operator fraud chain (`G1`–`G3`).
pub const PARTITIONS: [&str; 3] = ["3", "2,1", "1,1,1"];
/// The partitions of the two-operator application chain (`A1`).
pub const APP_PARTITIONS: [&str; 2] = ["2", "1,1"];
/// The runtimes that run the application chain; `nc-go` and `nc-elixir` do not (`[D]`).
pub const APP_RUNTIMES: [Runtime; 2] = [Runtime::RustNative, Runtime::RustCffi];

/// The chain, slot count, partitions and runtimes of a fixture's cells.
fn fixture_cells(fixture: &str) -> (&'static Chain, u64, &'static [&'static str], &'static [Runtime]) {
    match fixture {
        "a1" => (&TALLY_CHAIN, nc_datagen::A1_SLOTS, &APP_PARTITIONS, &APP_RUNTIMES),
        _ => (&FRAUD_CHAIN, 3000, &PARTITIONS, &Runtime::ALL),
    }
}
pub const BATCHES: [usize; 3] = [1, 7, 4096];
pub const RINGS: [usize; 2] = [2, 1024];

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub fixture: &'static str,
    pub runtime: Runtime,
    pub partition: &'static str,
    pub batch: usize,
    pub ring: usize,
    pub verify_ownership: bool,
}

impl Cell {
    fn name(&self) -> String {
        format!(
            "{} {} p={} b={} r={} v={}",
            self.fixture,
            self.runtime.slug(),
            self.partition,
            self.batch,
            self.ring,
            if self.verify_ownership { "on" } else { "off" }
        )
    }
}

/// Every cell of the matrix, in a fixed order: the `G1`–`G3` cells, then the `A1` cells.
// @spec NC-LIB-CONF-021, NC-LIB-CONF-034
pub fn cells() -> Vec<Cell> {
    let mut v = Vec::new();
    for fixture in FIXTURES {
        let (_, _, partitions, runtimes) = fixture_cells(fixture);
        for &runtime in runtimes {
            for &partition in partitions {
                for batch in BATCHES {
                    for ring in RINGS {
                        for verify_ownership in [false, true] {
                            v.push(Cell { fixture, runtime, partition, batch, ring, verify_ownership });
                        }
                    }
                }
            }
        }
    }
    v
}

/// Restricts the matrix to the listed values of each axis (empty = all).
#[derive(Default)]
pub struct Filter {
    pub fixtures: Vec<String>,
    pub runtimes: Vec<String>,
    pub partitions: Vec<String>,
    pub batches: Vec<usize>,
    pub rings: Vec<usize>,
    pub verify: Vec<bool>,
}

impl Filter {
    /// Every listed value must lie on its axis, and the values together must select at least one
    /// cell, so the filter never selects an empty matrix; the error names the first value that is
    /// off its axis and that axis's accepted values, or says the combination selects no cell.
    // @spec NC-LIB-CONF-036, NC-LIB-CONF-037
    pub fn validate(&self) -> Result<(), String> {
        fn check<T: PartialEq + std::fmt::Display>(flag: &str, given: &[T], axis: &[T]) -> Result<(), String> {
            match given.iter().find(|v| !axis.contains(v)) {
                None => Ok(()),
                Some(v) => Err(format!("{flag} {v} selects no cell; accepted values: {}", axis.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "))),
            }
        }
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        check("--fixture", &self.fixtures, &s(&FIXTURES))?;
        check("--runtime", &self.runtimes, &s(&Runtime::ALL.map(Runtime::slug)))?;
        let partitions: Vec<String> = s(&PARTITIONS).into_iter().chain(s(&APP_PARTITIONS)).collect();
        check("--partition", &self.partitions, &partitions)?;
        check("--batch", &self.batches, &BATCHES)?;
        check("--ring", &self.rings, &RINGS)?;
        if !cells().iter().any(|c| self.keeps(c)) {
            return Err(format!(
                "this combination of filters selects no cell (A1 runs in {} with partitions {}; G1-G3 with partitions {})",
                APP_RUNTIMES.map(Runtime::slug).join(" and "),
                APP_PARTITIONS.join(" and "),
                PARTITIONS.join(", ")
            ));
        }
        Ok(())
    }

    fn keeps(&self, c: &Cell) -> bool {
        fn ok<T: PartialEq>(v: &[T], x: &T) -> bool {
            v.is_empty() || v.contains(x)
        }
        ok(&self.fixtures, &c.fixture.to_string())
            && ok(&self.runtimes, &c.runtime.slug().to_string())
            && ok(&self.partitions, &c.partition.to_string())
            && ok(&self.batches, &c.batch)
            && ok(&self.rings, &c.ring)
            && ok(&self.verify, &c.verify_ownership)
    }
}

pub struct Options {
    pub out: PathBuf,
    /// Directory holding `<g>/{egress,dlq,export}.sha256` (default: the committed fixtures).
    pub golden: PathBuf,
    pub nc_rust: Option<PathBuf>,
    pub filter: Filter,
}

pub fn committed_golden() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fixtures")
}

fn write_fixture(name: &str, path: &Path) -> std::io::Result<()> {
    let recs = match name {
        "g1" => nc_datagen::g1(),
        "g2" => nc_datagen::g2(),
        "g3" => nc_datagen::g3(),
        "a1" => nc_datagen::a1(),
        _ => unreachable!(),
    };
    nc_datagen::write_file(path, &recs)
}

/// Runs the matrix, printing one line per cell and a summary; returns the exit code.
// @spec NC-LIB-CONF-021
pub fn run(o: &Options, print: &mut dyn FnMut(&str)) -> i32 {
    let t0 = Instant::now();
    let limit = Some(time_limit().unwrap_or(std::time::Duration::from_secs(crate::cell::DEFAULT_TIME_LIMIT_S)));
    let mut tally = Tally::default();
    let fail = |print: &mut dyn FnMut(&str), m: String| {
        print(&format!("FAIL: {m}"));
        1
    };
    if let Err(e) = std::fs::create_dir_all(o.out.join("fixtures")) {
        return fail(print, format!("mkdir {}: {e}", o.out.display()));
    }
    let tsv_path = o.out.join("matrix.tsv");
    let mut tsv = match std::fs::File::create(&tsv_path) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => return fail(print, format!("{}: {e}", tsv_path.display())),
    };
    let _ = writeln!(tsv, "fixture\truntime\tpartition\tbatch\tring\tverify_ownership\tstatus\tdetail\tegress_sha256\tdlq_sha256\texport_sha256\twall_ms");
    let mut inputs: HashMap<&str, PathBuf> = HashMap::new();
    let mut golden: HashMap<&str, Digests> = HashMap::new();
    let mut exes = HashMap::new();
    let selected: Vec<Cell> = cells().into_iter().filter(|c| o.filter.keeps(c)).collect();
    print(&format!("matrix: {} of {} cells selected", selected.len(), cells().len()));
    for (i, c) in selected.iter().enumerate() {
        tally.total += 1;
        let exe = exes.entry(c.runtime).or_insert_with(|| resolve(c.runtime, o.nc_rust.as_deref())).clone();
        let row = |status: &str, detail: &str, d: Option<&Digests>, ms: u128| {
            let (e, q, x) = d.map_or(("", "", ""), |d| (d.egress.as_str(), d.dlq.as_str(), d.export.as_str()));
            format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{status}\t{detail}\t{e}\t{q}\t{x}\t{ms}",
                c.fixture,
                c.runtime.slug(),
                c.partition,
                c.batch,
                c.ring,
                if c.verify_ownership { "on" } else { "off" }
            )
        };
        let exe = match exe {
            Ok(e) => e,
            Err(why) => {
                tally.not_run(c.runtime.slug(), &why, 1);
                match &why {
                    NotRun::Unavailable(r) => {
                        print(&format!("{}: unavailable ({r})", c.name()));
                        let _ = writeln!(tsv, "{}", row("unavailable", r, None, 0));
                    }
                    NotRun::Failed(r) => {
                        print(&format!("FAILED {}: {r}", c.name()));
                        let _ = writeln!(tsv, "{}", row("failed", r, None, 0));
                    }
                }
                continue;
            }
        };
        let want = match golden.get(c.fixture) {
            Some(g) => g.clone(),
            None => match Digests::read_golden(&o.golden.join(c.fixture)) {
                Ok(g) => golden.entry(c.fixture).or_insert(g).clone(),
                Err(e) => return fail(print, e),
            },
        };
        let input = match inputs.get(c.fixture) {
            Some(p) => p.clone(),
            None => {
                let p = o.out.join("fixtures").join(format!("{}.bin", c.fixture));
                if let Err(e) = write_fixture(c.fixture, &p) {
                    return fail(print, format!("{}: {e}", p.display()));
                }
                inputs.insert(c.fixture, p.clone());
                p
            }
        };
        let (chain, slots, _, _) = fixture_cells(c.fixture);
        let spec = RunSpec {
            chain,
            slots,
            partition: c.partition.to_string(),
            batch: Some(c.batch),
            ring: Some(c.ring),
            verify_ownership: c.verify_ownership,
        };
        let result = (|| -> Result<(Digests, u128), (String, u128)> {
            let dir = RunDir::fresh(o.out.join("cells").join(format!("{i:03}"))).map_err(|e| (e.to_string(), 0))?;
            let r = dir.run(&exe, &input, &spec, limit).map_err(|e| (e, 0))?;
            let ms = r.wall.as_millis();
            if !r.status.success() {
                return Err((format!("run failed ({}): {}", r.status, r.stop_line()), ms));
            }
            let d = dir.digests(&exe, limit).map_err(|e| (e, ms))?;
            let _ = std::fs::remove_dir_all(&dir.0);
            Ok((d, ms))
        })();
        match result {
            Ok((d, ms)) => {
                let bad = d.differing(&want);
                if bad.is_empty() {
                    tally.passed += 1;
                    print(&format!("{}: match", c.name()));
                    let _ = writeln!(tsv, "{}", row("match", "", Some(&d), ms));
                } else {
                    tally.failed += 1;
                    let m = format!("MISMATCH {}: {} differ from the golden digest", c.name(), bad.join(","));
                    print(&m);
                    let _ = writeln!(tsv, "{}", row("mismatch", &bad.join(","), Some(&d), ms));
                }
            }
            Err((m, ms)) => {
                let m = one_line(&m);
                tally.failed += 1;
                print(&format!("FAILED {}: {m}", c.name()));
                let _ = writeln!(tsv, "{}", row("failed", &m, None, ms));
            }
        }
    }
    let _ = tsv.flush();
    for ((rt, why), n) in &tally.unavailable {
        print(&format!("{rt}: {n} cells unavailable ({why})"));
    }
    print(&format!("cells written to {}", tsv_path.display()));
    print(&tally.summary("cells", t0.elapsed()));
    tally.exit()
}
