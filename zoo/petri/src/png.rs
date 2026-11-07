//! PNG encoding of the dish's picture (petri-design §6.4, §6.5): 8-bit RGB, no interlacing, no
//! ancillary chunks, fixed compression settings; PNG row `r` holds grid row `H − 1 − r`.
use crate::colour::ColourMirror;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Bytes per pixel of a picture buffer passed to the encoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    /// r, g, b per cell (the headless `--png` buffer and `nc-petri png`).
    Rgb,
    /// r, g, b, 255 per cell (the CPU colour mirror).
    Rgba,
}

/// Encodes a `w × h` picture given in slot order (cell `y × w + x`, bottom row first) as PNG
/// bytes, flipping it so that PNG row `r` is grid row `h − 1 − r`.
// @spec NC-ZOO-PETRI-VIEW-012
pub fn encode(w: u32, h: u32, cells: &[u8], px: Pixels) -> Vec<u8> {
    let bpp = match px {
        Pixels::Rgb => 3,
        Pixels::Rgba => 4,
    };
    let (wu, hu) = (w as usize, h as usize);
    let mut rows = vec![0u8; wu * hu * 3];
    for r in 0..hu {
        let y = hu - 1 - r;
        let src = &cells[y * wu * bpp..(y + 1) * wu * bpp];
        let dst = &mut rows[r * wu * 3..(r + 1) * wu * 3];
        if bpp == 3 {
            dst.copy_from_slice(src);
        } else {
            for (d, s) in dst.chunks_exact_mut(3).zip(src.chunks_exact(4)) {
                d.copy_from_slice(&s[..3]);
            }
        }
    }
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::Fast);
        e.set_filter(png::Filter::Adaptive);
        let mut wr = e.write_header().expect("PNG header into memory");
        wr.write_image_data(&rows).expect("PNG data into memory");
        wr.finish().expect("PNG end into memory");
    }
    out
}

/// Encodes and writes a picture to `path`, creating its parent folder.
pub fn write_png(path: &Path, w: u32, h: u32, cells: &[u8], px: Pixels) -> std::io::Result<()> {
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, encode(w, h, cells, px))
}

/// `<dir>/frames/<tick:020>.png`.
pub fn frame_path(dir: &Path, tick: u64) -> PathBuf {
    dir.join("frames").join(format!("{tick:020}.png"))
}

struct Job {
    path: PathBuf,
    buf: Vec<u8>,
}

/// The PNG writer thread (§6.4): fed with copies of the colour mirror in one of two buffers
/// allocated at start; when both are busy, `submit` waits for one.
// @spec NC-ZOO-PETRI-VIEW-024
pub struct PngWriter {
    w: u32,
    h: u32,
    jobs: Option<Sender<Job>>,
    free: Receiver<Vec<u8>>,
    thread: Option<JoinHandle<()>>,
    errors: Arc<Mutex<Vec<String>>>,
    written: Arc<Mutex<Vec<PathBuf>>>,
}

impl PngWriter {
    /// A writer of `w × h` pictures with its two mirror-sized buffers.
    pub fn new(w: u32, h: u32) -> PngWriter {
        let n = w as usize * h as usize * 4;
        let (jobs_tx, jobs_rx) = channel::<Job>();
        let (free_tx, free_rx) = channel::<Vec<u8>>();
        for _ in 0..2 {
            free_tx.send(vec![0u8; n]).expect("free buffer");
        }
        let errors = Arc::new(Mutex::new(Vec::new()));
        let written = Arc::new(Mutex::new(Vec::new()));
        let (e2, w2) = (errors.clone(), written.clone());
        let thread = std::thread::Builder::new()
            .name("petri-png".into())
            .spawn(move || {
                for job in jobs_rx {
                    match write_png(&job.path, w, h, &job.buf, Pixels::Rgba) {
                        Ok(()) => w2.lock().unwrap_or_else(|e| e.into_inner()).push(job.path.clone()),
                        Err(e) => e2.lock().unwrap_or_else(|e| e.into_inner()).push(format!("{}: {e}", job.path.display())),
                    }
                    let _ = free_tx.send(job.buf);
                }
            })
            .expect("PNG writer thread");
        PngWriter { w, h, jobs: Some(jobs_tx), free: free_rx, thread: Some(thread), errors, written }
    }
    /// Copies `mirror` into a free buffer (waiting for one) and queues it for `path`.
    pub fn submit(&mut self, path: PathBuf, mirror: &ColourMirror) {
        debug_assert_eq!((mirror.w, mirror.h), (self.w, self.h));
        let Ok(mut buf) = self.free.recv() else { return };
        buf.copy_from_slice(&mirror.rgba);
        if let Some(j) = &self.jobs {
            let _ = j.send(Job { path, buf });
        }
    }
    /// Waits for every queued picture to be written; returns the I/O errors so far.
    pub fn finish(&mut self) -> Vec<String> {
        self.jobs.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.errors.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    /// The files written so far.
    pub fn written(&self) -> Vec<PathBuf> {
        self.written.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for PngWriter {
    fn drop(&mut self) {
        self.finish();
    }
}

/// The observer's picture keeping lives in `observe`; re-exported here for the renderer.
pub use crate::observe::Pictures;
