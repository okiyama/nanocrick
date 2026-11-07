//! The window-side choice that needs no display (petri-design §6.2): the surface format.
use nc_petri::render::window::pick_format;
use wgpu::TextureFormat as F;

// @spec NC-ZOO-PETRI-VIEW-029
#[test]
fn the_surface_format_is_a_non_srgb_8_bit_format_or_none() {
    assert_eq!(pick_format(&[F::Bgra8UnormSrgb, F::Bgra8Unorm, F::Rgba8Unorm]), Some(F::Bgra8Unorm));
    assert_eq!(pick_format(&[F::Rgba16Float, F::Rgba8UnormSrgb, F::Rgba8Unorm]), Some(F::Rgba8Unorm));
    // No non-sRGB 8-bit format offered: no format (run_window exits 69 naming the surface formats).
    assert_eq!(pick_format(&[F::Bgra8UnormSrgb, F::Rgb10a2Unorm, F::Rgba16Float]), None);
    assert_eq!(pick_format(&[]), None);
}
