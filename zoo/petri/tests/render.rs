//! The GPU path (petri-design §6.2, §6.6): the exhibit's own shaders and buffers on the software
//! adapter, checked pixel by pixel against the colour mapping of the slot under each pixel.
//! When no adapter with compute shaders and fragment-stage storage buffers can be created, each
//! GPU test prints `render test unavailable: <why>` and returns (the zoo sub-HLD convention).
use nc_petri::colour::colour;
use nc_petri::frames::{channel, FrameKind};
use nc_petri::render::gpu::{check_caps, required_limits, Caps};
use nc_petri::render::{Offscreen, DELTA_CHUNK, SCATTER_WGSL, VIEW_WGSL};

/// A hand-built table of `w × h` cells padded to `slot_count` slots: every kind (EMPTY, LIVE,
/// REMAINS and the unused value 7) and colours derived from the cell index and `salt`. The
/// padding stays zero.
fn table(w: u32, h: u32, slot_count: usize, salt: u32) -> Vec<u8> {
    let mut t = vec![0u8; slot_count * 64];
    for i in 0..(w * h) as usize {
        let s = &mut t[i * 64..i * 64 + 64];
        let k = (i as u32).wrapping_add(salt) % 4;
        s[0] = [0u8, 1, 2, 7][k as usize];
        let v = (i as u32).wrapping_mul(2_654_435_761).wrapping_add(salt.wrapping_mul(97));
        s[1] = (v >> 24) as u8 | 0x10;
        s[2] = (v >> 16) as u8;
        s[3] = (i as u8) ^ (salt as u8);
        // Bytes beyond the colour must not reach the screen.
        for (b, x) in s[4..].iter_mut().enumerate() {
            *x = (b as u8).wrapping_mul(31) ^ (i as u8);
        }
    }
    t
}

fn offscreen(w: u32, h: u32, slot_count: u64) -> Option<Offscreen> {
    match Offscreen::new(w, h, slot_count) {
        Ok(o) => {
            eprintln!("render test on {}", o.adapter);
            Some(o)
        }
        Err(why) => {
            eprintln!("render test unavailable: {why}");
            None
        }
    }
}

/// Delivers `first` as one `FULL` frame and then `second` as one `DELTA` frame of the cells in
/// `touched` (in that order) through the exhibit's frame channel into `o`.
fn deliver(o: &mut Offscreen, slot_count: u64, first: &[u8], second: &[u8], touched: &[u32]) {
    let (mut publisher, mut observer) = channel(slot_count, 8);
    assert_eq!(publisher.publish_tick(1, first, &[]), Some(FrameKind::Full));
    assert_eq!(publisher.publish_tick(2, second, touched), Some(FrameKind::Delta));
    let mut kinds = Vec::new();
    while let Some(k) = observer.with_next(|f| {
        o.apply(f);
        f.kind
    }) {
        kinds.push(k);
    }
    assert_eq!(kinds, [FrameKind::Full, FrameKind::Delta]);
}

/// The 64 × 36 table of §6.6 after a `FULL` frame and a `DELTA` frame rewriting a scattered
/// subset of cells.
fn small_dish() -> (Vec<u8>, Vec<u8>, Vec<u32>) {
    const SC: usize = 3072;
    let first = table(64, 36, SC, 0);
    let mut second = first.clone();
    let other = table(64, 36, SC, 5);
    // A scattered subset, not in index order: every cell whose index is 3 or 7 mod 11, reversed.
    let mut touched: Vec<u32> = (0..64 * 36).filter(|i| i % 11 == 3 || i % 11 == 7).collect();
    touched.reverse();
    for &i in &touched {
        let i = i as usize * 64;
        second[i..i + 64].copy_from_slice(&other[i..i + 64]);
    }
    (first, second, touched)
}

fn rgba_at(img: &[u8], sw: u32, px: u32, py: u32) -> [u8; 4] {
    let k = ((py * sw + px) * 4) as usize;
    [img[k], img[k + 1], img[k + 2], img[k + 3]]
}

fn expected(region: &[u8], i: usize) -> [u8; 4] {
    let c = colour(&region[i * 64..i * 64 + 64]);
    [c[0], c[1], c[2], 255]
}

// @spec NC-ZOO-PETRI-VIEW-019, NC-ZOO-PETRI-VIEW-008, NC-ZOO-PETRI-VIEW-009
#[test]
fn a_64_by_36_dish_draws_one_pixel_per_cell_from_the_bottom_left() {
    let (first, second, touched) = small_dish();
    let Some(mut o) = offscreen(64, 36, 3072) else { return };
    deliver(&mut o, 3072, &first, &second, &touched);
    let img = o.render(64, 36);
    assert_eq!(img.len(), 64 * 36 * 4);
    let mut kinds = [0usize; 256];
    for y in 0..36u32 {
        for x in 0..64u32 {
            let i = (y * 64 + x) as usize;
            kinds[second[i * 64] as usize] += 1;
            assert_eq!(rgba_at(&img, 64, x, 35 - y), expected(&second, i), "cell ({x}, {y}) = slot {i}, kind {}", second[i * 64]);
        }
    }
    assert!(kinds[0] > 0 && kinds[1] > 0 && kinds[2] > 0 && kinds[7] > 0, "every kind is covered: {:?}", &kinds[..8]);
    // The DELTA frame changed what is drawn: some touched cell differs between the two tables.
    assert!(touched.iter().any(|&i| expected(&first, i as usize) != expected(&second, i as usize)));
}

