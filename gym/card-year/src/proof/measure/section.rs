// lane: proof-measure
//! The tables of the section *Measurements* and its text (`proof-design.md` §12.2, §12.3).

use super::bench::{Clocks, Timed};
use super::platform::Platform;
use super::gate::hundredths;
use super::samples::TICKS_PER_SECOND;
use super::stats::{thousandths, Spread, MIN_RUNS};
use std::collections::BTreeMap;
use std::fmt::Write;

/// The unit a number is kept in, and the one it is printed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Kept and printed as a number of things.
    Count,
    /// Kept and printed per second.
    PerSecond,
    /// Kept in nanoseconds, printed in microseconds with three places.
    Nanoseconds,
    /// Kept in picoseconds, printed in nanoseconds with three places.
    Picoseconds,
    /// Kept in microseconds, printed in milliseconds with three places.
    Microseconds,
}

impl Unit {
    /// Its name in a table, and the text of a value.
    fn print(self, value: u64) -> (&'static str, String) {
        match self {
            Unit::Count => ("count", value.to_string()),
            Unit::PerSecond => ("per second", value.to_string()),
            Unit::Nanoseconds => ("µs", thousandths(value)),
            Unit::Picoseconds => ("ns", thousandths(value)),
            Unit::Microseconds => ("ms", thousandths(value)),
        }
    }
}

/// One table.
#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// `P1` to `P5`.
    pub id: &'static str,
    /// Its heading, after the id.
    pub title: &'static str,
    /// The runs it is measured in.
    pub timed: Timed,
    /// Topology, and whether files are read and written.
    pub conditions: &'static str,
    /// What a reader has to know of the numbers, above them; empty for most tables.
    pub note: &'static str,
    /// Key, label and unit of each row.
    pub rows: &'static [(&'static str, &'static str, Unit)],
}

/// What the answer latency at the default batch is and is not (§12.3). The 4096 is the engine's default batch size,
/// which `samples::check_batches` holds the runs to.
// @spec NC-GYM-CARD-PROOF-675
const ANSWERS_IN_A_BATCH: &str = "The latency runs from the return of the pull that delivered the approved leg to the \
return of the push that wrote its answer. One pull brings up to 4096 records, and the engine pushes at each TICK and \
CHECKPOINT, so an answer waits for every settlement call and commit ahead of it in its pull. This is a property of the \
batch size in a replay, not what a cardholder would wait; the decision itself is the figure at batch 1.";

