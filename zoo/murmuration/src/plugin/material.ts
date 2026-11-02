import type { World } from "@dylanebert/shallot";
import {
    applyPbrLighting,
    materialLayout,
    materialType,
    pbrInputFromMaterial,
} from "@dylanebert/shallot/standard/rendering";
import * as d from "typegpu/data";
import * as std from "typegpu/std";
import { CONSTS } from "../sim/consts";
import { ENTITY_WORDS } from "../sim/layout";
import {
    BIRD_SCALE_S,
    BIRD_WING_CHORD_S,
    BIRD_WING_SPAN_S,
    BUG_CHORD_M,
    BUG_FLAP_AMPLITUDE_S,
    BUG_FLAP_RATE_S,
    BUG_LENGTH_M,
    BUG_SPAN_M,
    BUG_THICKNESS_S,
    FLAP_RATE_S,
    HARRIER_SCALE,
    HUNTER_SCALE,
} from "./motion";
import { UploadState } from "./upload";

// ABI word offsets (generated from NCSTATE.cpy through nz_layout_json) as shader constants.
const W_POS_X = ENTITY_WORDS.pos_x_um;
const W_POS_Y = ENTITY_WORDS.pos_y_um;
const W_POS_Z = ENTITY_WORDS.pos_z_um;
const W_VEL_X = ENTITY_WORDS.vel_x_mm_s;
const W_VEL_Y = ENTITY_WORDS.vel_y_mm_s;
const W_VEL_Z = ENTITY_WORDS.vel_z_mm_s;
const W_TYPE = ENTITY_WORDS.type_anim;
const W_FLAGS = ENTITY_WORDS.state_flags;
/** u32 words per 64-byte slot. */
const SLOT_WORDS = 16;
/** The speed (mm/s) at which the palette phase has advanced by 0.3. */
const V_MAX = CONSTS.V_MAX;
/** The per-species tables of `motion.ts` as scalars the vertex functions capture: index `0..3` by species. */
const [CRUISE_0, CRUISE_1, CRUISE_2, CRUISE_3] = CONSTS.V_CRUISE_S;
const [FLAP_0, FLAP_1, FLAP_2, FLAP_3] = FLAP_RATE_S;
const [SIZE_0, SIZE_1, SIZE_2, SIZE_3] = BIRD_SCALE_S;
const [WING_SPAN_0, WING_SPAN_1, WING_SPAN_2, WING_SPAN_3] = BIRD_WING_SPAN_S;
const [WING_CHORD_0, WING_CHORD_1, WING_CHORD_2, WING_CHORD_3] = BIRD_WING_CHORD_S;
const [BUG_FLAP_0, BUG_FLAP_1, BUG_FLAP_2, BUG_FLAP_3] = BUG_FLAP_RATE_S;
const [BUG_LENGTH_0, BUG_LENGTH_1, BUG_LENGTH_2, BUG_LENGTH_3] = BUG_LENGTH_M;
const [BUG_SPAN_0, BUG_SPAN_1, BUG_SPAN_2, BUG_SPAN_3] = BUG_SPAN_M;
const [BUG_CHORD_0, BUG_CHORD_1, BUG_CHORD_2, BUG_CHORD_3] = BUG_CHORD_M;
const [BUG_THICK_0, BUG_THICK_1, BUG_THICK_2, BUG_THICK_3] = BUG_THICKNESS_S;
const [BUG_AMP_0, BUG_AMP_1, BUG_AMP_2, BUG_AMP_3] = BUG_FLAP_AMPLITUDE_S;
/** Where a bug's wings attach along its body, as a fraction of the body length from the centre toward the nose. */
const BUG_WING_ATTACH = 0.12;
/** The roll of a banking bird is clamped to ±50°, in radians. */
const MAX_ROLL = 0.8726646;

const white = d.vec4f(1, 1, 1, 1);

