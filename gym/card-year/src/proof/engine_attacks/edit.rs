// lane: proof-attacks
//! The altered streams of the engine attacks (`proof-design.md` §10), and the forged image of N13. Every function
//! that alters a stream takes the bytes of an ingress and changes nothing but what its line of the table names.
//!
//! They are made for the well-formed fixture `short`. A stream without the records an edit is about is a defect
//! of the caller, and the functions panic.

use super::super::image::{export_bytes, Image};
use crate::wire::record::{end_of_stream, from_bytes, is_sealed, reseal, to_bytes, Leg};
use crate::wire::RecordKind;
use nanocrick::abi::{status, NC_RECFLAG_CRC_PRESENT};
use nanocrick::WireRecord;

/// The epoch id a forged CHECKPOINT carries (N3).
pub const FORGED_EPOCH: u64 = 1 << 63;

/// What happens to the CRC of an altered record (N3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crc {
    /// Left as it was: it no longer matches.
    Stale,
    /// Made to match.
    Resealed,
    /// `CRC_PRESENT` and the CRC cleared.
    Cleared,
}

impl Crc {
    const fn name(self) -> &'static str {
        match self {
            Crc::Stale => "stale",
            Crc::Resealed => "resealed",
            Crc::Cleared => "cleared",
        }
    }
}

/// Which CHECKPOINT is altered (N3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// One with CHECKPOINTs before and after it.
    Middle,
    /// The last one.
    Last,
}

/// An altered stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    /// The label of its manifest.
    pub label: String,
    /// The bytes of `ingress.bin`.
    pub bytes: Vec<u8>,
    /// Position of the altered or inserted record, or of the first one that was taken away.
    pub at: u64,
}

/// The complete records of an ingress.
pub(super) fn records(ingress: &[u8]) -> Vec<WireRecord> {
    ingress.as_chunks::<128>().0.iter().map(from_bytes).collect()
}

fn edited(label: impl Into<String>, records: &[WireRecord], at: usize) -> Edited {
    Edited { label: label.into(), bytes: records.iter().flat_map(|r| *to_bytes(r)).collect(), at: at as u64 }
}

/// Positions of the records with a status.
fn positions(records: &[WireRecord], status_flag: u8) -> Vec<usize> {
    (0..).zip(records).filter(|(_, r)| r.status_flag == status_flag).map(|(at, _)| at).collect()
}

/// Another amount, still above 0. A smaller one keeps an approval within its limit.
fn other_amount(record: &mut WireRecord) {
    record.primary_value = if record.primary_value > 1 { record.primary_value.wrapping_sub(1) } else { 2 };
}

fn clear_crc(record: &mut WireRecord) {
    record.record_flags &= !NC_RECFLAG_CRC_PRESENT;
    record.record_crc32 = 0;
}

// The codes of the two authorization legs name the same kinds at every rules version.
fn is_authorization(record: &WireRecord) -> bool {
    record.status_flag == status::NORMAL
        && matches!(RecordKind::from_code(record.category_code, 1), Some(RecordKind::AuthDecide | RecordKind::AuthRecord))
}

/// N1: other amounts in one approved request before `cursor` and in one from there on, CRCs resealed.
/// `egress` holds the ingress positions of the records the base writes to egress.
pub fn amounts(base: &[u8], cursor: u64, egress: &[u64]) -> Edited {
    let mut records = records(base);
    let before = egress.iter().copied().rfind(|p| *p < cursor).expect("an approval before the cursor");
    let after = egress.iter().copied().find(|p| *p >= cursor).expect("an approval after the cursor");
    for approved in [before, after] {
        let approval = Leg::read(&records[approved as usize]).approval_slot;
        // Both authorization legs of the request, on its own side of the cursor.
        for (at, r) in (0..).zip(&mut records) {
            if (at < cursor) == (approved < cursor) && is_authorization(r) && Leg::read(r).approval_slot == approval {
                assert!(is_sealed(r), "record {at} of the base carries no valid CRC");
                other_amount(r);
                reseal(r);
            }
        }
    }
    edited("n1-amounts", &records, before as usize)
}

