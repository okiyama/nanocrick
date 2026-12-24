// lane: proof-attacks
//! The altered streams of the engine attacks (`proof-design.md` §10). Every function takes the bytes of an
//! ingress and changes nothing but what its line of the table names.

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

/// N1: other amounts in one approved request before `cursor` and in one from there on, CRCs resealed.
/// `egress` holds the ingress positions of the records the base writes to egress.
pub fn amounts(base: &[u8], cursor: u64, egress: &[u64]) -> Edited {
    let _ = (base, cursor, egress);
    todo!()
}

/// N3: `sequence_id` of a CHECKPOINT raised to [`FORGED_EPOCH`].
pub fn forged_epoch(base: &[u8], place: Place, crc: Crc) -> Edited {
    let _ = (base, place, crc);
    todo!()
}

/// N4 (b): the records from `cursor` on.
pub fn from_cursor(base: &[u8], cursor: u64) -> Edited {
    let _ = (base, cursor);
    todo!()
}

/// N8 (a): the final CHECKPOINT removed.
pub fn without_final_checkpoint(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}

/// N8 (b): cut inside the last record.
pub fn cut_inside_last_record(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}

/// N9 (a): another amount in an authorization leg, `CRC_PRESENT` and the CRC cleared.
pub fn amount_without_crc(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}

/// N9 (b): the timestamp of a TICK moved before the previous TICK's, `CRC_PRESENT` and the CRC cleared.
pub fn tick_back_without_crc(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}

/// N10: an END_OF_STREAM inserted directly after a CHECKPOINT in the middle.
pub fn end_in_the_middle(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}

/// N12: the first CHECKPOINT moved to directly before the first TICK.
pub fn checkpoint_before_first_tick(base: &[u8]) -> Edited {
    let _ = base;
    todo!()
}
