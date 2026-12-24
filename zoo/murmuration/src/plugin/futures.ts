// The fan of futures' arithmetic (zoo-design.md §8.10): the fork pool's size, the family of levers, the ranking of the
// futures, the choice a press makes and the futures tuner. Pure: no shallot system, no material, no DOM, no worker and no
// module call. The page only places levers, moves bytes, draws and orders numbers the module reports; every number that
// is state (a score, a root, a hero's position) arrives from the module and is only compared here.
// @spec NC-ZOO-VIEW-025, NC-ZOO-VIEW-029, NC-ZOO-VIEW-030, NC-ZOO-VIEW-032, NC-ZOO-VIEW-035
import type { Lever, LeverRecord } from "../host/lever";
import { CONSTS } from "../sim/consts";
import { AIR_MARGIN_UM, type AirPoint } from "./airpoint";
import { FUTURES_DEFAULT, FUTURES_MAX, FUTURES_MIN } from "./capacity";

/** The ghost buffer, `N_max × slot_count × 64` bytes, is held within 256 MiB (and within the device's own buffer limits). */
export const GHOST_BUFFER_MAX_BYTES = 256 * 1024 * 1024;
/** `N_max × slot_count` ghost instances are held within `2^20`. */
export const GHOST_INSTANCES_MAX = 2 ** 20;
/** The fan's horizon, in ticks (three seconds of simulated time). */
export const H_FAN = 60;
/** The audition's horizon, in ticks; also the longest a ribbon runs. */
export const H_AUDITION = 80;
/** A refresh of the fan that took at most this long (milliseconds, presentation time) lets the tuner grow `N`. */
export const R_BUDGET_MS = 400;
/** The tuner holds the frame rate to this fraction of the band, or of the display's own rate when that is lower. */
export const TUNER_TOLERANCE = 0.9;
/** The tuner's `N` at load, `min(N_START, N_max)`. */
export const N_START = 8;
/** A press chooses the future whose ribbon end projects within this many CSS pixels of the pointer. */
export const PICK_RADIUS_PX = 40;
/** The entries of the family. */
export const FAMILY_ENTRIES = 48;
/** The most jobs a refresh has: the baseline and the entries. */
export const FAMILY_JOBS = FAMILY_ENTRIES + 1;

const SLOT_BYTES = 64; // one entity slot, NCSTATE profile 2; the ghost buffer holds one table per future
const WORKERS_MAX = 14;
const RESERVED_CORES = 2; // left to the page and the sim server
const FAMILY_RADIUS_UM = 1_500_000; // 1.5 m: the ring the entries stand on, round the air point
const SPEED_BASE_MM_S = 1500;
const SPEED_STEP_MM_S = 500;
// the record's fixed fields: a hunter SPAWN for player 1 (Cmd.Spawn of src/sim/module.ts; entity_type 1 is PREDATOR, anim_state 0 a hunter)
const SPAWN = 1;
const PLAYER = 1;
const PREDATOR = 1;
const HUNTER = 0;
const HEALTH = 1;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/** `nz_ground_z`: the hill's altitude in micrometres at a horizontal position in micrometres. */
export type GroundZ = (xUm: number, yUm: number) => number;

// ---------------------------------------------------------------------------------------------------------------------
// The fork pool (NC-ZOO-VIEW-025)
// ---------------------------------------------------------------------------------------------------------------------

export interface PoolRequest {
    /** The `futures` query parameter; clamped to `2 … 50` here as well, a value that is not a number taking the default. */
    requested: number;
    /** The load's `slot_count`. */
    slotCount: number;
    /** The device's `maxStorageBufferBindingSize`; `Infinity` (or `NaN`) when there is no device, so that the other bounds decide. */
    maxStorageBufferBindingSize: number;
    /** The device's `maxBufferSize`, likewise. */
    maxBufferSize: number;
    /** `navigator.hardwareConcurrency`. */
    hardwareConcurrency: number | undefined;
}

export interface PoolSize {
    /** The most futures the page ever runs at once. */
    nMax: number;
    /** Fork workers to start. */
    w: number;
    /** Instances each worker creates, `⌈N_max / W⌉`. */
    k: number;
}