/// N3: `sequence_id` of a CHECKPOINT raised to [`FORGED_EPOCH`].
pub fn forged_epoch(base: &[u8], place: Place, crc: Crc) -> Edited {
    let mut records = records(base);
    let checkpoints = positions(&records, status::CHECKPOINT);
    let (name, at) = match place {
        Place::Middle => ("middle", checkpoints[checkpoints.len() / 2]),
        Place::Last => ("last", *checkpoints.last().expect("a CHECKPOINT")),
    };
    let r = &mut records[at];
    r.sequence_id = FORGED_EPOCH;
    match crc {
        Crc::Stale => {}
        Crc::Resealed => reseal(r),
        Crc::Cleared => clear_crc(r),
    }
    edited(format!("n3-{name}-{}", crc.name()), &records, at)
}

/// N4 (b): the records from `cursor` on.
pub fn from_cursor(base: &[u8], cursor: u64) -> Edited {
    edited("n4-from-cursor", &records(base)[cursor as usize..], 0)
}

/// N8 (a): the final CHECKPOINT removed.
pub fn without_final_checkpoint(base: &[u8]) -> Edited {
    let mut records = records(base);
    let at = *positions(&records, status::CHECKPOINT).last().expect("a CHECKPOINT");
    records.remove(at);
    edited("n8-no-final-checkpoint", &records, at)
}

/// N8 (b): cut inside the last record.
pub fn cut_inside_last_record(base: &[u8]) -> Edited {
    let records = records(base);
    let mut cut = edited("n8-cut", &records, records.len().wrapping_sub(1));
    cut.bytes.truncate(cut.bytes.len().wrapping_sub(64));
    cut
}

/// N9 (a): another amount in an authorization leg, `CRC_PRESENT` and the CRC cleared.
pub fn amount_without_crc(base: &[u8]) -> Edited {
    let mut records = records(base);
    let legs: Vec<usize> = (0..).zip(&records).filter(|(_, r)| is_authorization(r)).map(|(at, _)| at).collect();
    let at = legs[legs.len() / 2];
    other_amount(&mut records[at]);
    clear_crc(&mut records[at]);
    edited("n9-amount", &records, at)
}

/// N9 (b): the timestamp of a TICK moved before the previous TICK's, `CRC_PRESENT` and the CRC cleared.
pub fn tick_back_without_crc(base: &[u8]) -> Edited {
    let mut records = records(base);
    let ticks = positions(&records, status::TICK);
    let nth = ticks.len() / 2;
    let previous = records[ticks[nth.wrapping_sub(1)]].timestamp_ns;
    let r = &mut records[ticks[nth]];
    r.timestamp_ns = previous.wrapping_sub(1);
    clear_crc(r);
    edited("n9-tick", &records, ticks[nth])
}

/// N10: an END_OF_STREAM inserted directly after a CHECKPOINT in the middle.
pub fn end_in_the_middle(base: &[u8]) -> Edited {
    let mut records = records(base);
    let checkpoints = positions(&records, status::CHECKPOINT);
    let checkpoint = checkpoints[checkpoints.len() / 2];
    let at = checkpoint.wrapping_add(1);
    records.insert(at, end_of_stream(records[checkpoint].timestamp_ns));
    edited("n10-end-in-the-middle", &records, at)
}

/// N12: the first CHECKPOINT moved to directly before the first TICK.
pub fn checkpoint_before_first_tick(base: &[u8]) -> Edited {
    let mut records = records(base);
    let tick = positions(&records, status::TICK)[0];
    let checkpoint = positions(&records, status::CHECKPOINT)[0];
    let moved = records.remove(checkpoint);
    records.insert(tick, moved);
    edited("n12-first-checkpoint", &records, tick)
}

/// N13 (b): directly after the first approval at or after `cursor`. `egress` holds the ingress positions of the
/// records the base writes to egress, in ascending order.
pub fn after_next_approval(egress: &[u64], cursor: u64) -> Option<u64> {
    egress.iter().find(|p| **p >= cursor).map(|p| p.wrapping_add(1))
}

/// N13: a valid savepoint image with epoch 0 and, when one is given, another ingress offset. The header CRC is made
/// to match, and no byte of the state changes.
pub fn epoch_0(image: &[u8], offset: Option<u64>) -> Vec<u8> {
    let mut image = Image::from_bytes(image).expect("a valid image");
    image.header.epoch_id = 0;
    image.header.ingress_record_offset = offset.unwrap_or(image.header.ingress_record_offset);
    export_bytes(&image)
}
