//! The observer's picture keeping (petri-design §6.4): the CPU colour mirror, timelapse PNGs
//! and `P`, shared by the windowed renderer and any headless observer.
use crate::colour::ColourMirror;
use crate::controls::Controls;
use crate::frames::{Frame, Observer};
use crate::png::{frame_path, PngWriter};
use std::path::{Path, PathBuf};

/// The observer's picture keeping (§6.4): the CPU colour mirror, timelapse PNGs and `P`.
/// The renderer thread calls [`Pictures::on_frame`] on every frame it applies (after its own
/// upload) and [`Pictures::poll`] while no frame arrives.
pub struct Pictures {
    pub mirror: ColourMirror,
    writer: PngWriter,
    dir: PathBuf,
    timelapse_every: u64,
    controls: Controls,
    last_tick: Option<u64>,
    written_ticks: std::collections::BTreeSet<u64>,
}

impl Pictures {
    /// The picture keeping of a `w × h` dish whose PNGs go to `<dir>/frames/`.
    pub fn new(dir: &Path, w: u32, h: u32, timelapse_every: u64, controls: Controls) -> Pictures {
        Pictures { mirror: ColourMirror::new(w, h), writer: PngWriter::new(w, h), dir: dir.to_path_buf(), timelapse_every, controls, last_tick: None, written_ticks: Default::default() }
    }
    /// Applies `f` (handed out by the observer, in order) to the colour mirror; with
    /// `--timelapse-every N > 0` and a tick id that is a multiple of `N`, writes the picture to
    /// `<dir>/frames/<tick:020>.png`; then serves a pending `P` request (a frame was just applied,
    /// so the observer is not awaiting a `FULL` frame).
    // @spec NC-ZOO-PETRI-VIEW-011, NC-ZOO-PETRI-VIEW-014
    pub fn on_frame(&mut self, f: &Frame) {
        self.mirror.apply(f);
        self.last_tick = Some(f.tick);
        let lapse = self.timelapse_every > 0 && f.tick.is_multiple_of(self.timelapse_every);
        if self.controls.take_png_request() || lapse {
            self.write(f.tick);
        }
    }
    /// Writes the picture of `tick` once per process (§6.4, `P` and the timelapse together).
    // @spec NC-ZOO-PETRI-VIEW-028
    fn write(&mut self, tick: u64) {
        if self.written_ticks.insert(tick) {
            self.writer.submit(frame_path(&self.dir, tick), &self.mirror);
        }
    }
    /// The same as [`Pictures::on_frame`].
    pub fn apply(&mut self, f: &Frame) {
        self.on_frame(f)
    }
    /// Between frames (paused, idle): serves a `P` request with the picture of the last frame
    /// applied, named by its tick id, unless the observer awaits a `FULL` frame (the request is
    /// then dropped).
    // @spec NC-ZOO-PETRI-VIEW-013
    pub fn poll(&mut self, obs: &Observer) {
        if self.controls.take_png_request() && !obs.awaiting_full() {
            if let Some(t) = self.last_tick {
                self.write(t);
            }
        }
    }
    /// Waits for the queued PNGs; returns the I/O errors.
    pub fn finish(&mut self) -> Vec<String> {
        self.writer.finish()
    }
    /// The PNG files written so far.
    pub fn written(&self) -> Vec<PathBuf> {
        self.writer.written()
    }
}