// @spec NC-ZOO-PETRI-VIEW-020, NC-ZOO-PETRI-VIEW-008
#[test]
fn a_128_by_72_surface_scales_the_dish_by_two() {
    let (first, second, touched) = small_dish();
    let Some(mut o) = offscreen(64, 36, 3072) else { return };
    deliver(&mut o, 3072, &first, &second, &touched);
    let img = o.render(128, 72);
    assert_eq!(img.len(), 128 * 72 * 4);
    for py in 0..72u32 {
        for px in 0..128u32 {
            let (x, y) = (px / 2, (71 - py) / 2);
            let i = (y * 64 + x) as usize;
            assert_eq!(rgba_at(&img, 128, px, py), expected(&second, i), "pixel ({px}, {py}) = cell ({x}, {y})");
        }
    }
}

// @spec NC-ZOO-PETRI-VIEW-007
#[test]
fn a_delta_frame_larger_than_one_chunk_applies_every_entry_in_order() {
    // 320 × 240 = 76,800 cells, more than one 65,536-entry chunk; every cell is in the delta.
    const W: u32 = 320;
    const H: u32 = 240;
    let sc = (W * H) as u64;
    assert!(sc as usize > DELTA_CHUNK && DELTA_CHUNK == 65_536);
    let first = table(W, H, sc as usize, 1);
    let second = table(W, H, sc as usize, 2);
    // Descending order, so the first chunk covers the high indices and the second the low ones.
    let touched: Vec<u32> = (0..W * H).rev().collect();
    let Some(mut o) = offscreen(W, H, sc) else { return };
    deliver(&mut o, sc, &first, &second, &touched);
    let img = o.render(W, H);
    for y in 0..H {
        for x in 0..W {
            let i = (y * W + x) as usize;
            assert_eq!(rgba_at(&img, W, x, H - 1 - y), expected(&second, i), "cell ({x}, {y})");
        }
    }
    // Non-square scaling with a remainder: x = px × W / sw, y = (sh − 1 − py) × H / sh.
    let (sw, sh) = (97u32, 61u32);
    let img = o.render(sw, sh);
    for py in 0..sh {
        for px in 0..sw {
            let (x, y) = (px * W / sw, (sh - 1 - py) * H / sh);
            assert_eq!(rgba_at(&img, sw, px, py), expected(&second, (y * W + x) as usize), "pixel ({px}, {py})");
        }
    }
}

// @spec NC-ZOO-PETRI-VIEW-007, NC-ZOO-PETRI-VIEW-008, NC-ZOO-PETRI-VIEW-009
#[test]
fn the_shaders_scatter_sixteen_words_and_map_colours_in_integers() {
    assert!(SCATTER_WGSL.contains("@workgroup_size(64)"));
    assert!(SCATTER_WGSL.contains("16u"));
    assert!(VIEW_WGSL.contains("* 35u / 100u"));
    assert!(!VIEW_WGSL.contains("0.35"));
}

// @spec NC-ZOO-PETRI-VIEW-010
#[test]
fn an_adapter_lacking_a_capability_or_limit_is_refused_naming_it() {
    let sc = 3_686_400u64;
    let need = sc * 64;
    let good = Caps { compute_shaders: true, fragment_storage: true, max_storage_buffers_per_shader_stage: 8, max_storage_buffer_binding_size: need, max_buffer_size: need };
    assert!(check_caps(&good, sc).is_ok());
    let e = check_caps(&Caps { compute_shaders: false, ..good }, sc).unwrap_err();
    assert!(e.contains("COMPUTE_SHADERS"), "{e}");
    let e = check_caps(&Caps { fragment_storage: false, ..good }, sc).unwrap_err();
    assert!(e.contains("FRAGMENT_STORAGE"), "{e}");
    let e = check_caps(&Caps { max_storage_buffers_per_shader_stage: 1, ..good }, sc).unwrap_err();
    assert!(e.contains("max_storage_buffers_per_shader_stage"), "{e}");
    let e = check_caps(&Caps { max_storage_buffer_binding_size: need - 1, ..good }, sc).unwrap_err();
    assert!(e.contains("max_storage_buffer_binding_size"), "{e}");
    let e = check_caps(&Caps { max_buffer_size: need - 1, ..good }, sc).unwrap_err();
    assert!(e.contains("max_buffer_size"), "{e}");
    // A slot region whose size does not fit u64 is refused, not wrapped.
    assert!(check_caps(&good, u64::MAX / 16).is_err());
    // The request: at least slot_count × 64, the larger of that and the default, never above the
    // adapter's own limit.
    let mut adapter = wgpu::Limits { max_storage_buffer_binding_size: need * 2, max_buffer_size: need * 2, ..Default::default() };
    let d = wgpu::Limits::default();
    let l = required_limits(&adapter, sc);
    assert_eq!((l.max_storage_buffer_binding_size, l.max_buffer_size), (need.max(d.max_storage_buffer_binding_size), need.max(d.max_buffer_size)));
    let small = required_limits(&adapter, 1024);
    assert_eq!((small.max_storage_buffer_binding_size, small.max_buffer_size), (d.max_storage_buffer_binding_size, d.max_buffer_size));
    // A region above both defaults is requested exactly, within the adapter's ceiling.
    let big = 1u64 << 24;
    adapter.max_storage_buffer_binding_size = big * 64 + 1;
    adapter.max_buffer_size = big * 64 + 1;
    let l = required_limits(&adapter, big);
    assert_eq!((l.max_storage_buffer_binding_size, l.max_buffer_size), (big * 64, big * 64));
}
