//! The PNG format (petri-design §6.4): 8-bit RGB, non-interlaced, no ancillary chunks, fixed
//! settings, PNG row `r` = grid row `H − 1 − r`.
use nc_petri::png::{encode, Pixels};

fn chunks(png: &[u8]) -> Vec<String> {
    let mut v = Vec::new();
    let mut at = 8;
    while at + 8 <= png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        v.push(String::from_utf8_lossy(&png[at + 4..at + 8]).into_owned());
        at += 12 + len;
    }
    v
}

// @spec NC-ZOO-PETRI-VIEW-012
#[test]
fn a_picture_encodes_as_rgb8_without_ancillary_chunks_with_the_bottom_row_last() {
    let (w, h) = (5u32, 3u32);
    let cells: Vec<u8> = (0..w * h).flat_map(|i| [i as u8, (i * 3) as u8, 200]).collect();
    let png = encode(w, h, &cells, Pixels::Rgb);
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let names = chunks(&png);
    assert!(names.iter().all(|n| n == "IHDR" || n == "IDAT" || n == "IEND"), "{names:?}");
    let dec = png::Decoder::new(std::io::Cursor::new(png.clone()));
    let mut r = dec.read_info().unwrap();
    let info = r.info();
    assert_eq!((info.width, info.height, info.color_type, info.bit_depth, info.interlaced), (w, h, png::ColorType::Rgb, png::BitDepth::Eight, false));
    let mut out = vec![0u8; r.output_buffer_size().unwrap()];
    r.next_frame(&mut out).unwrap();
    for row in 0..h as usize {
        let y = h as usize - 1 - row;
        assert_eq!(&out[row * 15..row * 15 + 15], &cells[y * 15..y * 15 + 15], "PNG row {row} is grid row {y}");
    }
    assert_eq!(encode(w, h, &cells, Pixels::Rgb), png, "fixed settings: the same bytes every time");
    let rgba: Vec<u8> = cells.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect();
    assert_eq!(encode(w, h, &rgba, Pixels::Rgba), png, "the colour mirror encodes to the same image");
}
