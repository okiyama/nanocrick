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
/** The speed (mm/s) at which the palette phase has advanced by 0.6. */
const V_MAX = CONSTS.V_MAX;

const white = d.vec4f(1, 1, 1, 1);

/** The parameters of the three slot-reading instance sets (zoo-design.md §8.2). */
export const SetParameters = d.struct({
    /** entity id of slot 0 */
    firstEid: d.u32,
    /** which half of the slot buffer is `curr` */
    currHalf: d.u32,
    /** interpolation between `prev` and `curr` */
    alpha: d.f32,
    slotCount: d.u32,
    /** presentation seconds: wing flap, marker pulse, palette drift */
    time: d.f32,
    /** the current blended palette: four gradient colours (linear RGB) */
    c0: d.vec4f,
    c1: d.vec4f,
    c2: d.vec4f,
    c3: d.vec4f,
    /** the blend's darkest colour (predators) and brightest (markers) */
    dark: d.vec4f,
    bright: d.vec4f,
});

/** Every field of a set's material row (a row needs them all). */
export const SET_DEFAULTS = {
    firstEid: 0,
    currHalf: 0,
    alpha: 0,
    slotCount: 1,
    time: 0,
    c0: white,
    c1: white,
    c2: white,
    c3: white,
    dark: white,
    bright: white,
};

const surface = materialLayout(SetParameters, {
    slots: { type: "storage", element: d.u32, visibility: ["vertex"] },
});

/** One slot interpolated between `prev` and `curr`, positions in metres and velocities in mm/s, in render coordinates. */
const Pose = d.struct({
    pos: d.vec3f,
    vel: d.vec3f,
    kind: d.u32,
    anim: d.u32,
    hit: d.u32,
    alive: d.u32,
});

/**
 * Read slot `slot` from both halves of the slot buffer: a dead `prev` slot is not interpolated from (a fresh spawn
 * does not slide in from the slot's old position), otherwise `mix(prev, curr, alpha)`. Simulation `(x, y, z)` in
 * micrometres becomes render `(x, z, -y)` in metres.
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
    const type = slots[cb + W_TYPE]!;
    return Pose({
        pos: std.mix(op, cp, a),
        vel: std.mix(ov, cv, a),
        kind: type & 65535,
        anim: type >>> 16,
        hit: (flags >>> 2) & 1,
        alive: std.select(d.u32(0), d.u32(1), alive),
    });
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
/** All three slot-reading sets bind the one slot buffer. */
const bindings = (world: World) => ({ slots: world.resource(UploadState).slots! });

/**
 * Birds (zoo-design.md §8.2): slot `eid - first_eid` of the slot buffer, drawn when it is an alive `BOID` or
 * `PREDATOR`. The paper bird heads along the interpolated three-dimensional velocity and flaps its wing tips at a
 * rate tied to speed; a predator is the same mesh at scale 3, in the palette's darkest colour; a `HIT_FLASH` bird is
 * white. Others collapse to a degenerate triangle.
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
        const isPredator = pose.kind === 1;
        const draws = pose.alive === 1 && (pose.kind === 0 || pose.kind === 1);

        const speed = std.length(pose.vel);
        const fwd = std.select(d.vec3f(1, 0, 0), std.normalize(pose.vel), speed > 1);
        const side = std.cross(fwd, d.vec3f(0, 1, 0));
        const sideLength = std.length(side);
        const zAxis = std.select(d.vec3f(0, 0, 1), std.mul(side, 1 / std.max(sideLength, 0.0001)), sideLength > 0.001);
        const yAxis = std.cross(zAxis, fwd);

        const h01 = std.fract(d.f32(slot) * 0.618033988749895);
        const flap = std.sin(p.time * (6 + speed / 500) + h01 * 6.2831853);
        const lp = input.localPos;
        const lift = flap * 0.17 * input.uv.y;
        const size = std.select(d.f32(1), d.f32(3), isPredator);
        const offset = std.mul(
            std.add(
                std.add(std.mul(fwd, lp.x), std.mul(yAxis, lp.y + lift)),
                std.mul(zAxis, lp.z),
            ),
            size,
        );
        const position = std.add(pose.pos, offset);
        const ln = input.localNormal;
        const normal = std.normalize(
            std.add(std.add(std.mul(fwd, ln.x), std.mul(yAxis, ln.y)), std.mul(zAxis, ln.z)),
        );

        const phase = h01 + (0.6 * speed) / V_MAX + p.time / 90;
        const flock = gradient(phase, p.c0.xyz, p.c1.xyz, p.c2.xyz, p.c3.xyz);
        const base = std.select(flock, p.dark.xyz, isPredator);
        const shadeOfPart = std.select(d.f32(0.9), d.f32(1.08), input.uv.x > 0.5) * (0.92 + 0.16 * input.uv.y);
        const tint = std.select(std.mul(base, shadeOfPart), d.vec3f(1, 1, 1), pose.hit === 1);
        const emit = std.mul(tint, std.select(d.f32(0.45), d.f32(0.9), pose.hit === 1));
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
 * Markers: an alive `BEACON` slot of the static region, a slim pillar standing on the slot's position, in the
 * palette's brightest colour, its gem pulsing.
 * @spec NC-ZOO-VIEW-005, NC-ZOO-VIEW-017, NC-ZOO-VIEW-018
 */
export const MarkerMaterial = materialType({
    name: "MurmurationMarkers",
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
        const draws = pose.alive === 1 && pose.kind === 2;
        const position = std.add(pose.pos, input.localPos);
        const gem = input.uv.x > 0.5;
        const pulse = 0.85 + 0.35 * std.sin(p.time * 3 + d.f32(slot) * 0.7);
        const tint = std.mul(p.bright.xyz, input.uv.y);
        const glow = std.select(d.f32(0.3), pulse * 1.1, gem);
        return {
            world: d.vec4f(std.select(d.vec3f(0, -1000, 0), position, draws), 1),
            worldNormal: input.localNormal,
            tint,
            emit: std.mul(tint, glow),
        };
    },
    fragment: (ctx) => {
        "use gpu";
        return shade(ctx);
    },
});

/**
 * The park's flowers: thousands of static entities sharing one row, whose vertex function sways the petals
 * (`u = 1`) by `sin(time × 1.3 + hash) × 3 cm`, weighted by the vertex's tip weight; the hash and the colour
 * (pink, white, yellow, violet, sky blue) come from the entity id. Nothing is written per frame but `time`.
 * @spec NC-ZOO-VIEW-019
 */
export const FlowerMaterial = materialType({
    name: "MurmurationFlowers",
    layout: materialLayout(d.struct({ time: d.f32 }), {}),
    defaults: { time: 0 },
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
        const tint = std.select(d.vec3f(0.08, 0.3, 0.06), flower, petal);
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
