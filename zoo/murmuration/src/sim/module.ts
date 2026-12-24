import { CONSTS } from "./consts";
// Typed ABI wrapper over the nc-zoo wasm32 module (zoo-design.md §10 "wasm ABI").
// @spec NC-ZOO-ABI-001

/** Raw `extern "C"` exports. `u64` crosses as `bigint`; pointers and handles are `number`. */
export interface ZooExports {
    memory: WebAssembly.Memory;
    nz_create(slotCount: number): number;
    nz_destroy(h: number): void;
    nz_record_ptr(h: number): number;
    nz_encode_command(
        h: number,
        kind: number,
        domain: number,
        target: number,
        player: number,
        targetTick: bigint,
        x: number,
        y: number,
        z: number,
        vx: number,
        vy: number,
        vz: number,
        amount: number,
        entityType: number,
        anim: number,
    ): void;
    nz_encode_control(h: number, status: number, sequenceId: bigint, timestampNs: bigint): void;
    nz_encode_poison(h: number): void;
    nz_ingest(h: number): number;
    nz_table_ptr(h: number): number;
    nz_table_len(h: number): number;
    nz_ring_slot(h: number, tick: bigint): number;
    nz_current_tick(h: number): bigint;
    nz_epoch(h: number): bigint;
    nz_window_low(h: number): bigint;
    nz_alive(h: number, entityType: number): number;
    nz_lowest_dead_slot(h: number, from: number): number;
    nz_entity_near(h: number, x: number, y: number, z: number): number;
    nz_slots_of_type(h: number, entityType: number, outPtr: number, capSlots: number): number;
    nz_dlq_count(h: number): bigint;
    nz_last_dlq_reason(h: number): number;
    nz_dlq_copy(h: number, outPtr: number, capRecords: number): number;
    nz_dlq_digest(h: number, outPtr: number): void;
    nz_state_root(h: number, outPtr: number): void;
    nz_image_len(h: number): number;
    nz_image_ptr(h: number): number;
    nz_restore(h: number, ptr: number, len: number): number;
    nz_audio_drain(h: number, outPtr: number, capEvents: number): number;
    nz_audio_dropped(h: number): bigint;
    nz_gen(
        seed: bigint,
        slotCount: number,
        boids: number,
        bugs: number,
        ticks: bigint,
        checkpointEvery: bigint,
        genesisOnly: number,
        outPtr: number,
        capBytes: number,
    ): number;
    nz_layout_json(outPtr: number, capBytes: number): number;
    nz_consts_json(outPtr: number, capBytes: number): number;
    nz_ground_z(x: number, y: number): number;
    nz_flock_stats(h: number, species: number, outPtr: number): number;
    nz_create_fork(slotCount: number): number;
    nz_fork(h: number, ptr: number, len: number, tick: bigint): number;
    nz_entity_pos(h: number, slot: number, outPtr: number): number;
    nz_diff_count(h: number, ptr: number, len: number, thresholdUm: number): number;
    nz_alloc(len: number): number;
    nz_free(ptr: number, len: number): void;
}

/** Every export name of the §10 table, `memory` included. */
export const ZOO_EXPORT_NAMES = [
    "memory",
    "nz_create",
    "nz_destroy",
    "nz_record_ptr",
    "nz_encode_command",
    "nz_encode_control",
    "nz_encode_poison",
    "nz_ingest",
    "nz_table_ptr",
    "nz_table_len",
    "nz_ring_slot",
    "nz_current_tick",
    "nz_epoch",
    "nz_window_low",
    "nz_alive",
    "nz_lowest_dead_slot",
    "nz_entity_near",
    "nz_slots_of_type",
    "nz_dlq_count",
    "nz_last_dlq_reason",
    "nz_dlq_copy",
    "nz_dlq_digest",
    "nz_state_root",
    "nz_image_len",
    "nz_image_ptr",
    "nz_restore",
    "nz_audio_drain",
    "nz_audio_dropped",
    "nz_gen",
    "nz_layout_json",
    "nz_consts_json",
    "nz_ground_z",
    "nz_flock_stats",
    "nz_create_fork",
    "nz_fork",
    "nz_entity_pos",
    "nz_diff_count",
    "nz_alloc",
    "nz_free",
] as const;

/** `nz_ingest` return codes (NC-ZOO-ABI-003). */
export const Ingest = {
    Applied: 0,
    Replayed: 1,
    DeadLettered: 2,
    Tick: 3,
    Checkpoint: 4,
    EndOfStream: 5,
    Stopped: 6,
} as const;

