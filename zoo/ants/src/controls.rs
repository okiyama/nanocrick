//! The viewer's `Controls` handle (ants-design §5.3, §7.2, §9.2), shared by the window, the
//! headless tests and the source.
use crate::consts::{Params, RuleSet};
use crate::dvr::DvrRing;
use crate::frames::Frames;
use crate::command::{spawn_record, CMD_SPAWN};
use crate::prng::SplitMix64;
use crate::slots::state;
use nanocrick::WireRecord;
use std::sync::{Arc, Condvar, Mutex};

#[derive(Default)]
pub(crate) struct CtlState {
    pub pause_req: bool,
    pub blocked: bool,
    pub resume_gen: u64,
    pub quit: bool,
    pub swap_req: bool,
    pub swap_pending: bool,
    pub rules: Option<RuleSet>,
    pub queued: std::collections::VecDeque<WireRecord>,
    pub cursor: Option<usize>,
    pub skip_commands: bool,
    pub finished: bool,
    pub viewer_rng: u64,
}

pub(crate) struct Shared {
    pub m: Mutex<CtlState>,
    pub cv: Condvar,
    pub dvr: Arc<Mutex<DvrRing>>,
    pub frames: Arc<Frames>,
    pub params: Params,
}

/// A cloneable handle on the running zoo's controls.
#[derive(Clone)]
pub struct Controls {
    pub(crate) inner: Arc<Shared>,
}