/// Every table, in the order of the section.
pub const TABLES: &[Table] = &[
    Table {
        id: "P1",
        title: "throughput",
        timed: Timed::Whole,
        conditions: "whole processes of `card-year run`, files read and written, default topology",
        note: "",
        rows: &[
            ("authorizations", "authorizations per second", Unit::PerSecond),
            ("records", "records per second", Unit::PerSecond),
            ("wall", "wall time of the process", Unit::Nanoseconds),
        ],
    },
    Table {
        id: "P2",
        title: "decision latency without files",
        timed: Timed::WithoutFiles,
        conditions: "in memory, partition 3, batch 1",
        note: "",
        rows: &[
            ("decision_p50", "decision p50", Unit::Nanoseconds),
            ("decision_p99", "decision p99", Unit::Nanoseconds),
            ("decision_p999", "decision p99.9", Unit::Nanoseconds),
            ("decision_max", "decision maximum", Unit::Nanoseconds),
            ("decision_n", "decisions measured", Unit::Count),
            ("clock", "one reading of the clock", Unit::Picoseconds),
        ],
    },
    Table {
        id: "P2",
        title: "answer latency with files, batch 1",
        timed: Timed::BatchOfOne,
        conditions: "files read and written, partition 3, batch 1",
        note: "",
        rows: &[
            ("answer_one_p50", "answer p50, batch 1", Unit::Nanoseconds),
            ("answer_one_p99", "answer p99, batch 1", Unit::Nanoseconds),
            ("answer_one_p999", "answer p99.9, batch 1", Unit::Nanoseconds),
            ("answer_one_max", "answer maximum, batch 1", Unit::Nanoseconds),
            ("answer_one_n", "answers measured, batch 1", Unit::Count),
        ],
    },
    Table {
        id: "P2",
        title: "answer latency with files, default batch",
        timed: Timed::DefaultBatch,
        conditions: "files read and written, partition 3, default batch",
        note: ANSWERS_IN_A_BATCH,
        rows: &[
            ("answer_default_p50", "answer p50, default batch", Unit::Nanoseconds),
            ("answer_default_p99", "answer p99, default batch", Unit::Nanoseconds),
            ("answer_default_p999", "answer p99.9, default batch", Unit::Nanoseconds),
            ("answer_default_max", "answer maximum, default batch", Unit::Nanoseconds),
            ("answer_default_n", "answers measured, default batch", Unit::Count),
        ],
    },
    Table {
        id: "P3",
        title: "commit pause and settlement pause",
        timed: Timed::DefaultBatch,
        conditions: "files read and written, partition 3, default batch",
        note: "",
        rows: &[
            ("commit_p50", "commit p50", Unit::Nanoseconds),
            ("commit_max", "commit maximum", Unit::Nanoseconds),
            ("commit_n", "commits measured", Unit::Count),
            ("settle_other_p50", "settlement call p50, no statement cut", Unit::Nanoseconds),
            ("settle_other_max", "settlement call maximum, no statement cut", Unit::Nanoseconds),
            ("settle_other_n", "settlement calls measured, no statement cut", Unit::Count),
            ("settle_cutting_p50", "settlement call p50, statements cut", Unit::Nanoseconds),
            ("settle_cutting_max", "settlement call maximum, statements cut", Unit::Nanoseconds),
            ("settle_cutting_n", "settlement calls measured, statements cut", Unit::Count),
        ],
    },
    Table {
        id: "P4",
        title: "recovery time",
        timed: Timed::Recovery,
        conditions: "from starting the process, files read and written, default topology, killed at the last record of the middle epoch's interval",
        note: "",
        rows: &[
            ("recovery_first", "to the first pull after the restore", Unit::Nanoseconds),
            ("recovery_kill", "to the pull at the record of the kill", Unit::Nanoseconds),
        ],
    },
    Table {
        id: "P5",
        title: "compute per 1,000 authorizations",
        timed: Timed::Whole,
        conditions: "whole processes of `card-year run`, files read and written, default topology",
        note: "",
        rows: &[
            ("cpu_user", "user CPU time per 1,000 authorizations", Unit::Microseconds),
            ("cpu_system", "system CPU time per 1,000 authorizations", Unit::Microseconds),
        ],
    },
];

/// Everything the section says.
#[derive(Clone, Debug)]
pub struct Report {
    /// The machine and the build.
    pub platform: Platform,
    /// The step of the clock, as measured, in nanoseconds.
    pub clock_step_ns: u64,
    /// What passed on both clocks over the whole measurement.
    pub passed: Clocks,
    /// The command line that made it.
    pub command: String,
    /// The stream's name.
    pub stream: String,
    /// Authorizations in the stream, approved and declined.
    pub authorizations: u64,
    /// Records in the stream.
    pub records: u64,
    /// The rules version of the stream.
    pub rules_version: u32,
    /// The lock file.
    pub lock: String,
    /// The load bound, in hundredths.
    pub max_load: u32,
    /// The highest load read at the end of a timed run, in hundredths.
    pub highest_after_runs: u32,
    /// The highest load read before a timed run was let start, in hundredths.
    pub highest_waiting: u32,
    /// The digest every timed run reproduced.
    pub digest: [u8; 32],
    /// One spread per key of [`TABLES`].
    pub numbers: BTreeMap<&'static str, Spread>,
}

/// What passed on both clocks, and their ratio rounded to four places. It is a statement and no check (§12.3).
// @spec NC-GYM-CARD-PROOF-755
fn clocks_compared(passed: Clocks) -> String {
    let seconds = |ns: u64| thousandths(ns / 1_000_000);
    let (raw, adjusted) = (u128::from(passed.raw_ns).max(1), u128::from(passed.adjusted_ns));
    let ratio = (adjusted * 10_000 + raw / 2) / raw;
    format!(
        "{} s passed on `CLOCK_MONOTONIC_RAW` and {} s on `CLOCK_MONOTONIC`, whose rate the kernel adjusts and which sleeps and most programs follow, \
         from before the stream was made to after the last timed run; ratio {}.{:04}, the second to the first. The durations and rates of this \
         section are by the raw clock",
        seconds(passed.raw_ns),
        seconds(passed.adjusted_ns),
        ratio / 10_000,
        ratio % 10_000
    )
}

