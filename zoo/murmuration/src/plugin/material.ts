import { materialLayout, materialType } from "@dylanebert/shallot/standard/rendering";
import * as d from "typegpu/data";
import * as std from "typegpu/std";
import { ENTITY_WORDS } from "../sim/layout";
import { UploadState } from "./upload";

// ABI word offsets (generated from NCSTATE.cpy through nz_layout_json) as shader constants.
const W_POS_X = ENTITY_WORDS.pos_x_um;
const W_POS_Y = ENTITY_WORDS.pos_y_um;
const W_VEL_X = ENTITY_WORDS.vel_x_mm_s;
const W_VEL_Y = ENTITY_WORDS.vel_y_mm_s;
const W_TYPE = ENTITY_WORDS.type_anim;
const W_FLAGS = ENTITY_WORDS.state_flags;
/** u32 words per 64-byte slot. */
const SLOT_WORDS = 16;

const surface = materialLayout(
    d.struct({
        /** entity id of slot 0 */
        firstEid: d.u32,
        /** which half of the slot buffer is `curr` */
        currHalf: d.u32,
        /** interpolation between `prev` and `curr` */
        alpha: d.f32,
        slotCount: d.u32,
        /** seconds, for the beacon pulse */
        time: d.f32,
    }),
    { slots: { type: "storage", element: d.u32, visibility: ["vertex"] } },
);

/**
 * The exhibit's material (zoo-design.md §8.2): the vertex function reads slot `eid - firstEid` from both
 * halves of the slot buffer, collapses dead instances, interpolates `prev`/`curr` position in meters,
 * faces along the interpolated velocity and picks the look from `entity_type` and `HIT_FLASH`.
 * @spec NC-ZOO-VIEW-005
 */
export const ExhibitMaterial = materialType({
    name: "MurmurationBoids",
    layout: surface,
    defaults: { firstEid: 0, currHalf: 0, alpha: 0, slotCount: 1, time: 0 },
    varyings: { tint: d.vec3f },
    depthPass: { shadows: true },
    bindings: (world) => ({ slots: world.resource(UploadState).slots! }),
    vertex: (input) => {
        "use gpu";
        const p = input.parameters;
        const slot = input.eid - p.firstEid;
        const stride = p.slotCount * SLOT_WORDS;
        const cb = p.currHalf * stride + slot * SLOT_WORDS;
        const pb = (1 - p.currHalf) * stride + slot * SLOT_WORDS;
        const slots = surface.$.slots;

        const flags = slots[cb + W_FLAGS]!;
        const alive = slot < p.slotCount && (flags & 1) === 1;
        const prevAlive = (slots[pb + W_FLAGS]! & 1) === 1;
        // a fresh spawn does not slide in from the slot's old position
        const a = std.select(d.f32(0), p.alpha, prevAlive);

        const cx = d.f32(d.i32(slots[cb + W_POS_X]!)) * 0.000001;
        const cy = d.f32(d.i32(slots[cb + W_POS_Y]!)) * 0.000001;
        const ox = d.f32(d.i32(slots[pb + W_POS_X]!)) * 0.000001;
        const oy = d.f32(d.i32(slots[pb + W_POS_Y]!)) * 0.000001;
        const x = ox + (cx - ox) * a;
        const y = oy + (cy - oy) * a;

        const cvx = d.f32(d.i32(slots[cb + W_VEL_X]!));
        const cvy = d.f32(d.i32(slots[cb + W_VEL_Y]!));
        const ovx = d.f32(d.i32(slots[pb + W_VEL_X]!));
        const ovy = d.f32(d.i32(slots[pb + W_VEL_Y]!));
        const vx = ovx + (cvx - ovx) * a;
        const vy = ovy + (cvy - ovy) * a;
        const speed = std.sqrt(vx * vx + vy * vy);
        const heading = std.select(d.f32(0), std.atan2(vy, vx), speed > 1);
        const c = std.cos(heading);
        const s = std.sin(heading);

        const type = slots[cb + W_TYPE]! & 65535;
        const isPredator = type === 1;
        const isBeacon = type === 2;
        const hit = ((flags >>> 2) & 1) === 1;
        const h01 = std.fract(std.sin(d.f32(slot) * 12.9898) * 43758.5453);

        const boidHeight = 1.2 + 0.4 * std.min(speed / 3000, 1) + 0.3 * h01;
        const height = std.select(std.select(boidHeight, d.f32(0.6), isPredator), d.f32(0), isBeacon);
        const scale = std.select(d.f32(0.9), d.f32(2.4), isPredator);

        const lp = input.localPos;
        const ln = input.localNormal;
        // boids and predators: rotate about +y so local +x follows the heading (sim y is world z)
        const body = d.vec3f(lp.x * c - lp.z * s, lp.y, lp.x * s + lp.z * c);
        // beacons: local +x becomes a 3 m pillar rising from the ground
        const pillar = d.vec3f(lp.z * 2, (lp.x + 0.5) * 3, lp.y * 2);
        const offset = std.select(std.mul(body, scale), pillar, isBeacon);
        const position = std.add(d.vec3f(x, height, y), offset);

        const bodyN = d.vec3f(ln.x * c - ln.z * s, ln.y, ln.x * s + ln.z * c);
        const pillarN = d.vec3f(ln.z, ln.x, ln.y);
        const normal = std.normalize(std.select(bodyN, pillarN, isBeacon));

        const fast = std.clamp((speed - 800) / 2200, 0, 1);
        const boidColor = std.mul(
            std.mix(d.vec3f(0.1, 0.42, 1), d.vec3f(0.3, 1, 0.85), fast),
            1.5 + 0.9 * h01,
        );
        const predatorColor = d.vec3f(3.2, 0.25, 0.12);
        const pulse = 1.4 + 1.1 * std.sin(p.time * 3 + d.f32(slot) * 0.7);
        const beaconColor = std.mul(d.vec3f(1, 0.68, 0.2), pulse);
        const base = std.select(std.select(boidColor, predatorColor, isPredator), beaconColor, isBeacon);
        const tint = std.mix(base, d.vec3f(4, 4, 4), std.select(d.f32(0), d.f32(0.85), hit));

        return {
            world: d.vec4f(std.select(d.vec3f(0, -1000, 0), position, alive), 1),
            worldNormal: normal,
            tint,
        };
    },
    fragment: (ctx) => {
        "use gpu";
        const sun = std.normalize(d.vec3f(0.35, 0.9, 0.25));
        const shade = 0.5 + 0.5 * std.clamp(std.dot(ctx.worldNormal, sun), 0, 1);
        return d.vec4f(std.mul(ctx.tint, shade), 1);
    },
});
