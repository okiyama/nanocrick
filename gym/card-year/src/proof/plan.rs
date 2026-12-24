// lane: proof-schedule
//! The plan of one life: its type and its text form (`proof-design.md` §5.4).

use super::ProofError;
use std::fmt;

/// `class`: the kind of instant a kill aims at (§5.3, §5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillClass {
    /// A call of a commit.
    Commit,
    /// A call of a restore.
    Restore,
    /// A pull.
    Source,
    /// An egress record.
    Egress,
    /// A dead letter.
    Dlq,
    /// The return of the settlement handler.
    Tick,
}

/// `index` (§5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KillIndex {
    /// A call number, an ingress position or a record index, by class.
    At(u64),
    /// Past the last call; `commit` and `restore` only.
    After,
}

/// `cut` (§5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// `-`: the call is whole.
    Whole,
    /// Bytes written of a torn write or record.
    Bytes(u64),
    /// `~<d3>`, which the life resolves; `commit` only.
    Drawn(u64),
}

/// `KILL` (§5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kill {
    /// The class.
    pub class: KillClass,
    /// The epoch id, as the second table of §5.4 says.
    pub epoch_id: u64,
    /// The index.
    pub index: KillIndex,
    /// The cut.
    pub cut: Cut,
}

/// `TOPOLOGY` of a plan: every value given (§5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanTopology {
    /// Stage sizes.
    pub partition: Vec<u64>,
    /// Batch size.
    pub batch: u64,
    /// Ring capacity.
    pub ring: u64,
    /// Ownership verification.
    pub verify: bool,
}

impl PlanTopology {
    /// The same as `start` takes it.
    pub fn to_topology(&self) -> crate::run::Topology {
        todo!()
    }
}

/// `TAIL`: the garbage appended before the life starts (§5.3, §5.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tail {
    /// Bytes appended to egress.
    pub egress: u64,
    /// Bytes appended to the DLQ.
    pub dlq: u64,
    /// Seed of the bytes.
    pub fill_seed: u64,
}

/// `PLAN` (§5.4; PROOF-118 to PROOF-126, PROOF-453 to PROOF-455). `Display` writes the text form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// `None` is `finish`.
    pub kill: Option<Kill>,
    /// The life's topology.
    pub topology: PlanTopology,
    /// The life's tails.
    pub tail: Tail,
}

impl Plan {
    /// Reads the text form. A text outside the grammar is a usage error.
    pub fn parse(text: &str) -> Result<Plan, ProofError> {
        let _ = text;
        todo!()
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!()
    }
}
