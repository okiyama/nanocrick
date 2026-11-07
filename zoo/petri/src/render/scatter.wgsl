// The DELTA scatter (petri-design §6.2): invocation k < count copies the sixteen words of delta
// entry k (word 0 the slot index, words 1..17 the slot's 64 bytes) to mirror words
// index × 16 .. index × 16 + 16. Indices within a frame are distinct, so invocations never race.

struct Chunk {
    count: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
};

@group(0) @binding(0) var<storage, read_write> mirror: array<u32>;
@group(0) @binding(1) var<storage, read> delta: array<u32>;
@group(0) @binding(2) var<uniform> chunk: Chunk;

@compute @workgroup_size(64)
fn scatter(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= chunk.count) {
        return;
    }
    let src = k * 17u;
    let dst = delta[src] * 16u;
    for (var w = 0u; w < 16u; w = w + 1u) {
        mirror[dst + w] = delta[src + 1u + w];
    }
}