impl Controls {
    /// Controls over the process's DVR ring and frame buffer.
    pub fn new(params: Params, dvr: Arc<Mutex<DvrRing>>, frames: Arc<Frames>) -> Controls {
        let st = CtlState { rules: Some(params.rules), viewer_rng: params.seed ^ 0x5649_4557_4552, ..CtlState::default() };
        Controls { inner: Arc::new(Shared { m: Mutex::new(st), cv: Condvar::new(), dvr, frames, params }) }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, CtlState> {
        self.inner.m.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Pause at the next frame boundary (`Space` while running).
    // @spec NC-ZOO-ANTS-CLI-007
    pub fn pause(&self) {
        self.lock().pause_req = true;
    }
    /// Resume a paused run (`Space` while paused). With the DVR cursor on an entry older than the
    /// newest, the handler loads that entry at the next tick and the first frame carries no
    /// command (ants-design §7.3).
    // @spec NC-ZOO-ANTS-DVR-004, NC-ZOO-ANTS-DVR-005
    pub fn resume(&self) {
        let mut st = self.lock();
        st.pause_req = false;
        if st.blocked {
            if let Some(k) = st.cursor {
                let mut ring = self.inner.dvr.lock().unwrap_or_else(|e| e.into_inner());
                if k + 1 < ring.len() {
                    ring.set_pending_load(Some(k));
                    st.skip_commands = true;
                }
            }
            st.cursor = None;
            st.blocked = false;
            st.resume_gen += 1;
            self.inner.cv.notify_all();
        }
    }
    fn step(&self, back: bool) -> Option<usize> {
        let mut st = self.lock();
        if !st.blocked {
            return None;
        }
        let len = self.inner.dvr.lock().unwrap_or_else(|e| e.into_inner()).len();
        let c = st.cursor?;
        let n = if back { c.saturating_sub(1) } else { (c + 1).min(len.saturating_sub(1)) };
        st.cursor = Some(n);
        Some(n)
    }
    /// `[`: move the DVR cursor one entry older while paused and quiescent; `None` when ignored.
    // @spec NC-ZOO-ANTS-DVR-002
    pub fn step_back(&self) -> Option<usize> {
        self.step(true)
    }
    /// `]`: move the DVR cursor one entry newer while paused and quiescent; `None` when ignored.
    // @spec NC-ZOO-ANTS-DVR-002
    pub fn step_forward(&self) -> Option<usize> {
        self.step(false)
    }
    /// `H`: request the hot-swap `basic` → `berserker`; false when ignored (under `berserker`
    /// or while a swap is pending).
    // @spec NC-ZOO-ANTS-SWAP-001
    pub fn hot_swap(&self) -> bool {
        let mut st = self.lock();
        if st.rules != Some(RuleSet::Basic) || st.swap_pending {
            return false;
        }
        st.swap_pending = true;
        st.swap_req = true;
        true
    }
    /// A mouse button: queue `SPAWN`s for up to 64 ants of `colony` at `(x, y)` (clamped into the
    /// arena), home at the colony's nest, into the lowest-indexed slots that are `EMPTY` or `DEAD`
    /// in the newest frame and not named by a queued spawn, each with a seed from the viewer's own
    /// SplitMix64 stream. Returns how many were queued (0 before the first frame).
    // @spec NC-ZOO-ANTS-CLI-008
    pub fn spawn(&self, colony: u32, x_mm: i32, y_mm: i32) -> usize {
        if colony > 1 {
            return 0;
        }
        let c = self.inner.params.consts();
        let (x, y) = (x_mm.clamp(0, c.arena_w_mm - 1), y_mm.clamp(0, c.arena_h_mm - 1));
        let mut st = self.lock();
        let named: std::collections::BTreeSet<u32> = st.queued.iter().filter(|r| r.category_code == CMD_SPAWN).map(|r| r.domain_id).collect();
        let free = self.inner.frames.with_newest(|_, bytes| {
            let st_of = |i: usize| (u32::from_le_bytes(bytes[i * 64 + 16..i * 64 + 20].try_into().unwrap()) >> 2) & 0x3F;
            (1..bytes.len() / 64).filter(|&i| matches!(st_of(i), state::EMPTY | state::DEAD) && !named.contains(&(i as u32))).map(|i| i as u32).take(64).collect::<Vec<u32>>()
        });
        let Some(free) = free else { return 0 };
        let mut mix = SplitMix64(st.viewer_rng);
        for &i in &free {
            st.queued.push_back(spawn_record(i, x, y, colony, mix.next() as u32, c.nest(colony)));
        }
        st.viewer_rng = mix.0;
        free.len()
    }
    /// Queue one command record for the next frame (the source sets its `sequence_id` and
    /// zeroes the fields it owns).
    pub fn queue_command(&self, rec: WireRecord) {
        self.lock().queued.push_back(rec);
    }
    /// `Esc` or window close: the source returns 0 at its next pull.
    // @spec NC-ZOO-ANTS-CLI-009
    pub fn quit(&self) {
        self.lock().quit = true;
        self.inner.cv.notify_all();
    }
    /// True while the source is blocked in a pause, so everything it emitted has been handled.
    pub fn is_quiescent(&self) -> bool {
        self.lock().blocked
    }
    /// Blocks until the run is quiescent (true) or has finished (false).
    pub fn wait_quiescent(&self) -> bool {
        let mut st = self.lock();
        while !st.blocked && !st.finished {
            st = self.inner.cv.wait(st).unwrap_or_else(|e| e.into_inner());
        }
        st.blocked
    }
    /// The DVR cursor while quiescent (logical ring index, 0 = oldest).
    pub fn dvr_cursor(&self) -> Option<usize> {
        let st = self.lock();
        if st.blocked {
            st.cursor
        } else {
            None
        }
    }
    /// True once the run has finished.
    pub fn finished(&self) -> bool {
        self.lock().finished
    }
    /// Marks the run finished (or running again) and wakes waiters.
    pub(crate) fn set_finished(&self, on: bool) {
        self.lock().finished = on;
        self.inner.cv.notify_all();
    }
    /// The hot-swap is done: `rules` now runs.
    pub(crate) fn set_rules(&self, rules: RuleSet) {
        let mut st = self.lock();
        st.rules = Some(rules);
        st.swap_pending = false;
        st.swap_req = false;
    }
    /// Source side: the quit flag.
    pub(crate) fn quitting(&self) -> bool {
        self.lock().quit
    }
    /// Source side, at a frame boundary: blocks while a pause is requested. Returns `None` on
    /// quit, else whether the source was paused.
    pub(crate) fn gate(&self) -> Option<bool> {
        let mut st = self.lock();
        if st.quit {
            return None;
        }
        if !st.pause_req {
            return Some(false);
        }
        st.blocked = true;
        let len = self.inner.dvr.lock().unwrap_or_else(|e| e.into_inner()).len();
        st.cursor = len.checked_sub(1);
        self.inner.cv.notify_all();
        let gen = st.resume_gen;
        while !st.quit && st.resume_gen == gen {
            st = self.inner.cv.wait(st).unwrap_or_else(|e| e.into_inner());
        }
        st.blocked = false;
        st.cursor = None;
        self.inner.cv.notify_all();
        if st.quit {
            None
        } else {
            Some(true)
        }
    }
    /// Source side: consumes a hot-swap request not yet latched.
    pub(crate) fn take_swap_request(&self) -> bool {
        std::mem::take(&mut self.lock().swap_req)
    }
    /// Source side: moves the queued commands into `out`, unless the frame follows a DVR fork.
    pub(crate) fn take_commands(&self, out: &mut std::collections::VecDeque<WireRecord>) {
        let mut st = self.lock();
        if std::mem::take(&mut st.skip_commands) {
            return;
        }
        out.extend(st.queued.drain(..));
    }
    /// The process's DVR ring.
    pub fn dvr(&self) -> &Arc<Mutex<DvrRing>> {
        &self.inner.dvr
    }
    /// The process's frame buffer.
    pub fn frames(&self) -> &Arc<Frames> {
        &self.inner.frames
    }
    /// The rule set currently running.
    pub fn rules(&self) -> RuleSet {
        self.inner.m.lock().unwrap().rules.unwrap_or(RuleSet::Basic)
    }
    /// True while a hot-swap is requested and not yet done.
    pub fn swap_pending(&self) -> bool {
        self.inner.m.lock().unwrap().swap_pending
    }
    /// The number of commands queued and not yet handed out.
    pub fn queued_len(&self) -> usize {
        self.inner.m.lock().unwrap().queued.len()
    }
}