/** The parameters of the slot-reading instance sets (zoo-design.md §8.2). */
export const SetParameters = d.struct({
    /** entity id of slot 0 */
    firstEid: d.u32,
    /** which half of the slot buffer is `curr` */
    currHalf: d.u32,
    /** interpolation between `prev` and `curr` */
    alpha: d.f32,
    slotCount: d.u32,
    /** presentation seconds: wing flap, palette drift */
    time: d.f32,
    /** the beat envelope `e^(−5 × fract(1.2 × time))`: the flock breathes in time with it */
    beat: d.f32,
    /** the sky clock's night level, `0 … 1`: the birds' glow and the fireflies' pulse */
    night: d.f32,
    /** the current blended palette: four gradient colours (linear RGB) */
    c0: d.vec4f,
    c1: d.vec4f,
    c2: d.vec4f,
    c3: d.vec4f,
    /** the blend's darkest colour (predators) */
    dark: d.vec4f,
});

/** Every field of a set's material row (a row needs them all). */
export const SET_DEFAULTS = {
    firstEid: 0,
    currHalf: 0,
    alpha: 0,
    slotCount: 1,
    time: 0,
    beat: 0,
    night: 0,
    c0: white,
    c1: white,
    c2: white,
    c3: white,
    dark: white,
};

const surface = materialLayout(SetParameters, {
    slots: { type: "storage", element: d.u32, visibility: ["vertex"] },
});

/**
 * One slot interpolated between `prev` and `curr`, positions in metres and velocities in mm/s, in render coordinates;
 * `acc` is the acceleration between the two tables in m/s², zero for a slot with no live `prev`.
 */
const Pose = d.struct({
    pos: d.vec3f,
    vel: d.vec3f,
    acc: d.vec3f,
    kind: d.u32,
    anim: d.u32,
    hit: d.u32,
    alive: d.u32,
});

/**
 * Read slot `slot` from both halves of the slot buffer. A dead `prev` slot is not interpolated from (a fresh spawn does not
 * slide in from the slot's old position): the position and velocity are `curr`'s. Otherwise the position runs along the
 * cubic Hermite curve from `prev` to `curr` with the two velocities as tangents (`m = v × 5e-5` metres per tick), so a 20 Hz
 * path reads as one continuous arc, and the velocity is `mix(v_0, v_1, α)`. Simulation `(x, y, z)` in micrometres becomes
 * render `(x, z, -y)` in metres.
 * @spec NC-ZOO-VIEW-005
 */
function readPose(slot: number, currHalf: number, alpha: number, slotCount: number) {
    "use gpu";
    const slots = surface.$.slots;
    const stride = slotCount * SLOT_WORDS;
    const cb = currHalf * stride + slot * SLOT_WORDS;
    const pb = (1 - currHalf) * stride + slot * SLOT_WORDS;

    const flags = slots[cb + W_FLAGS]!;
    const alive = slot < slotCount && (flags & 1) === 1;
    const prevAlive = (slots[pb + W_FLAGS]! & 1) === 1;
    const a = std.select(d.f32(1), alpha, prevAlive);

    const cp = std.mul(
        d.vec3f(
            d.f32(d.i32(slots[cb + W_POS_X]!)),
            d.f32(d.i32(slots[cb + W_POS_Z]!)),
            -d.f32(d.i32(slots[cb + W_POS_Y]!)),
        ),
        0.000001,
    );
    const op = std.mul(
        d.vec3f(
            d.f32(d.i32(slots[pb + W_POS_X]!)),
            d.f32(d.i32(slots[pb + W_POS_Z]!)),
            -d.f32(d.i32(slots[pb + W_POS_Y]!)),
        ),
        0.000001,
    );
    const cv = d.vec3f(
        d.f32(d.i32(slots[cb + W_VEL_X]!)),
        d.f32(d.i32(slots[cb + W_VEL_Z]!)),
        -d.f32(d.i32(slots[cb + W_VEL_Y]!)),
    );
    const ov = d.vec3f(
        d.f32(d.i32(slots[pb + W_VEL_X]!)),
        d.f32(d.i32(slots[pb + W_VEL_Z]!)),
        -d.f32(d.i32(slots[pb + W_VEL_Y]!)),
    );
    // cubic Hermite basis; at a = 1 (a fresh spawn) it is exactly curr
    const a2 = a * a;
    const a3 = a2 * a;
    const h00 = 2 * a3 - 3 * a2 + 1;
    const h10 = (a3 - 2 * a2 + a) * 0.00005;
    const h01 = -2 * a3 + 3 * a2;
    const h11 = (a3 - a2) * 0.00005;
    const pos = std.add(std.add(std.mul(op, h00), std.mul(ov, h10)), std.add(std.mul(cp, h01), std.mul(cv, h11)));
    const type = slots[cb + W_TYPE]!;
    return Pose({
        pos,
        vel: std.mix(ov, cv, a),
        acc: std.select(d.vec3f(0, 0, 0), std.mul(std.sub(cv, ov), 0.02), prevAlive),
        kind: type & 65535,
        anim: type >>> 16,
        hit: (flags >>> 2) & 1,
        alive: std.select(d.u32(0), d.u32(1), alive),
    });
}

