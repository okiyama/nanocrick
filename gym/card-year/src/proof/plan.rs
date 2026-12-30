// lane: proof-schedule
//! The plan of one life: its type and its text form (`proof-design.md` §5.4).

use super::ProofError;
use crate::ops::chain::chain_len;
use crate::run::Options;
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

impl KillClass {
    /// Every class with its name in a plan.
    const NAMES: [(KillClass, &'static str); 6] = [
        (KillClass::Commit, "commit"),
        (KillClass::Restore, "restore"),
        (KillClass::Source, "source"),
        (KillClass::Egress, "egress"),
        (KillClass::Dlq, "dlq"),
        (KillClass::Tick, "tick"),
    ];

    /// The name in a plan and in the kill list.
    pub fn name(self) -> &'static str {
        KillClass::NAMES[self as usize].1
    }
}

/// `index` (§5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KillIndex {
    /// A call number, an ingress position or a record index, by class.
    At(u64),
    /// Past the last call; `commit` and `restore` only.
    After,
}

/// `cut` (§5.4). A sink cut is below 128, the length of a record.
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

/// The engine's defaults, spelled out, for the three operators below rules version 5.
impl Default for PlanTopology {
    fn default() -> PlanTopology {
        PlanTopology { partition: vec![3], batch: 4096, ring: 1024, verify: false }
    }
}

impl PlanTopology {
    /// The engine's defaults for a stream of this rules version: all its operators in one stage.
    pub fn of(rules_version: u32) -> PlanTopology {
        PlanTopology { partition: vec![chain_len(rules_version) as u64], ..PlanTopology::default() }
    }
    /// The same as `start` takes it.
    pub fn to_topology(&self) -> crate::run::Topology {
        crate::run::Topology {
            partition: Some(self.partition.iter().map(|&n| n as usize).collect()),
            batch_size: Some(self.batch as usize),
            ring_capacity: Some(self.ring as usize),
            verify_ownership: self.verify,
        }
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

/// The most bytes of one tail (§5.4, *Limits*).
pub const MAX_TAIL: u64 = 1 << 20;

impl Plan {
    /// Reads the text form. A text outside the grammar, a field that does not fit its class, a tail above
    /// [`MAX_TAIL`] and a topology the engine leaf refuses are usage errors.
    // @spec NC-GYM-CARD-PROOF-119, NC-GYM-CARD-PROOF-710, NC-GYM-CARD-PROOF-711
    pub fn parse(text: &str) -> Result<Plan, ProofError> {
        let plan = plan(text)
            .ok_or_else(|| ProofError::usage(format!("{text:?} is not a plan: KILL|finish @ TOPOLOGY + TAIL, as a kill list prints it")))?;
        if plan.tail.egress.max(plan.tail.dlq) > MAX_TAIL {
            return Err(ProofError::usage(format!("{text:?}: a tail has at most {MAX_TAIL} bytes")));
        }
        let options = Options { topology: plan.topology.to_topology(), ..Options::default() };
        options.validate().map_err(|e| ProofError::usage(format!("{text:?}: {}", e.detail)))?;
        Ok(plan)
    }
}

fn plan(text: &str) -> Option<Plan> {
    let (what, rest) = text.split_once('@')?;
    let (shape, garbage) = rest.split_once('+')?;
    let kill = if what == "finish" { None } else { Some(kill(what)?) };
    Some(Plan { kill, topology: topology(shape)?, tail: tail(garbage)? })
}

/// `KILL`, each field as the row of its class allows (§5.4, second table).
// @spec NC-GYM-CARD-PROOF-547
fn kill(text: &str) -> Option<Kill> {
    let [class, epoch, index, cut] = fields(text, ':')?;
    let class = KillClass::NAMES.iter().find(|(_, name)| *name == class)?.0;
    let index = if index == "after" { KillIndex::After } else { KillIndex::At(number(index)?) };
    let cut = match cut.strip_prefix('~') {
        Some(drawn) => Cut::Drawn(number(drawn)?),
        None if cut == "-" => Cut::Whole,
        None => Cut::Bytes(number(cut)?),
    };
    let fits = match (class, index) {
        (KillClass::Commit, KillIndex::At(_)) => true,
        (KillClass::Commit | KillClass::Restore, _) | (KillClass::Source | KillClass::Tick, KillIndex::At(_)) => cut == Cut::Whole,
        (KillClass::Egress | KillClass::Dlq, KillIndex::At(_)) => matches!(cut, Cut::Bytes(n) if n < 128),
        (_, KillIndex::After) => false,
    };
    fits.then_some(Kill { class, epoch_id: number(epoch)?, index, cut })
}

fn topology(text: &str) -> Option<PlanTopology> {
    let [partition, batch, ring, verify] = fields(text, '/')?;
    Some(PlanTopology {
        partition: partition.split(',').map(number).collect::<Option<_>>()?,
        batch: number(batch.strip_prefix('b')?)?,
        ring: number(ring.strip_prefix('r')?)?,
        verify: match verify {
            "v0" => false,
            "v1" => true,
            _ => return None,
        },
    })
}

fn tail(text: &str) -> Option<Tail> {
    let [egress, dlq, seed] = fields(text, ',')?;
    let digits = seed.strip_prefix("0x")?;
    let hex = digits.len() == 16 && digits.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let fill_seed = if hex { u64::from_str_radix(digits, 16).ok()? } else { return None };
    Some(Tail { egress: number(egress)?, dlq: number(dlq)?, fill_seed })
}

/// Exactly `N` fields.
fn fields<const N: usize>(text: &str, separator: char) -> Option<[&str; N]> {
    text.split(separator).collect::<Vec<_>>().try_into().ok()
}

/// `N`: decimal digits without a leading zero, at most `2^64 - 1`.
fn number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits || (text.len() > 1 && text.starts_with('0')) {
        return None;
    }
    text.parse().ok()
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kill {
            None => f.write_str("finish")?,
            Some(k) => {
                write!(f, "{}:{}:", k.class.name(), k.epoch_id)?;
                match k.index {
                    KillIndex::At(n) => write!(f, "{n}:")?,
                    KillIndex::After => f.write_str("after:")?,
                }
                match k.cut {
                    Cut::Whole => f.write_str("-")?,
                    Cut::Bytes(n) => write!(f, "{n}")?,
                    Cut::Drawn(d3) => write!(f, "~{d3}")?,
                }
            }
        }
        let PlanTopology { partition, batch, ring, verify } = &self.topology;
        let sizes: Vec<String> = partition.iter().map(u64::to_string).collect();
        write!(f, "@{}/b{batch}/r{ring}/v{}", sizes.join(","), u8::from(*verify))?;
        write!(f, "+{},{},0x{:016x}", self.tail.egress, self.tail.dlq, self.tail.fill_seed)
    }
}
