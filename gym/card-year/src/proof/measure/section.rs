// lane: proof-measure
//! The tables of the section *Measurements* and its text (`proof-design.md` §12.2, §12.3).

use super::bench::Timed;
use super::platform::Platform;
use super::stats::Spread;
use std::collections::BTreeMap;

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
    /// Key, label and unit of each row.
    pub rows: &'static [(&'static str, &'static str, Unit)],
}

/// Every table, in the order of the section.
pub const TABLES: &[Table] = &[
    Table {
        id: "P1",
        title: "throughput",
        timed: Timed::Whole,
        conditions: "whole processes of `card-year run`, files read and written, default topology",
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
    /// The command line that made it.
    pub command: String,
    /// The stream's name.
    pub stream: String,
    /// Authorizations in the stream, approved and declined.
    pub authorizations: u64,
    /// Records in the stream.
    pub records: u64,
    /// The lock file.
    pub lock: String,
    /// The load bound, in hundredths.
    pub max_load: u32,
    /// The highest load seen, in hundredths.
    pub highest_load: u32,
    /// The digest every timed run reproduced.
    pub digest: [u8; 32],
    /// One spread per key of [`TABLES`].
    pub numbers: BTreeMap<&'static str, Spread>,
}

/// The section, from its heading `## Measurements` to its last line feed (PROOF-385, PROOF-389 to PROOF-396).
pub fn render(report: &Report) -> String {
    let _ = report;
    todo!()
}