/** Four-way pick of a scalar by a float index `0..3` (the entries convert to `f32` explicitly: a table of whole numbers is not `i32`). */
function pick4f(i: number, a: number, b: number, c: number, e: number) {
    "use gpu";
    return std.select(std.select(std.select(d.f32(e), d.f32(c), i < 2.5), d.f32(b), i < 1.5), d.f32(a), i < 0.5);
}

/** Four-way pick by a float index `0..3`. */
function pick4(i: number, a: d.v3f, b: d.v3f, c: d.v3f, e: d.v3f) {
    "use gpu";
    return std.select(std.select(std.select(e, c, i < 2.5), b, i < 1.5), a, i < 0.5);
}

/** The cyclic gradient through four colours at `phase` (only its fractional part matters), smoothly interpolated. */
function gradient(phase: number, c0: d.v3f, c1: d.v3f, c2: d.v3f, c3: d.v3f) {
    "use gpu";
    const t = std.fract(phase) * 4;
    const i = std.floor(t);
    const f = t - i;
    const s = f * f * (3 - 2 * f);
    const j = std.select(i + 1, d.f32(0), i > 2.5);
    return std.mix(pick4(i, c0, c1, c2, c3), pick4(j, c0, c1, c2, c3), s);
}

/** Sun-lit PBR shading of a per-instance colour with a faint emissive term; double-sided surfaces light their back. */
function shade(ctx: { world: d.v3f; worldNormal: d.v3f; frontFacing: boolean; tint: d.v3f; emit: d.v3f }) {
    "use gpu";
    const input = pbrInputFromMaterial(ctx);
    input.baseColor = d.vec4f(ctx.tint, 1);
    input.perceptualRoughness = 0.7;
    input.emissive = d.vec3f(ctx.emit);
    input.worldNormal = std.select(std.mul(ctx.worldNormal, -1), ctx.worldNormal, ctx.frontFacing);
    return applyPbrLighting(input);
}

const varyings = { tint: d.vec3f, emit: d.vec3f };
/** Both slot-reading sets bind the one slot buffer. */
const bindings = (world: World) => ({ slots: world.resource(UploadState).slots! });

/**
 * Birds (zoo-design.md §8.2): slot `eid - first_eid` of the slot buffer, drawn when it is an alive `BOID` or `PREDATOR`. The
 * paper bird heads along the interpolated three-dimensional velocity, banks into a turn by `atan(a_lat / 9.81)` (clamped to
 * ±50°) and flaps its wing tips at its species' rate with a per-slot phase, the amplitude rising with speed. The species sets
 * the size (starling 1, swift 0.8, finch 0.7, gull 1.5) and the wings (a swift's long and narrow, a gull's wide); a hunter is
 * the same mesh at scale 3 in the palette's darkest colour, a harrier at scale 2.5 in that colour mixed half with grey; a
 * `HIT_FLASH` bird is white. Others collapse to a degenerate triangle.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-017, NC-ZOO-VIEW-018
 */
