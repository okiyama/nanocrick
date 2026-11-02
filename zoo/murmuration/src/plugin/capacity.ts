// The exhibit's load (zoo-design.md §8.3): the number of boids, bugs and entity slots, read from the page's URL query and
// fitted so that the genesis `nz_gen` produces for it fits the slots. Pure, so a test needs no window.
// @spec NC-ZOO-VIEW-014
import { CONSTS } from "../sim/consts";

export interface Capacity {
    /** Entity slots (`nz_create`'s `slot_count`). */
    slots: number;
    boids: number;
    bugs: number;
}

/** The default load: 4,096 boids and 512 bugs in 8,192 slots. */
export const DEFAULT_CAPACITY: Capacity = { slots: 8192, boids: 4096, bugs: 512 };
/** The query's `slots` is clamped to `128 … 65,536`. */
export const SLOTS_MIN = 128;
export const SLOTS_MAX = 65536;

/**
 * Reduce `bugs` and then `boids` until `STATIC_SLOTS + boids + bugs + 1 <= slots` (the `+ 1` is the harrier): the bugs give
 * way first, down to none, and the boids only once no bug is left. A load that fits is returned as it is.
 * @spec NC-ZOO-VIEW-014
 */
export function fitCapacity(request: Capacity): Capacity {
    const room = Math.max(0, request.slots - CONSTS.STATIC_SLOTS - 1);
    let { boids, bugs } = request;
    if (boids + bugs > room) bugs = Math.max(0, room - boids);
    if (boids + bugs > room) boids = room;
    return { slots: request.slots, boids, bugs };
}

/** A whole number from the query parameter `name`; `fallback` when it is absent, empty or not a number. */
function whole(params: URLSearchParams, name: string, fallback: number): number {
    const raw = params.get(name)?.trim();
    if (raw === undefined || raw === "") return fallback;
    const value = Number(raw);
    return Number.isFinite(value) ? Math.trunc(value) : fallback;
}

/** The request of a query string: `slots` clamped to `128 … 65,536`, `boids` and `bugs` not below zero; not yet fitted. */
function requestOf(search: string): Capacity {
    const params = new URLSearchParams(search);
    return {
        slots: Math.max(SLOTS_MIN, Math.min(SLOTS_MAX, whole(params, "slots", DEFAULT_CAPACITY.slots))),
        boids: Math.max(0, whole(params, "boids", DEFAULT_CAPACITY.boids)),
        bugs: Math.max(0, whole(params, "bugs", DEFAULT_CAPACITY.bugs)),
    };
}

/**
 * The load a URL query (`?boids=N&bugs=M&slots=S`, in any order, the first of a repeated parameter counting) asks for: the
 * defaults for what it leaves out, `slots` clamped to `128 … 65,536`, then fitted into the slots.
 * @spec NC-ZOO-VIEW-014
 */
export function capacityFromQuery(search: string): Capacity {
    return fitCapacity(requestOf(search));
}

/**
 * The load of an exhibit: a count the host configured explicitly (a headless test) wins over the query, which wins over the
 * defaults. An explicit slot count is not clamped (`nz_create` is the one to refuse it); the load is fitted into whatever
 * slot count results.
 * @spec NC-ZOO-VIEW-014
 */
export function resolveCapacity(explicit: Partial<Capacity>, search: string): Capacity {
    const query = requestOf(search);
    return fitCapacity({ slots: explicit.slots ?? query.slots, boids: explicit.boids ?? query.boids, bugs: explicit.bugs ?? query.bugs });
}
