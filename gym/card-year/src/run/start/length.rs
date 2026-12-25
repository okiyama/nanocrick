// lane: fix-files
//! The comparison of a sink's file with what the engine put there, before every push and at every sync (`engine-design.md` §5.5).

use super::super::begun::judge_length;
use nanocrick::{NcError, Sink, WireRecord};
use std::path::PathBuf;

/// A sink whose file must be as long as the records it was given. It stands outside the caller's wrapper, so the
/// wrapper sees no call more, and must have written the records when its `push` returns.
pub(super) struct Compared<K> {
    inner: K,
    path: PathBuf,
    /// Records the engine left at its restore and has pushed since.
    records: u64,
}

impl<K> Compared<K> {
    pub(super) fn new(inner: K, path: PathBuf) -> Compared<K> {
        Compared { inner, path, records: 0 }
    }
}

impl<K: Sink> Sink for Compared<K> {
    // Before the records are appended: a sink that was cut short is never filled up again.
    // @spec NC-GYM-CARD-ENGINE-RUN-176
    fn push(&mut self, recs: &[WireRecord]) -> Result<(), NcError> {
        if !crate::plant(12) { judge_length(&self.path, self.records)?; }
        self.inner.push(recs)?;
        self.records = self.records.wrapping_add(recs.len() as u64);
        Ok(())
    }
    // The engine syncs both sinks before the first byte of an image, and once more at the end of the stream.
    // @spec NC-GYM-CARD-ENGINE-RUN-175
    fn sync(&mut self) -> Result<u64, NcError> {
        let synced = self.inner.sync()?;
        if !(crate::plant(1) || crate::plant(2) && self.path.ends_with("dlq.bin")) { judge_length(&self.path, self.records)?; }
        Ok(synced)
    }
    fn truncate(&mut self, record_count: u64) -> Result<(), NcError> {
        self.inner.truncate(record_count)?;
        self.records = record_count;
        Ok(())
    }
    fn len_records(&self) -> Result<u64, NcError> {
        self.inner.len_records()
    }
}