export const BirdMaterial = materialType({
    name: "MurmurationBirds",
    layout: surface,
    defaults: SET_DEFAULTS,
    varyings,
    depthPass: { shadows: true },
    bindings,
    vertex: (input) => {
        "use gpu";
        const p = input.parameters;
        const slot = input.eid - p.firstEid;
        const pose = readPose(slot, p.currHalf, p.alpha, p.slotCount);
        const isBoid = pose.kind === 0;
        const isPredator = pose.kind === 1;
        const isHarrier = isPredator && (pose.anim & 3) === 1;
        const draws = pose.alive === 1 && (isBoid || isPredator);
        const species = d.f32(pose.anim & 3);

        // the frame: nose along the velocity, wings along the bird's right (heading × up), rolled into the turn
        const speed = std.length(pose.vel);
        const fwd = std.select(d.vec3f(1, 0, 0), std.normalize(pose.vel), speed > 1);
        const side = std.cross(fwd, d.vec3f(0, 1, 0));
        const sideLength = std.length(side);
        const zLevel = std.select(d.vec3f(0, 0, 1), std.mul(side, 1 / std.max(sideLength, 0.0001)), sideLength > 0.001);
        const yLevel = std.cross(zLevel, fwd);
        const lateral = std.dot(pose.acc, zLevel); // m/s², perpendicular to the heading in the horizontal plane
        const roll = std.select(d.f32(0), std.clamp(std.atan(lateral / 9.81), -MAX_ROLL, MAX_ROLL), sideLength > 0.05);
        const yAxis = std.add(std.mul(yLevel, std.cos(roll)), std.mul(zLevel, std.sin(roll)));
        const zAxis = std.sub(std.mul(zLevel, std.cos(roll)), std.mul(yLevel, std.sin(roll)));

        const h01 = std.fract(d.f32(slot) * 0.618033988749895);
        // flap phase: ω[species] × time + 2π × hash01(slot) (motion.ts); never a speed-dependent rate times time
        const flap = std.sin(pick4f(species, FLAP_0, FLAP_1, FLAP_2, FLAP_3) * p.time + h01 * 6.2831853);
        const cruise = pick4f(species, CRUISE_0, CRUISE_1, CRUISE_2, CRUISE_3);
        const flapAmplitude = 0.17 * (0.55 + 0.45 * std.min(speed / cruise, d.f32(1)));

        // the wing part (u = 1) takes its species' proportions: a boid's chord and span; a predator's wings are the mesh as drawn
        const wing = input.uv.x > 0.5;
        const chord = std.select(d.f32(1), pick4f(species, WING_CHORD_0, WING_CHORD_1, WING_CHORD_2, WING_CHORD_3), isBoid);
        const span = std.select(d.f32(1), pick4f(species, WING_SPAN_0, WING_SPAN_1, WING_SPAN_2, WING_SPAN_3), isBoid);
        const lp = input.localPos;
        const along = std.select(lp.x, lp.x * chord, wing);
        const across = std.select(lp.z, lp.z * span, wing);
        const lift = std.select(d.f32(0), flap * flapAmplitude * input.uv.y * span, wing);
        const size = std.select(
            pick4f(species, SIZE_0, SIZE_1, SIZE_2, SIZE_3),
            std.select(d.f32(HUNTER_SCALE), d.f32(HARRIER_SCALE), isHarrier),
            isPredator,
        );
        const offset = std.mul(
            std.add(std.add(std.mul(fwd, along), std.mul(yAxis, lp.y + lift)), std.mul(zAxis, across)),
            size,
        );
        const position = std.add(pose.pos, offset);
        const ln = input.localNormal;
        const normal = std.normalize(
            std.add(std.add(std.mul(fwd, ln.x), std.mul(yAxis, ln.y)), std.mul(zAxis, ln.z)),
        );

        // colour: hash01 + 0.3 × speed / V_MAX + time / 90 + species / 4 + 0.015 × beat along the palette's cyclic gradient
        const phase = h01 + (0.3 * speed) / V_MAX + p.time / 90 + species / 4 + 0.015 * p.beat;
        const flock = gradient(phase, p.c0.xyz, p.c1.xyz, p.c2.xyz, p.c3.xyz);
        const predator = std.select(p.dark.xyz, std.mix(p.dark.xyz, d.vec3f(0.5), 0.5), isHarrier);
        const base = std.select(flock, predator, isPredator);
        const shadeOfPart = std.select(d.f32(0.9), d.f32(1.08), wing) * (0.92 + 0.16 * input.uv.y);
        const tint = std.select(std.mul(base, shadeOfPart), d.vec3f(1, 1, 1), pose.hit === 1);
        // the glow grows at night, and the flock breathes in time with the beat
        const glow = 0.3 * (1 + 0.6 * p.night) * (1 + 0.06 * p.beat);
        const emit = std.mul(tint, std.select(glow, d.f32(0.9), pose.hit === 1));
        return {
            world: d.vec4f(std.select(d.vec3f(0, -1000, 0), position, draws), 1),
            worldNormal: normal,
            tint,
            emit,
        };
    },
    fragment: (ctx) => {
        "use gpu";
        return shade(ctx);
    },
});