/**
 * The fork pool's size: `N_max` is the request clamped to `2 … 50`, then reduced by one until `N_max × slot_count × 64`
 * bytes is within 256 MiB, the device's two buffer limits, and `N_max × slot_count` is within `2^20`; `W` is
 * `clamp(hardwareConcurrency − 2, 1, 14)` (`1` when it is not an integer of at least `1`) limited to `N_max`; `K` is
 * `⌈N_max / W⌉`. `N_max` never falls below `2`, so a load that does not fit even two futures gets `2` all the same: the
 * caller refuses it (only a `slot_count` above 524,288, or a device limit under 8 MiB at 65,536 slots, gets there).
 */
// @spec NC-ZOO-VIEW-025
export function poolSize(request: PoolRequest): PoolSize {
    const unlimited = (limit: number) => (typeof limit === "number" && !Number.isNaN(limit) ? limit : Infinity);
    const room = Math.min(GHOST_BUFFER_MAX_BYTES, unlimited(request.maxStorageBufferBindingSize), unlimited(request.maxBufferSize));
    const asked = Number.isFinite(request.requested) ? Math.trunc(request.requested) : FUTURES_DEFAULT;
    let nMax = clamp(asked, FUTURES_MIN, FUTURES_MAX);
    while (nMax > FUTURES_MIN && (nMax * request.slotCount * SLOT_BYTES > room || nMax * request.slotCount > GHOST_INSTANCES_MAX)) nMax -= 1;

    const cores = request.hardwareConcurrency;
    const workers = typeof cores === "number" && Number.isInteger(cores) && cores >= 1 ? clamp(cores - RESERVED_CORES, 1, WORKERS_MAX) : 1;
    const w = Math.min(workers, nMax);
    return { nMax, w, k: Math.ceil(nMax / w) };
}

// ---------------------------------------------------------------------------------------------------------------------
// The family of levers (NC-ZOO-VIEW-029)
// ---------------------------------------------------------------------------------------------------------------------

/**
 * Entry `i` of the family (`0 … 47`): one hunter `SPAWN` into the slot `d` (`domain_id` and `target_entity`) for player `1`,
 * `health 1`, at `g + (r cos a_i, r sin a_i, 0)` with `r = 1,500,000 µm` and `a_i = 2π (i mod 8) / 8 + π ((i div 8) mod 2) / 8`
 * (eight directions, then the half steps between them), each component rounded to the nearest micrometre (halves up) and the
 * point clamped as the air point is: horizontally to `[−W + 1 m, W − 1 m]`, vertically to `[groundZ(x, y) + 1 m, Z_MAX − 1 m]`
 * with `x` and `y` the clamped components; its velocity runs along the three-dimensional direction from that point to the
 * centroid `c` (straight up when they coincide) at `1,500 + 500 × ((i div 16) mod 3)` mm/s, each component rounded the same
 * way and within `[−VEL_LIMIT, VEL_LIMIT]`. A zero is never a negative zero.
 */
// @spec NC-ZOO-VIEW-029
export function entryRecord(i: number, g: AirPoint, c: AirPoint, d: number, groundZ: GroundZ): LeverRecord {
    if (!Number.isInteger(i) || i < 0 || i >= FAMILY_ENTRIES) throw new RangeError(`entry ${i} is not one of the ${FAMILY_ENTRIES} entries of the family`);
    const angle = (2 * Math.PI * (i % 8)) / 8 + (Math.PI * (Math.floor(i / 8) % 2)) / 8;
    const speed = SPEED_BASE_MM_S + SPEED_STEP_MM_S * (Math.floor(i / 16) % 3);

    // the clamp of airpoint.ts's `airPoint`: its margin, the world's walls and ceiling, and the ground under the clamped x and y
    const reach = CONSTS.W - AIR_MARGIN_UM;
    const x = clamp(Math.round(g.x + FAMILY_RADIUS_UM * Math.cos(angle)), -reach, reach) + 0; // `+ 0` turns a negative zero into a zero
    const y = clamp(Math.round(g.y + FAMILY_RADIUS_UM * Math.sin(angle)), -reach, reach) + 0;
    const z = clamp(Math.round(g.z), groundZ(x, y) + AIR_MARGIN_UM, CONSTS.Z_MAX - AIR_MARGIN_UM) + 0;

    const [dx, dy, dz] = [c.x - x, c.y - y, c.z - z];
    const length = Math.sqrt(dx * dx + dy * dy + dz * dz); // the sum of squares is an exact integer: one rounding, in the root
    // the speeds are far inside the record's bound; the clamp states it
    const along = (delta: number) => clamp(Math.round((speed * delta) / length), -CONSTS.VEL_LIMIT, CONSTS.VEL_LIMIT) + 0;
    const [vx, vy, vz] = length === 0 ? [0, 0, speed] : [along(dx), along(dy), along(dz)];

    return { kind: SPAWN, domain: d, target: d, player: PLAYER, x, y, z, vx, vy, vz, amount: HEALTH, entityType: PREDATOR, anim: HUNTER };
}

