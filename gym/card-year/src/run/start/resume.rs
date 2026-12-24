// lane: run-start
//! The observer between the engine and the caller's wrapped source (`engine-design.md` §5.4, *The resume
//! point*). It sees what the engine asks, whatever the wrapper does with it, and forwards every call.

use crate::run::ResumePoint;
use nanocrick::{NcError, Source, WireRecord};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(test)]
mod tests;

/// What the engine asked of the source so far, as far as the resume point needs it.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// `sequence_id` of the last record pulled.
    pulled: Option<u64>,
    /// The target of the last `seek` and `pulled` as it stood then.
    sought: Option<(u64, Option<u64>)>,
}

/// The source the engine gets: `inner` behind the observer (RUN-129).
pub(super) struct Observed<S> {
    inner: S,
    seen: Arc<Mutex<Seen>>,
}

/// The caller's end of an [`Observed`] source, which the pipeline has taken by value.
pub(super) struct Observation {
    seen: Arc<Mutex<Seen>>,
}

/// Puts the observer in front of `inner`.
pub(super) fn observe<S: Source>(inner: S) -> (Observed<S>, Observation) {
    let seen = Arc::new(Mutex::new(Seen::default()));
    (Observed { inner, seen: seen.clone() }, Observation { seen })
}

/// The two sides never hold the lock across a call that can panic, so a poisoned one is as good as new.
fn seen(shared: &Mutex<Seen>) -> MutexGuard<'_, Seen> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Observation {
    /// Where the run began, once the engine has restored (RUN-075 to RUN-078, RUN-128).
    // @spec NC-GYM-CARD-ENGINE-RUN-075, NC-GYM-CARD-ENGINE-RUN-076, NC-GYM-CARD-ENGINE-RUN-077, NC-GYM-CARD-ENGINE-RUN-078, NC-GYM-CARD-ENGINE-RUN-128
    pub(super) fn resume_point(&self) -> ResumePoint {
        let (first_record, epoch) = seen(&self.seen).sought.unwrap_or_default();
        ResumePoint { resumed: epoch.is_some(), epoch: epoch.unwrap_or(0), first_record }
    }
}

// @spec NC-GYM-CARD-ENGINE-RUN-129
impl<S: Source> Source for Observed<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let pulled = self.inner.pull(buf)?;
        // A wrapper may claim more records than the buffer holds; that is for the engine to refuse.
        if let Some(last) = buf.iter().take(pulled).next_back() {
            seen(&self.seen).pulled = Some(last.sequence_id);
        }
        Ok(pulled)
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        {
            let mut seen = seen(&self.seen);
            seen.sought = Some((record_index, seen.pulled));
        }
        self.inner.seek(record_index)
    }
    fn len_records(&self) -> Option<u64> {
        self.inner.len_records()
    }
    fn sidecar_offset(&self) -> u64 {
        self.inner.sidecar_offset()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        self.inner.restore_sidecar(committed)
    }
}