/** The butterfly wing colours (linear RGB) by `floor(4 × hash01)`: orange, blue, white and yellow. */
function butterflyWing(h: number) {
    "use gpu";
    return pick4(
        std.floor(h * 4),
        d.vec3f(1.0, 0.3, 0.02),
        d.vec3f(0.06, 0.22, 0.95),
        d.vec3f(0.9, 0.9, 0.84),
        d.vec3f(1.0, 0.72, 0.04),
    );
}

/**
 * Bugs (zoo-design.md §8.2): slot `eid - first_eid` of the slot buffer, drawn when it is an alive `BUG`. A paper bug is a short
 * body and two wings, heading along its velocity and not banking, flapping at its species' rate with a per-slot phase: a
 * butterfly's wide wings (about 0.3 m across) flap deep, a dragonfly's long narrow ones (0.35 m long) fast and shallow, a
 * firefly (0.12 m) pulses a warm yellow-green glow at night, a bee (0.12 m) is banded yellow and black. Colours come from a
 * fixed bug palette by species and `hash01(slot)`; a dragonfly's blue-green shifts with the viewing angle. No shadow pass.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-017, NC-ZOO-VIEW-018
 */
export const BugMaterial = materialType({
    name: "MurmurationBugs",
    layout: surface,
    defaults: SET_DEFAULTS,
    varyings: { tint: d.vec3f, emit: d.vec3f, irid: d.f32 },
    depthPass: { shadows: false },
    bindings,
    vertex: (input) => {
        "use gpu";
        const p = input.parameters;
        const slot = input.eid - p.firstEid;
        const pose = readPose(slot, p.currHalf, p.alpha, p.slotCount);
        const draws = pose.alive === 1 && pose.kind === 2;
        const species = d.f32(pose.anim & 3);

        const speed = std.length(pose.vel);
        const fwd = std.select(d.vec3f(1, 0, 0), std.normalize(pose.vel), speed > 1);
        const side = std.cross(fwd, d.vec3f(0, 1, 0));
        const sideLength = std.length(side);
        const zAxis = std.select(d.vec3f(0, 0, 1), std.mul(side, 1 / std.max(sideLength, 0.0001)), sideLength > 0.001);
        const yAxis = std.cross(zAxis, fwd);

        const h01 = std.fract(d.f32(slot) * 0.618033988749895);
        const flap = std.sin(pick4f(species, BUG_FLAP_0, BUG_FLAP_1, BUG_FLAP_2, BUG_FLAP_3) * p.time + h01 * 6.2831853);
        const length = pick4f(species, BUG_LENGTH_0, BUG_LENGTH_1, BUG_LENGTH_2, BUG_LENGTH_3);
        const thick = pick4f(species, BUG_THICK_0, BUG_THICK_1, BUG_THICK_2, BUG_THICK_3);
        const halfSpan = 0.5 * pick4f(species, BUG_SPAN_0, BUG_SPAN_1, BUG_SPAN_2, BUG_SPAN_3);
        const chord = pick4f(species, BUG_CHORD_0, BUG_CHORD_1, BUG_CHORD_2, BUG_CHORD_3);
        const amplitude = pick4f(species, BUG_AMP_0, BUG_AMP_1, BUG_AMP_2, BUG_AMP_3);

        // the mesh is a unit-length body and wings in chord and half-span units: scale each part to the species
        const lp = input.localPos;
        const wing = input.uv.x > 0.5;
        const body = d.vec3f(lp.x * length, lp.y * length * thick, lp.z * length * thick);
        const wingLocal = d.vec3f(
            BUG_WING_ATTACH * length + lp.x * chord,
            lp.y * halfSpan + flap * amplitude * halfSpan * input.uv.y,
            lp.z * halfSpan,
        );
        const local = std.select(body, wingLocal, wing);
        const position = std.add(
            pose.pos,
            std.add(std.add(std.mul(fwd, local.x), std.mul(yAxis, local.y)), std.mul(zAxis, local.z)),
        );
        const ln = input.localNormal;
        const normal = std.normalize(
            std.add(std.add(std.mul(fwd, ln.x), std.mul(yAxis, ln.y)), std.mul(zAxis, ln.z)),
        );

        // the bug palette: a butterfly's wings by hash (orange, blue, white, yellow), a dragonfly's blue-green, a firefly's pale
        // body, a bee's yellow with black bands by the body tag (tail and head black)
        const band = std.abs(input.uv.y - 0.5) > 0.25;
        const bodyColour = pick4(
            species,
            d.vec3f(0.07, 0.035, 0.02),
            d.vec3f(0.04, 0.5, 0.42),
            d.vec3f(0.78, 0.82, 0.45),
            std.select(d.vec3f(0.95, 0.6, 0.02), d.vec3f(0.02, 0.02, 0.02), band),
        );
        const wingColour = pick4(
            species,
            butterflyWing(h01),
            d.vec3f(0.55, 0.85, 0.92),
            d.vec3f(0.86, 0.86, 0.66),
            d.vec3f(0.82, 0.86, 0.9),
        );
        const base = std.select(bodyColour, wingColour, wing);
        const shadeOfPart = std.select(d.f32(0.92), d.f32(1.06), wing) * (0.9 + 0.2 * input.uv.y);
        const tint = std.mul(base, shadeOfPart);

        // a firefly's glow: night × (0.5 + 0.5 × sin(1.5 × time + 2π × hash01(slot)))^4 in a warm yellow-green, brightest at the tail
        const swing = 0.5 + 0.5 * std.sin(1.5 * p.time + h01 * 6.2831853);
        const pulse = p.night * swing * swing * swing * swing;
        const isFirefly = species > 1.5 && species < 2.5;
        const glow = std.select(d.f32(0), pulse * std.select(d.f32(0.12), 1.2 - 0.6 * input.uv.y, wing === false), isFirefly);
        const emit = std.add(std.mul(tint, 0.1), std.mul(d.vec3f(0.55, 1.0, 0.16), glow * 6));
        return {
            world: d.vec4f(std.select(d.vec3f(0, -1000, 0), position, draws), 1),
            worldNormal: normal,
            tint,
            emit,
            irid: std.select(d.f32(0), d.f32(1), species > 0.5 && species < 1.5),
        };
    },
    fragment: (ctx) => {
        "use gpu";
        const input = pbrInputFromMaterial(ctx);
        // a dragonfly's blue-green shifts toward blue-violet as the surface turns edge-on to the eye
        const edge = 1 - std.abs(std.dot(ctx.worldNormal, input.view));
        const luma = std.dot(ctx.tint, d.vec3f(0.2126, 0.7152, 0.0722));
        const shifted = std.mul(d.vec3f(0.3, 0.16, 1.0), luma * 1.6 + 0.04);
        input.baseColor = d.vec4f(std.mix(ctx.tint, shifted, ctx.irid * edge * 0.9), 1);
        input.perceptualRoughness = 0.55;
        input.emissive = d.vec3f(ctx.emit);
        input.worldNormal = std.select(std.mul(ctx.worldNormal, -1), ctx.worldNormal, ctx.frontFacing);
        return applyPbrLighting(input);
    },
});