/// The line of the revision: that of the program measured, and that of the working tree when the two differ (§12.2).
// @spec NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-792
pub fn revision_line(p: &Platform) -> String {
    format!("`{}`", p.tree_revision)
}

/// The section below its heading, which `evidence::write_measurements` writes, to its last line feed (PROOF-385, PROOF-389 to PROOF-396).
// @spec NC-GYM-CARD-PROOF-385, NC-GYM-CARD-PROOF-389, NC-GYM-CARD-PROOF-390, NC-GYM-CARD-PROOF-391, NC-GYM-CARD-PROOF-392, NC-GYM-CARD-PROOF-393, NC-GYM-CARD-PROOF-394, NC-GYM-CARD-PROOF-395, NC-GYM-CARD-PROOF-396, NC-GYM-CARD-PROOF-398, NC-GYM-CARD-PROOF-399, NC-GYM-CARD-PROOF-642, NC-GYM-CARD-PROOF-670, NC-GYM-CARD-PROOF-672
pub fn render(report: &Report) -> String {
    let p = &report.platform;
    let platform = if p.wsl2 { "WSL2" } else { "native Linux" };
    let build = if p.debug { "debug" } else { "release" };
    let digest: String = report.digest.iter().map(|b| format!("{b:02x}")).collect();
    let mut text = String::new();
    let mut line = |label: &str, value: String| {
        let _ = writeln!(text, "- **{label}**: {value}");
    };
    line("Platform", format!("{platform}, kernel {}", p.kernel));
    line("CPU", p.cpu.clone());
    line("Memory", format!("{} kB", p.memory_kb));
    line("File system", format!("{} (run directories)", p.file_system));
    line("Revision", revision_line(p));
    line("Build", build.to_owned());
    line("Clock", format!("`CLOCK_MONOTONIC_RAW` for every duration; the smallest step seen between two readings in a row is {} ns", report.clock_step_ns));
    line("Clocks compared", clocks_compared(report.passed));
    line("CPU time", format!("from `/proc/self/stat`, in ticks of {} ms", 1_000 / TICKS_PER_SECOND));
    line("Lock", format!("`{}`, held exclusively over all timed runs", report.lock));
    line("Load bound", format!("one-minute load average at most {} at the start of a timed run", hundredths(report.max_load)));
    line("Highest load seen", format!("{}, waits and ends of runs included", hundredths(report.highest_waiting)));
    line("Stream", format!("`{}`: {} authorizations, approved and declined, in {} records", report.stream, report.authorizations, report.records));
    // Only then, so that the text over a version-1 stream says nothing of versions.
    if report.rules_version == 2 {
        line("Rules version", report.rules_version.to_string());
    }
    line("Digest", format!("`{digest}`, reproduced by every timed run"));
    text.push_str("\nEach number is taken from each run; the median, the minimum and the maximum are those over the runs.\n");
    let fewest = report.numbers.values().map(|spread| spread.runs).min().unwrap_or(0);
    if fewest < MIN_RUNS {
        text.push_str("With fewer than three runs these three show no variation between runs.\n");
    }
    text.push_str("P6, stand-in latency, is not measured: the rules define no stand-in.\n");
    for table in TABLES {
        let runs = report.numbers.get(table.rows[0].0).map_or(0, |spread| spread.runs);
        let _ = write!(
            text,
            "\n### {}: {}\n\n`{}`\n\nStream `{}`, {runs} {}, {build} build, {platform}; {}.\n\n",
            table.id, table.title, report.command, report.stream, if runs == 1 { "run" } else { "runs" }, table.conditions
        );
        if !table.note.is_empty() {
            let _ = write!(text, "{}\n\n", table.note);
        }
        text.push_str("| Number | Unit | Median | Minimum | Maximum | Runs |\n|---|---|---|---|---|---|\n");
        for (key, label, unit) in table.rows {
            // `bench::run` fills every key, or ends without a report.
            let Some(spread) = report.numbers.get(key) else { continue };
            let [(name, median), (_, min), (_, max)] = [spread.median, spread.min, spread.max].map(|v| unit.print(v));
            let _ = writeln!(text, "| {label} | {name} | {median} | {min} | {max} | {} |", spread.runs);
        }
    }
    text
}