/** `status_flag` values (NCWIRE.cpy / nc_abi::status). */
export const Status = {
    Normal: 0x01,
    Poison: 0xee,
    Tick: 0xfc,
    EndOfStream: 0xfe,
    Checkpoint: 0xff,
} as const;

/** Command kinds (`category_code`, NCWIRE.cpy `WRE-CMD-*`). */
export const Cmd = {
    Spawn: 1,
    SetVelocity: 2,
    Damage: 3,
    Despawn: 4,
    Ability: 5,
    SetRotation: 6,
} as const;

export const TICK_NS = BigInt(CONSTS.TICK_NS);
export const RECORD_BYTES = 128;
export const SLOT_BYTES = 64;

/** The alive boids' count, centroid and root-mean-square radius, integer micrometres (`nz_flock_stats`); all zero when `n = 0`. */
export interface FlockStats {
    n: number;
    cx: number;
    cy: number;
    cz: number;
    r: number;
}

/** One 32-byte `NC-AUDIO-EVENT` (NCAUDIO.cpy). */
export interface AudioEvent {
    tickId: bigint;
    posXMm: number;
    posYMm: number;
    /** `AE-POS-Z-MM` (NCAUDIO.cpy offset 28). */
    posZMm: number;
    soundPatchId: number;
    pitchOffsetCents: number;
    gainMilliDb: number;
    flags: number;
    sourceEntityId: number;
}

export const MISSING_WASM_MESSAGE =
    "src/sim/nc_zoo.wasm.ts is missing: run `bun run build:sim` in zoo/murmuration " +
    "(it needs the nc-zoo crate in zoo/sim and the wasm32-unknown-unknown target)";

let compiled: Promise<WebAssembly.Module> | undefined;

async function compileModule(): Promise<WebAssembly.Module> {
    let base64: string;
    try {
        // @ts-ignore generated by scripts/build-sim.ts; absent on a fresh checkout
        ({ NC_ZOO_WASM_BASE64: base64 } = await import("./nc_zoo.wasm"));
    } catch (cause) {
        throw new Error(MISSING_WASM_MESSAGE, { cause });
    }
    const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
    return WebAssembly.compile(bytes);
}

/** Decode the embedded module (compiled once) and instantiate it. Rejects with a build:sim hint when it was never built. */
export async function loadModule(): Promise<WebAssembly.Instance> {
    compiled ??= compileModule();
    try {
        return await WebAssembly.instantiate(await compiled, {});
    } catch (error) {
        compiled = undefined;
        throw error;
    }
}

const DLQ_CAP = 256;
const AUDIO_CAP = 1024;
const AUDIO_EVENT_BYTES = 32;
const DECODER = new TextDecoder();

/** Why `nz_create` refused: it returns 0 for a `slot_count` outside `1..=65,536` and when memory cannot be reserved. */
export function createFailure(slotCount: number): string {
    return `nz_create(${slotCount}) returned 0 (slot_count outside 1..=65536 or out of memory)`;
}

/** Why `nz_create_fork` refused: it returns 0 exactly when `nz_create` would. */
export function createForkFailure(slotCount: number): string {
    return `nz_create_fork(${slotCount}) returned 0 (slot_count outside 1..=65536 or out of memory)`;
}

/**
 * The page's view of the module (zoo-design.md §8.1): an instance of the `wasm32` module without a simulation, on
 * which `nz_create` is never called. Its stateless exports give the page every ground height it needs, the genesis
 * bytes, the rule constants and the layout; nothing here takes an instance handle, and the exports themselves are
 * out of the page's reach.
 */
export class PureModule {
    protected readonly exports: ZooExports;

    constructor(exports: ZooExports) {
        this.exports = exports;
    }

    /** Decode the embedded module (compiled once) and instantiate it, without creating a simulation. */
    static async load(): Promise<PureModule> {
        const instance = await loadModule();
        return new PureModule(instance.exports as unknown as ZooExports);
    }