const SCALE_0 = 0.82;
const SCALE_1 = 1.0;
const SCALE_2 = 1.14;
const SCALE_3 = 0.92;

/**
 * Trees: an alive `TREE` slot of the static region. The mesh is centred on the canopy centre (the slot's position);
 * `anim_state mod 4` selects the species, which sets the canopy scale and one of four greens. Trunks are brown.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-018
 */
export const TreeMaterial = materialType({
    name: "MurmurationTrees",
    layout: surface,
    defaults: SET_DEFAULTS,
    varyings,
    depthPass: { shadows: true },
    bindings,
    vertex: (input) => {
        "use gpu";
        const p = input.parameters;
        const slot = input.eid - p.firstEid;
        const pose = readPose(slot, p.currHalf, p.alpha, p.slotCount);
        const draws = pose.alive === 1 && pose.kind === 3;
        const species = d.f32(pose.anim & 3);
        const scale = pick4(species, d.vec3f(SCALE_0), d.vec3f(SCALE_1), d.vec3f(SCALE_2), d.vec3f(SCALE_3)).x;
        const canopy = input.uv.x > 0.5;
        const lp = input.localPos;
        const local = std.select(lp, std.mul(lp, scale), canopy);
        const position = std.add(pose.pos, local);

        const green = pick4(
            species,
            d.vec3f(0.07, 0.34, 0.14),
            d.vec3f(0.14, 0.58, 0.18),
            d.vec3f(0.5, 0.72, 0.1),
            d.vec3f(0.08, 0.5, 0.42),
        );
        const bark = d.vec3f(0.2, 0.11, 0.05);
        const tint = std.mul(std.select(bark, green, canopy), input.uv.y);
        return {
            world: d.vec4f(std.select(d.vec3f(0, -1000, 0), position, draws), 1),
            worldNormal: input.localNormal,
            tint,
            emit: std.mul(tint, 0.08),
        };
    },
    fragment: (ctx) => {
        "use gpu";
        return shade(ctx);
    },
});

