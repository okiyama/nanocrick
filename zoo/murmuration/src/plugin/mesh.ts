import { type World, Meshes } from "@dylanebert/shallot";

type V3 = readonly [number, number, number];

const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/**
 * A small flat-shaded tetrahedron, 1 m long, its tip on +x (boids and predators face along it; the
 * material stretches it into a pillar for beacons). Faces are wound counter-clockwise outward.
 */
export function tetrahedron(): { vertices: Float32Array; indices: Uint32Array } {
    const tip: V3 = [0.5, 0, 0];
    const a: V3 = [-0.5, 0.26, 0];
    const b: V3 = [-0.5, -0.15, 0.22];
    const c: V3 = [-0.5, -0.15, -0.22];
    const centroid: V3 = [(tip[0] + a[0] + b[0] + c[0]) / 4, (tip[1] + a[1] + b[1] + c[1]) / 4, 0];
    const faces: [V3, V3, V3][] = [
        [tip, a, b],
        [tip, b, c],
        [tip, c, a],
        [a, c, b],
    ];
    const vertices = new Float32Array(faces.length * 3 * 8);
    const indices = new Uint32Array(faces.length * 3);
    faces.forEach((face, f) => {
        let [p, q, r] = face;
        let n = cross(sub(q, p), sub(r, p));
        if (dot(n, sub(p, centroid)) < 0) {
            [q, r] = [r, q];
            n = cross(sub(q, p), sub(r, p));
        }
        const len = Math.hypot(...n) || 1;
        [p, q, r].forEach((v, i) => {
            const o = (f * 3 + i) * 8;
            vertices.set([v[0], v[1], v[2], i === 1 ? 1 : 0, n[0] / len, n[1] / len, n[2] / len, i === 2 ? 1 : 0], o);
            indices[f * 3 + i] = f * 3 + i;
        });
    });
    return { vertices, indices };
}

/** Register the boid mesh and return its handle. */
export function addBoidMesh(world: World) {
    return world.resource(Meshes).add({ name: "murmuration-boid", ...tetrahedron() });
}