    protected bytes(ptr: number, len: number): Uint8Array {
        return new Uint8Array(this.exports.memory.buffer, ptr, len);
    }
    /** `nz_ground_z(x, y)`: the hill height in micrometres at a horizontal position in micrometres. */
    groundZ(x: number, y: number): number {
        return this.exports.nz_ground_z(x, y);
    }
    /** `nz_consts_json`: the rule constants of zoo-design.md §3.4 as a JSON object keyed by name. */
    constsJson(): string {
        return DECODER.decode(this.lengthPrefixed((ptr, cap) => this.exports.nz_consts_json(ptr, cap)));
    }
    layoutJson(): string {
        return DECODER.decode(this.lengthPrefixed((ptr, cap) => this.exports.nz_layout_json(ptr, cap)));
    }
    /** Run a two-call `(ptr, cap) -> needed` export and copy its output. */
    protected lengthPrefixed(call: (ptr: number, cap: number) => number): Uint8Array {
        const needed = call(0, 0);
        if (needed === 0) return new Uint8Array(0);
        const ptr = this.exports.nz_alloc(needed);
        try {
            const written = call(ptr, needed);
            return this.bytes(ptr, written).slice();
        } finally {
            this.exports.nz_free(ptr, needed);
        }
    }
    /**
     * Scenario stream (copy); independent of any instance.
     * `nz_gen(seed, slot_count, boids, bugs, ticks, checkpoint_every, genesis_only)` (zoo-design.md §10): an empty array when the
     * entities do not fit (`64 + boids + bugs + 1 > slot_count`).
     */
    gen(
        seed: bigint,
        slotCount: number,
        boids: number,
        bugs: number,
        ticks: bigint,
        checkpointEvery: bigint,
        genesisOnly: boolean,
    ): Uint8Array {
        return this.lengthPrefixed((ptr, cap) =>
            this.exports.nz_gen(seed, slotCount, boids, bugs, ticks, checkpointEvery, genesisOnly ? 1 : 0, ptr, cap),
        );
    }
}

/**
 * One simulation instance over the wasm exports: the sim server's module. Byte views are built per call over the
 * current `memory.buffer` (the ABI rebuilds them when `nz_alloc` grows the memory).
 */
export class ZooModule extends PureModule {
    declare readonly exports: ZooExports;
    readonly handle: number;
    readonly slotCount: number;
    /** A fork instance (`nz_create_fork`, zoo-design.md §5 "Forks"): no ring, no image, commands only for `currentTick()`. */
    readonly isFork: boolean;
    private readonly scratch: number; // 32 bytes: state root / dlq digest / entity position
    private readonly dlqPtr: number; // DLQ_CAP * RECORD_BYTES
    private readonly audioPtr: number; // AUDIO_CAP * AUDIO_EVENT_BYTES
    private destroyed = false;

    constructor(exports: ZooExports, handle: number, slotCount: number, isFork = false) {
        super(exports);
        this.handle = handle;
        this.slotCount = slotCount;
        this.isFork = isFork;
        // host buffers are allocated once, right after nz_create (zoo-design.md §10)
        this.scratch = exports.nz_alloc(32);
        this.dlqPtr = exports.nz_alloc(DLQ_CAP * RECORD_BYTES);
        this.audioPtr = exports.nz_alloc(AUDIO_CAP * AUDIO_EVENT_BYTES);
    }

    /** `nz_create(slotCount)` on loaded exports; `undefined` when `nz_create` returns 0 (see {@link createFailure}). */
    static fromExports(exports: ZooExports, slotCount: number): ZooModule | undefined {
        const handle = exports.nz_create(slotCount);
        return handle === 0 ? undefined : new ZooModule(exports, handle, slotCount);
    }

    /** Instantiate the module and `nz_create(slotCount)`; throws when `nz_create` returns 0. */
    static async create(slotCount: number): Promise<ZooModule> {
        const instance = await loadModule();
        const module = ZooModule.fromExports(instance.exports as unknown as ZooExports, slotCount);
        if (!module) throw new Error(createFailure(slotCount));
        return module;
    }

    // @spec NC-ZOO-SIM-032
    /** `nz_create_fork(slotCount)` on loaded exports; `undefined` when it returns 0 (see {@link createForkFailure}). */
    static fromExportsFork(exports: ZooExports, slotCount: number): ZooModule | undefined {
        const handle = exports.nz_create_fork(slotCount);
        return handle === 0 ? undefined : new ZooModule(exports, handle, slotCount, true);
    }

    // @spec NC-ZOO-SIM-032
    /** Instantiate the module and `nz_create_fork(slotCount)`; throws when `nz_create_fork` returns 0. */
    static async createFork(slotCount: number): Promise<ZooModule> {
        const instance = await loadModule();
        const module = ZooModule.fromExportsFork(instance.exports as unknown as ZooExports, slotCount);
        if (!module) throw new Error(createForkFailure(slotCount));
        return module;
    }

    /** Destroy this instance and build a new one of the same kind (live or fork) with the same `slot_count` over the same wasm memory. */
    recreate(): ZooModule {
        this.destroy();
        const module = this.isFork ? ZooModule.fromExportsFork(this.exports, this.slotCount) : ZooModule.fromExports(this.exports, this.slotCount);
        if (!module) throw new Error((this.isFork ? createForkFailure : createFailure)(this.slotCount));
        return module;
    }

