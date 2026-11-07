// The draw (petri-design §6.2, §6.3): one fullscreen triangle; the fragment at framebuffer pixel
// (px, py), origin top-left, of an sw × sh surface shows slot y_from_bottom × W + x, with
// x = px × W / sw and y_from_bottom = (sh − 1 − py) × H / sh, all in u32. Word index × 16 of the
// mirror holds kind (bits 0..7) and color (bits 8..31: r, g, b).

struct View {
    w: u32,
    h: u32,
    sw: u32,
    sh: u32,
};

@group(0) @binding(0) var<storage, read> mirror: array<u32>;
@group(0) @binding(1) var<uniform> view: View;

@vertex
fn vs(@builtin(vertex_index) v: u32) -> @builtin(position) vec4<f32> {
    // (-1, -1), (3, -1), (-1, 3): one triangle covering the whole framebuffer.
    let x = f32((v << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(v & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

// The colour mapping of §6.3 in u32: LIVE its color, REMAINS each channel × 35 / 100
// (truncating), any other kind black.
fn colour(word: u32) -> vec3<u32> {
    let kind = word & 0xFFu;
    let c = vec3<u32>((word >> 8u) & 0xFFu, (word >> 16u) & 0xFFu, (word >> 24u) & 0xFFu);
    if (kind == 1u) {
        return c;
    }
    if (kind == 2u) {
        return c * 35u / 100u;
    }
    return vec3<u32>(0u, 0u, 0u);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let px = min(u32(pos.x), view.sw - 1u);
    let py = min(u32(pos.y), view.sh - 1u);
    let x = px * view.w / view.sw;
    let y = (view.sh - 1u - py) * view.h / view.sh;
    let c = colour(mirror[(y * view.w + x) * 16u]);
    return vec4<f32>(f32(c.x) / 255.0, f32(c.y) / 255.0, f32(c.z) / 255.0, 1.0);
}
