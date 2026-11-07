//! The viewer's `Controls` handle (petri-design §5.3, §7.2), shared by the window, the headless
//! tests, the source and the observer.
use crate::command::seed_record;
use crate::consts::Params;
use crate::prng::{byte, SplitMix64};
use nanocrick::WireRecord;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Default)]
pub(crate) struct CtlState {
    pub pause_req: bool,
    pub blocked: bool,
    pub resume_gen: u64,
    pub quit: bool,
    pub checkpoint_req: bool,
    pub queued: VecDeque<WireRecord>,
    pub finished: bool,
    pub viewer_rng: u64,
}

pub(crate) struct Shared {
    pub m: Mutex<CtlState>,
    pub cv: Condvar,
    pub png_req: AtomicBool,
    pub params: Params,
}

/// A cloneable handle on the running dish's controls.
#[derive(Clone)]
pub struct Controls {
    pub(crate) inner: Arc<Shared>,
}

impl Controls {
    /// Controls of a run of `params`; the viewer stream starts at `!seed` (§3.4).
    pub fn new(params: Params) -> Controls {
        let st = CtlState { viewer_rng: !params.seed, ..CtlState::default() };
        Controls { inner: Arc::new(Shared { m: Mutex::new(st), cv: Condvar::new(), png_req: AtomicBool::new(false), params }) }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, CtlState> {
        self.inner.m.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// The run constants.
    pub fn params(&self) -> &Params {
        &self.inner.params
    }
    /// `Space` while running: pause at the next frame boundary.
    // @spec NC-ZOO-PETRI-CLI-012
    pub fn pause(&self) {
        self.lock().pause_req = true;
    }
    /// `Space` while paused: resume.
    // @spec NC-ZOO-PETRI-CLI-012
    pub fn resume(&self) {
        let mut st = self.lock();
        st.pause_req = false;
        if st.blocked {
            st.blocked = false;
            st.resume_gen += 1;
            self.inner.cv.notify_all();
        }
    }
    /// True while a pause is requested or in effect.
    pub fn paused(&self) -> bool {
        self.lock().pause_req
    }
    /// `S`: the next generated frame's TICK is followed by a CHECKPOINT.
    // @spec NC-ZOO-PETRI-CLI-013
    pub fn checkpoint(&self) {
        self.lock().checkpoint_req = true;
    }
    /// `P`: the observer writes the picture of the last frame it applied (ignored while it
    /// awaits a `FULL` frame).
    // @spec NC-ZOO-PETRI-VIEW-013
    pub fn png(&self) {
        self.inner.png_req.store(true, Ordering::SeqCst);
    }
    /// Observer side: consumes a `P` request.
    pub fn take_png_request(&self) -> bool {
        self.inner.png_req.swap(false, Ordering::SeqCst)
    }
    /// A left click on cell `(x, y)`: queues a `SEED` with genome, colour and PRNG seed from the
    /// next three outputs of the viewer stream (§3.4, §7.2). Ignored off the grid.
    // @spec NC-ZOO-PETRI-CLI-014
    pub fn seed(&self, x: u32, y: u32) -> bool {
        let p = &self.inner.params;
        if x >= p.w || y >= p.h {
            return false;
        }
        let mut st = self.lock();
        let mut mix = SplitMix64(st.viewer_rng);
        let (o1, o2, o3) = (mix.next(), mix.next(), mix.next());
        st.viewer_rng = mix.0;
        let genome = std::array::from_fn(|k| byte(o1, k));
        let color = std::array::from_fn(|k| byte(o2, k));
        st.queued.push_back(seed_record(y * p.w + x, genome, color, o3 as u32));
        true
    }
    /// Queues one command record for the next frame (the source sets its `sequence_id` and
    /// the fields it owns).
    pub fn queue_command(&self, rec: WireRecord) {
        self.lock().queued.push_back(rec);
    }
    /// The number of commands queued and not yet handed out.
    pub fn queued_len(&self) -> usize {
        self.lock().queued.len()
    }
    /// `Esc` or window close: the source returns 0 at its next pull.
    // @spec NC-ZOO-PETRI-CLI-015
    pub fn quit(&self) {
        self.lock().quit = true;
        self.inner.cv.notify_all();
    }
    /// True once `quit` was called.
    pub fn quitting(&self) -> bool {
        self.lock().quit
    }
    /// True while the source is blocked in a pause, so everything it emitted has been handled.
    pub fn is_quiescent(&self) -> bool {
        self.lock().blocked
    }
    /// Blocks until the source is blocked in a pause (true) or the run has finished (false).
    pub fn wait_quiescent(&self) -> bool {
        let mut st = self.lock();
        while !st.blocked && !st.finished {
            st = self.inner.cv.wait(st).unwrap_or_else(|e| e.into_inner());
        }
        st.blocked
    }
    /// True once the run has finished.
    pub fn finished(&self) -> bool {
        self.lock().finished
    }
    /// Marks the run finished (or running) and wakes waiters.
    pub(crate) fn set_finished(&self, on: bool) {
        self.lock().finished = on;
        self.inner.cv.notify_all();
    }
    /// Source side, at a frame boundary: blocks while a pause is requested. `None` on quit,
    /// else whether the source was paused.
    pub(crate) fn gate(&self) -> Option<bool> {
        let mut st = self.lock();
        if st.quit {
            return None;
        }
        if !st.pause_req {
            return Some(false);
        }
        st.blocked = true;
        self.inner.cv.notify_all();
        let gen = st.resume_gen;
        while !st.quit && st.resume_gen == gen {
            st = self.inner.cv.wait(st).unwrap_or_else(|e| e.into_inner());
        }
        st.blocked = false;
        self.inner.cv.notify_all();
        if st.quit {
            None
        } else {
            Some(true)
        }
    }
    /// Source side: consumes a checkpoint request.
    pub(crate) fn take_checkpoint_request(&self) -> bool {
        std::mem::take(&mut self.lock().checkpoint_req)
    }
    /// Source side: moves up to `max` queued commands into `out`, in queue order.
    pub(crate) fn take_commands(&self, out: &mut VecDeque<WireRecord>, max: usize) {
        let mut st = self.lock();
        let n = st.queued.len().min(max);
        out.extend(st.queued.drain(..n));
    }
}

/// The cell under the cursor at `(cx, cy)` (physical pixels) of an `sw × sh` surface (§7.2):
/// `None` unless `0 <= floor(cx) < sw` and `0 <= floor(cy) < sh`, else
/// `(px × W / sw, (sh − 1 − py) × H / sh)`, the shader's mapping.
// @spec NC-ZOO-PETRI-CLI-022
pub fn cursor_to_cell(cx: f64, cy: f64, sw: u32, sh: u32, w: u32, h: u32) -> Option<(u32, u32)> {
    let (px, py) = (cx.floor(), cy.floor());
    if !(px >= 0.0 && py >= 0.0 && px < f64::from(sw) && py < f64::from(sh)) {
        return None;
    }
    let (px, py) = (px as u64, py as u64);
    Some(((px * u64::from(w) / u64::from(sw)) as u32, ((u64::from(sh) - 1 - py) * u64::from(h) / u64::from(sh)) as u32))
}