    destroy(): void {
        if (this.destroyed) return;
        this.destroyed = true;
        this.exports.nz_free(this.scratch, 32);
        this.exports.nz_free(this.dlqPtr, DLQ_CAP * RECORD_BYTES);
        this.exports.nz_free(this.audioPtr, AUDIO_CAP * AUDIO_EVENT_BYTES);
        this.exports.nz_destroy(this.handle);
    }
    /** Pointer of the 128-byte staging record. */
    recordPtr(): number {
        return this.exports.nz_record_ptr(this.handle);
    }
    /** The 128-byte staging record as a view (not a copy). */
    record(): Uint8Array {
        return this.bytes(this.recordPtr(), RECORD_BYTES);
    }
    encodeCommand(
        kind: number,
        domain: number,
        target: number,
        player: number,
        targetTick: bigint,
        x: number,
        y: number,
        z: number,
        vx: number,
        vy: number,
        vz: number,
        amount: number,
        entityType: number,
        anim: number,
    ): void {
        this.exports.nz_encode_command(
            this.handle, kind, domain, target, player, targetTick, x, y, z, vx, vy, vz, amount, entityType, anim,
        );
    }
    encodeControl(status: number, sequenceId: bigint, timestampNs: bigint): void {
        this.exports.nz_encode_control(this.handle, status, sequenceId, timestampNs);
    }
    encodePoison(): void {
        this.exports.nz_encode_poison(this.handle);
    }
    /** Ingest the staging record; returns an {@link Ingest} code. */
    ingest(): number {
        return this.exports.nz_ingest(this.handle);
    }
    /** Live table bytes, `slotCount * 64` (a view). */
    table(): Uint8Array {
        return this.bytes(this.exports.nz_table_ptr(this.handle), this.exports.nz_table_len(this.handle));
    }
    /** Ring snapshot bytes of `tick` (a view), or `undefined` when outside the window. */
    ringSlot(tick: bigint): Uint8Array | undefined {
        const ptr = this.exports.nz_ring_slot(this.handle, tick);
        return ptr === 0 ? undefined : this.bytes(ptr, this.slotCount * SLOT_BYTES);
    }
    currentTick(): bigint {
        return this.exports.nz_current_tick(this.handle);
    }
    epoch(): bigint {
        return this.exports.nz_epoch(this.handle);
    }
    windowLow(): bigint {
        return this.exports.nz_window_low(this.handle);
    }
    alive(entityType: number): number {
        return this.exports.nz_alive(this.handle, entityType);
    }
    lowestDeadSlot(from: number): number {
        return this.exports.nz_lowest_dead_slot(this.handle, from);
    }
    entityNear(x: number, y: number, z: number): number {
        return this.exports.nz_entity_near(this.handle, x, y, z);
    }
    /**
     * `nz_flock_stats(h, species, out)`: over the alive boids of `species` (`0..3`), or over all alive boids for any other
     * value (the default, `4`), never bugs or predators: the count `n`, centroid `(cx, cy, cz)` and root-mean-square radius
     * `r` about it, all in micrometres (every field zero when no such boid is alive).
     */
    flockStats(species = 4): FlockStats {
        const n = this.exports.nz_flock_stats(this.handle, species, this.scratch);
        const out = new DataView(this.exports.memory.buffer, this.scratch, 20);
        return { n, cx: out.getInt32(4, true), cy: out.getInt32(8, true), cz: out.getInt32(12, true), r: out.getInt32(16, true) };
    }
    /** The alive slots of `entityType` in ascending order. */
    slotsOfType(entityType: number): number[] {
        const cap = this.slotCount;
        const ptr = this.exports.nz_alloc(cap * 4);
        try {
            const n = this.exports.nz_slots_of_type(this.handle, entityType, ptr, cap);
            return Array.from(new Uint32Array(this.exports.memory.buffer, ptr, Math.min(n, cap)));
        } finally {
            this.exports.nz_free(ptr, cap * 4);
        }
    }
    dlqCount(): bigint {
        return this.exports.nz_dlq_count(this.handle);
    }
    lastDlqReason(): number {
        return this.exports.nz_last_dlq_reason(this.handle);
    }
    /** Most recent DLQ records (at most 256), oldest first, concatenated (a copy). */
    dlqCopy(): Uint8Array {
        const n = this.exports.nz_dlq_copy(this.handle, this.dlqPtr, DLQ_CAP);
        return this.bytes(this.dlqPtr, n * RECORD_BYTES).slice();
    }
    dlqDigest(): Uint8Array {
        this.exports.nz_dlq_digest(this.handle, this.scratch);
        return this.bytes(this.scratch, 32).slice();
    }
    stateRoot(): Uint8Array {
        this.exports.nz_state_root(this.handle, this.scratch);
        return this.bytes(this.scratch, 32).slice();
    }
    /** Length of the committed image; 0 before the first barrier. */
    imageLen(): number {
        return this.exports.nz_image_len(this.handle);
    }
    /** A copy of the committed image (empty before the first barrier). */
    image(): Uint8Array {
        const len = this.imageLen();
        return len === 0 ? new Uint8Array(0) : this.bytes(this.exports.nz_image_ptr(this.handle), len).slice();
    }
    /** `nz_restore` of `bytes`; returns the status code (0 ok). */
    restore(bytes: Uint8Array): number {
        const len = bytes.length;
        const ptr = this.exports.nz_alloc(Math.max(len, 1));
        try {
            this.bytes(ptr, len).set(bytes);
            return this.exports.nz_restore(this.handle, ptr, len);
        } finally {
            this.exports.nz_free(ptr, Math.max(len, 1));
        }
    }
    // @spec NC-ZOO-SIM-032
    /**
     * `nz_fork(h, ptr, len, tick)` on a fork instance: load a verbatim table (`slotCount * 64` bytes) and a tick. `0` ok, `2` for a wrong
     * length or a live instance, `4` for a slot outside the profile 2 bounds (the instance is unchanged on refusal). The staging
     * record is left alone.
     */
    fork(bytes: Uint8Array, tick: bigint): number {
        const len = bytes.length;
        const ptr = this.exports.nz_alloc(Math.max(len, 1));
        try {
            this.bytes(ptr, len).set(bytes);
            return this.exports.nz_fork(this.handle, ptr, len, tick);
        } finally {
            this.exports.nz_free(ptr, Math.max(len, 1));
        }
    }
    // @spec NC-ZOO-SIM-035
    /** `nz_entity_pos(h, slot, out)`: the slot's position in micrometres, alive or not, and whether it is `ALIVE`; zeros and `false` beyond the table. */
    entityPos(slot: number): { pos: [number, number, number]; alive: boolean } {
        const alive = this.exports.nz_entity_pos(this.handle, slot, this.scratch);
        const out = new DataView(this.exports.memory.buffer, this.scratch, 12);
        return { pos: [out.getInt32(0, true), out.getInt32(4, true), out.getInt32(8, true)], alive: alive === 1 };
    }
    // @spec NC-ZOO-SIM-035
    /**
     * `nz_diff_count(h, ptr, len, thresholdUm)`: how many of this table's alive boids are not alive boids in `bytes` or differ from it by
     * more than `thresholdUm` micrometres on some axis (a negative threshold counts every alive boid), as an unsigned number:
     * `0xFFFFFFFF` when `bytes` is not `slotCount * 64` bytes (the raw export returns that as the i32 `-1`).
     */
    diffCount(bytes: Uint8Array, thresholdUm: number): number {
        const len = bytes.length;
        const ptr = this.exports.nz_alloc(Math.max(len, 1));
        try {
            this.bytes(ptr, len).set(bytes);
            return this.exports.nz_diff_count(this.handle, ptr, len, thresholdUm) >>> 0;
        } finally {
            this.exports.nz_free(ptr, Math.max(len, 1));
        }
    }
    /** Drain at most `cap` (at most 1,024) audio events, oldest first. */
    audioDrain(cap: number): AudioEvent[] {
        const n = this.exports.nz_audio_drain(this.handle, this.audioPtr, Math.min(cap, AUDIO_CAP));
        const events: AudioEvent[] = [];
        if (n === 0) return events;
        const raw = this.bytes(this.audioPtr, n * AUDIO_EVENT_BYTES);
        const view = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
        for (let i = 0; i < n; i++) {
            const o = i * AUDIO_EVENT_BYTES;
            events.push({
                tickId: view.getBigUint64(o, true),
                posXMm: view.getInt32(o + 8, true),
                posYMm: view.getInt32(o + 12, true),
                soundPatchId: view.getUint16(o + 16, true),
                pitchOffsetCents: view.getInt16(o + 18, true),
                gainMilliDb: view.getInt16(o + 20, true),
                flags: view.getUint16(o + 22, true),
                sourceEntityId: view.getUint32(o + 24, true),
                posZMm: view.getInt32(o + 28, true),
            });
        }
        return events;
    }
    audioDropped(): bigint {
        return this.exports.nz_audio_dropped(this.handle);
    }
}