export interface FamilyPlan {
    /** Futures to plan, baseline included: a whole number of at least `2` (the caller keeps it within `N_max`). */
    n: number;
    /** The pointer's air point. */
    g: AirPoint;
    /** The all-species flock centroid, micrometres. */
    c: AirPoint;
    /** The lowest dead slot at or above `STATIC_SLOTS` of the table the refresh forks from. */
    d: number;
    groundZ: GroundZ;
    /** The entry of the previous refresh's first-of-best; absent on an opening's first refresh or when that future was the baseline. */
    incumbent?: number | undefined;
}

/**
 * The jobs of a refresh: job `0` the baseline (no entry, no record), job `1` the incumbent entry re-planned with this
 * refresh's `d`, `g` and `c` (the first entry when there is no incumbent), and the remaining jobs the entries in index
 * order skipping the incumbent's, so no entry is planned twice. The family has `48` entries and so a plan at most
 * {@link FAMILY_JOBS} jobs: a larger `n` yields all of them. `n` below `2` or not whole, and an incumbent that is not an
 * entry (`entryRecord` refuses it), are caller errors.
 */
// @spec NC-ZOO-VIEW-029
export function planFamily({ n, g, c, d, groundZ, incumbent }: FamilyPlan): Lever[] {
    if (!Number.isInteger(n) || n < 2) throw new RangeError(`a refresh plans at least 2 futures, not ${n}`);
    const first = incumbent ?? 0;
    const entries = [first];
    for (let entry = 0; entry < FAMILY_ENTRIES && entries.length < n - 1; entry++) if (entry !== first) entries.push(entry);
    return [{ entry: undefined, record: undefined }, ...entries.map((entry) => ({ entry, record: entryRecord(entry, g, c, d, groundZ) }))];
}

// ---------------------------------------------------------------------------------------------------------------------
// Score, ranking, best, fate and path (NC-ZOO-VIEW-030)
// ---------------------------------------------------------------------------------------------------------------------

/** What the page knows of one future once its `ran` and `scored` replies are in. */
export interface FutureResult {
    /** The job number: `0` the baseline; ties in the ranking go to the lower. */
    id: number;
    /** The entry of the family the future's lever is, `undefined` for the baseline. */
    entry: number | undefined;
    /** `scored.differing`: the alive boids whose position differs from the baseline's by more than 10 mm or which are not alive boids there. */
    differing: number;
    /** `scored.alive`: the future's alive boid count, the denominator `differing` is shown over. */
    alive: number;
    /** `ran.rejected`: non-zero excludes the future from the ranking and the counts. */
    rejected: number;
    /** The hero's alive flag at the fork tick and after each tick of the horizon (`horizon + 1` values; non-zero is alive). */
    heroFlags: ArrayLike<number>;
}

export interface Ranking {
    /** The ranked futures' ids: `differing` descending, ties in job order, rejected futures left out. */
    order: number[];
    /** The ranked futures sharing the highest `differing`, in rank order. */
    best: Set<number>;
    /** The `differing` of a ranked future; `undefined` for any other id (as in the accessors below). */
    scoreOf(id: number): number | undefined;
    /** The `alive` count `differing` is shown over. */
    aliveOf(id: number): number | undefined;
    /** The family entry of the future, `undefined` for the baseline. */
    entryOf(id: number): number | undefined;
    /** The hero's fate: its alive flag at the horizon, the last flag. */
    fateOf(id: number): boolean | undefined;
    /** The hero path's length in `hero` entries: up to and including the first with flag `0`, else all of them. */
    pathLength(id: number): number | undefined;
}

