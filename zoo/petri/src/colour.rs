//! The colour mapping of petri-design §6.3 and the observer's CPU colour mirror (§6.4).
use crate::frames::{Frame, FrameKind};
use crate::slots::kind;

/// `colour(slot)`: `color` for a LIVE cell, each channel `color[k] × 35 / 100` (truncating) for
/// REMAINS, and `#000000` for EMPTY and any other `kind`. `slot` is at least the slot's first
/// four bytes (`kind`, `color`).
// @spec NC-ZOO-PETRI-VIEW-009
#[inline]
pub fn colour(slot: &[u8]) -> [u8; 3] {
    match slot[0] {
        kind::LIVE => [slot[1], slot[2], slot[3]],
        kind::REMAINS => [dim(slot[1]), dim(slot[2]), dim(slot[3])],
        _ => [0, 0, 0],
    }
}

#[inline]
fn dim(c: u8) -> u8 {
    (u32::from(c) * 35 / 100) as u8
}

/// The CPU colour mirror: `W × H × 4` bytes in slot order, cell `i` at bytes `4i .. 4i + 4`
/// (r, g, b, 255), kept from the same frames as the slot mirror.
pub struct ColourMirror {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl ColourMirror {
    /// A black mirror of `w × h` cells (alpha 255).
    pub fn new(w: u32, h: u32) -> ColourMirror {
        let n = w as usize * h as usize;
        let mut rgba = vec![0u8; n * 4];
        for px in rgba.chunks_exact_mut(4) {
            px[3] = 255;
        }
        ColourMirror { w, h, rgba }
    }

    fn set(&mut self, i: usize, slot: &[u8]) {
        let c = colour(slot);
        self.rgba[4 * i..4 * i + 3].copy_from_slice(&c);
    }

    /// A `FULL` frame recomputes every cell; a `DELTA` entry with `index < W × H` recomputes
    /// that cell.
    // @spec NC-ZOO-PETRI-VIEW-011
    pub fn apply(&mut self, f: &Frame) {
        let cells = self.w as usize * self.h as usize;
        match f.kind {
            FrameKind::Full => {
                for i in 0..cells {
                    let s = &f.bytes[i * 64..i * 64 + 4];
                    self.set(i, s);
                }
            }
            FrameKind::Delta => {
                for (i, s) in f.entries() {
                    if (i as usize) < cells {
                        self.set(i as usize, s);
                    }
                }
            }
        }
    }
}

/// The picture of a slot region: the RGB colour of cells `0 .. w × h` in slot order, written
/// into `out` (`w × h × 3` bytes).
pub fn picture_into(region: &[u8], w: u32, h: u32, out: &mut [u8]) {
    let cells = w as usize * h as usize;
    for i in 0..cells {
        out[3 * i..3 * i + 3].copy_from_slice(&colour(&region[i * 64..i * 64 + 4]));
    }
}
