// lane: run-start
//! The observer between the engine and the caller's wrapped source (`engine-design.md` §5.4, *The resume
//! point*). It sees what the engine asks, whatever the wrapper does with it, and forwards every call.

use crate::run::ResumePoint;
use nanocrick::{NcError, Source, WireRecord};
use std::sync::{Arc, Mutex};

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

impl Observation {
    /// Where the run began, once the engine has restored (RUN-075 to RUN-078, RUN-128).
    pub(super) fn resume_point(&self) -> ResumePoint {
        let _ = &self.seen;
        todo!()
    }
}

impl<S: Source> Source for Observed<S> {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        let _ = (buf, &mut self.inner, &self.seen);
        todo!()
    }
    fn seek(&mut self, record_index: u64) -> Result<(), NcError> {
        let _ = record_index;
        todo!()
    }
    fn len_records(&self) -> Option<u64> {
        todo!()
    }
    fn sidecar_offset(&self) -> u64 {
        todo!()
    }
    fn restore_sidecar(&mut self, committed: u64) -> Result<(), NcError> {
        let _ = committed;
        todo!()
    }
}