/**
 * Rank the futures of a refresh: by `differing` descending with ties in job order (ascending `id`, whatever order the replies
 * arrived in); every future sharing the highest `differing` is best; a future with `rejected ≠ 0` is out of all of it.
 */
// @spec NC-ZOO-VIEW-030
export function rankFutures(results: readonly FutureResult[]): Ranking {
    const ranked = results.filter((r) => r.rejected === 0).sort((a, b) => b.differing - a.differing || a.id - b.id);
    const byId = new Map(ranked.map((r) => [r.id, r] as const));
    const top = ranked[0]?.differing;
    return {
        order: ranked.map((r) => r.id),
        best: new Set(ranked.filter((r) => r.differing === top).map((r) => r.id)),
        scoreOf: (id) => byId.get(id)?.differing,
        aliveOf: (id) => byId.get(id)?.alive,
        entryOf: (id) => byId.get(id)?.entry,
        fateOf: (id) => {
            const flags = byId.get(id)?.heroFlags;
            return flags === undefined ? undefined : flags.length > 0 && flags[flags.length - 1] !== 0;
        },
        pathLength: (id) => {
            const flags = byId.get(id)?.heroFlags;
            if (flags === undefined) return undefined;
            let dead = 0;
            while (dead < flags.length && flags[dead] !== 0) dead += 1;
            return dead < flags.length ? dead + 1 : flags.length;
        },
    };
}

// ---------------------------------------------------------------------------------------------------------------------
// The choice a press makes (NC-ZOO-VIEW-032)
// ---------------------------------------------------------------------------------------------------------------------

/** A future's ribbon end (the hero's last alive position) projected to the screen, in CSS pixels. */
export interface FutureEnd {
    id: number;
    x: number;
    y: number;
}

/**
 * The future a press chooses: the one whose ribbon end projects nearest to the pointer within {@link PICK_RADIUS_PX} CSS
 * pixels (the radius inclusive; ends at the same distance go to the lower id), else the first of `best`; `undefined` when
 * neither exists. The baseline is a future like any other: choosing it is the caller's `no change`.
 */
// @spec NC-ZOO-VIEW-032
export function pickFuture(pointer: { x: number; y: number }, ends: readonly FutureEnd[], best: Iterable<number>): number | undefined {
    let chosen: FutureEnd | undefined;
    let nearest = PICK_RADIUS_PX * PICK_RADIUS_PX;
    for (const end of ends) {
        const squared = (end.x - pointer.x) ** 2 + (end.y - pointer.y) ** 2; // a NaN fails both comparisons
        if (squared < nearest || (squared <= nearest && (chosen === undefined || end.id < chosen.id))) {
            nearest = squared;
            chosen = end;
        }
    }
    if (chosen !== undefined) return chosen.id;
    const first = best[Symbol.iterator]().next();
    return first.done ? undefined : first.value;
}

// ---------------------------------------------------------------------------------------------------------------------
// The futures tuner (NC-ZOO-VIEW-035)
// ---------------------------------------------------------------------------------------------------------------------

/**
 * Are the frame statistics within the band: the 120-frame window holds no frame (`FrameStats` reports a median and a
 * 99th percentile of `0` then; anything that is not a positive number counts as no frame), or
 * `1000 / p99 ≥ 0.9 × min(band, 1000 / median)` with the frame times in milliseconds.
 */
// @spec NC-ZOO-VIEW-035
export function withinBand(p99Ms: number, medianMs: number, band: number): boolean {
    if (!(p99Ms > 0 && medianMs > 0)) return true;
    return 1000 / p99Ms >= TUNER_TOLERANCE * Math.min(band, 1000 / medianMs);
}

/**
 * The `N` of the next refresh of the fan: `min(N_max, ⌈1.25 N⌉)` when the refresh took at most {@link R_BUDGET_MS} and the
 * frame statistics are within the band, else `max(2, ⌊0.9 N⌋)`; either way not above `N_max`, which can have fallen
 * below `N` since the pool lost a worker.
 */
// @spec NC-ZOO-VIEW-035
export function tuneN(n: number, refreshMs: number, within: boolean, nMax: number): number {
    if (refreshMs <= R_BUDGET_MS && within) return Math.min(nMax, Math.ceil(1.25 * n));
    return Math.min(nMax, Math.max(FUTURES_MIN, Math.floor((9 * n) / 10)));
}