/**
 * The park's flowers and grass: thousands of static entities sharing two rows, whose vertex function sways the petals
 * and blade tips (`u = 1`) by `sin(time × 1.3 + hash) × 3 cm`, weighted by the vertex's tip weight; the hash and the
 * colour come from the entity id. A flower row (`grass = 0`) colours petals pink, white, yellow, violet or sky blue on a
 * green stem; the grass row (`grass = 1`) colours blades in greens about the base grass colour, lighter toward the tip.
 * Nothing is written per frame but `time`.
 * @spec NC-ZOO-VIEW-019
 */
export const FlowerMaterial = materialType({
    name: "MurmurationFlowers",
    layout: materialLayout(d.struct({ time: d.f32, grass: d.f32 }), {}),
    defaults: { time: 0, grass: 0 },
    varyings: { tint: d.vec3f },
    vertex: (input) => {
        "use gpu";
        const unit = std.fract(std.sin(d.f32(input.eid) * 12.9898) * 43758.5453);
        const hash = unit * 6.2831853;
        const petal = input.uv.x > 0.5;
        const sway = std.sin(input.parameters.time * 1.3 + hash) * 0.03 * input.uv.y;
        const sway2 = std.sin(input.parameters.time * 1.1 + hash * 1.7) * 0.02 * input.uv.y;
        const moved = std.add(input.world.xyz, d.vec3f(sway, 0, sway2));
        const world = std.select(input.world.xyz, moved, petal);
        const kind = std.floor(unit * 5);
        const bloom = pick4(
            std.min(kind, d.f32(3)),
            d.vec3f(0.9, 0.1, 0.28),
            d.vec3f(0.85, 0.85, 0.8),
            d.vec3f(0.95, 0.62, 0.02),
            d.vec3f(0.3, 0.08, 0.75),
        );
        const flower = std.select(bloom, d.vec3f(0.08, 0.28, 0.9), kind > 3.5);
        const stem = std.select(d.vec3f(0.08, 0.3, 0.06), flower, petal);
        // grass: a green that varies from tuft to tuft around the base grass colour (linear 0.021, 0.231, 0.038), lighter at the tip
        const green = std.mul(std.mix(d.vec3f(0.014, 0.15, 0.025), d.vec3f(0.04, 0.34, 0.05), unit), 0.7 + 0.8 * input.uv.y);
        const tint = std.select(stem, green, input.parameters.grass > 0.5);
        return { world: d.vec4f(world, 1), worldNormal: input.worldNormal, tint };
    },
    fragment: (ctx) => {
        "use gpu";
        const input = pbrInputFromMaterial(ctx);
        input.baseColor = d.vec4f(ctx.tint, 1);
        input.perceptualRoughness = 0.8;
        input.emissive = std.mul(ctx.tint, 0.12);
        input.worldNormal = std.select(std.mul(ctx.worldNormal, -1), ctx.worldNormal, ctx.frontFacing);
        return applyPbrLighting(input);
    },
});
