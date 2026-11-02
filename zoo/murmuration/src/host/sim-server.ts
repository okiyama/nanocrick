// The sim server (zoo-design.md §8.1): the one module instance and everything that reads it synchronously — the ingress
// log, the key actions turned into commands, the scrub, the restore drill, the file bytes. Plain TypeScript with no DOM,
// no shallot and no GPU, so it runs in a Web Worker (`sim-worker.ts`) or, through the same-thread channel, in the page.
// @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-003, NC-ZOO-VIEW-008, NC-ZOO-VIEW-009, NC-ZOO-VIEW-011, NC-ZOO-VIEW-012, NC-ZOO-VIEW-013, NC-ZOO-VIEW-014, NC-ZOO-VIEW-015, NC-ZOO-VIEW-022
import { CONSTS } from "../sim/consts";
import { imageHeader } from "../sim/image";
import {
    type AudioEvent,
    Cmd,
    createFailure,
    Ingest,
    loadModule,
    RECORD_BYTES,
    Status,
    TICK_NS,
    ZooModule,
    type ZooExports,
} from "../sim/module";
import { IngressLog, reconcileToImage } from "./ingress-log";
import type {
    ActionKind,
    AirPoint,
    FatalReply,
    Reply,
    Request,
    RequestType,
    ScrubOp,
    StatusFields,
    StatusReply,
    TableReply,
} from "./protocol";

/** A `CHECKPOINT` precedes the `TICK` whose sequence_id is a positive multiple of this (zoo-design.md §8.1). */
export const CHECKPOINT_EVERY = 40n;

const PLAYER = 1;
const SPAWN_BOIDS = 64;
const SPAWN_RADIUS_UM = 1_000_000;
const SPAWN_SPEED_MM_S = 1500;
const SPAWN_CLIMB_MM_S = 1000;
const SPAWN_HEALTH = 3;
const SPECIES = 4;
const LATE_VELOCITY_MM_S = 1500;
const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));
const AUDIO_CAP = 1024;

const RESTORE_REFUSALS: Record<number, string> = {
    1: "not a valid savepoint image",
    2: "slot_count or profile does not match",
    3: "barrier timestamp is not a tick multiple",
    4: "a slot violates the entity bounds",
};

const hex = (bytes: Uint8Array) => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");

/** Scrub mode (§8.6): while active the page sends no `tick`, and `tick` is the ring slot shown. */
export interface ScrubState {
    active: boolean;
    tick: bigint;
}

export class SimServer {
    /** The one module instance: `undefined` before a successful `create` and after `destroy`. Tests may assign a wrapper. */
    module: ZooModule | undefined;
    /** Every record ingested, in ingress order (§8.3). */
    readonly ingressLog = new IngressLog();
    /** The server's copy of the module's committed image, refreshed after every barrier and every successful import. */
    committedImage: Uint8Array | undefined;
    /** The outcome of the last import, restore drill or late command. */
    verifyLine = "";
    /** The HUD is shown: every reply then carries the live table's `state_root`. */
    hudShown = false;
    readonly scrub: ScrubState = { active: false, tick: 0n };

    private readonly exports: ZooExports;
    /** Counts every ingest and restore: the state root is recomputed only when it moved. */
    private version = 0;
    private rootVersion = -1;
    private rootHex = "";
    /** Audio events drained from the ring and not yet reported in a `table`. */
    private pendingAudio: AudioEvent[] = [];
    /** An ingest of the request in progress applied or replayed a command: the live table changed. */
    private changed = false;

    constructor(exports: ZooExports) {
        this.exports = exports;
    }

    /** Decode and instantiate the wasm module (no simulation yet) and wrap it in a server. */
    static async load(): Promise<SimServer> {
        const instance = await loadModule();
        return new SimServer(instance.exports as unknown as ZooExports);
    }

    /**
     * Serve one request; the replies it produces, in order. A failure inside the server (a trap, a refused
     * `nz_create`) is answered by a `fatal` reply: the page stops.
     * @spec NC-ZOO-VIEW-015
     */
    handle(request: Request): Reply[] {
        try {
            const replies = this.serve(request);
            this.drainAudio(); // after every request: an event no reply carried waits for the next table
            return replies;
        } catch (error) {
            console.error("sim server:", error); // the reply carries the message; the console keeps the stack
            return [fatal(error instanceof Error ? error.message : String(error))];
        }
    }

    private serve(request: Request): Reply[] {
        switch (request.type) {
            case "create":
                return this.create(request.slotCount, request.genesis);
            case "hud":
                this.hudShown = request.shown;
                return [];
            case "destroy":
                this.release();
                return [];
        }
        if (!this.module) return [fatal(`the sim server has no simulation: ${request.type} before a successful create`)];
        switch (request.type) {
            case "tick":
                return [this.tick()];
            case "action":
                return this.action(request.kind, request.airPoint);
            case "scrub":
                return this.scrubStep(request.op, request.airPoint);
            case "exportImage":
                return this.exportImage();
            case "exportIngress": // the log as it stands, named from its base (VIEW-003, VIEW-022)
                return [{ type: "file", name: this.ingressLog.filename(), bytes: this.ingressLog.bytes().buffer }];
            case "import":
                return this.importImage(new Uint8Array(request.bytes));
            case "drill":
                this.restoreDrill();
                return [this.table("drill")];
            default:
                return [fatal(`unknown request ${JSON.stringify(request)}`)];
        }
    }

    private need(): ZooModule {
        if (!this.module) throw new Error("the sim server has no simulation");
        return this.module;
    }

    private release(): void {
        this.module?.destroy();
        this.module = undefined;
    }

    // --- create and ingest ---------------------------------------------------------------------------------------

    /**
     * `nz_create`, then the genesis records in order into the log; the genesis' audio is history, not new sounds. A refused
     * `nz_create` is a `fatal` reply.
     * @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-015
     */
    private create(slotCount: number, genesis: ArrayBuffer): Reply[] {
        this.release();
        this.ingressLog.clear();
        this.committedImage = undefined;
        this.verifyLine = "";
        this.scrub.active = false;
        this.pendingAudio = [];
        this.version += 1;
        const module = ZooModule.fromExports(this.exports, slotCount);
        if (!module) return [fatal(createFailure(slotCount))];
        this.module = module;
        const bytes = new Uint8Array(genesis);
        for (let at = 0; at + RECORD_BYTES <= bytes.length; at += RECORD_BYTES) this.ingest(bytes.subarray(at, at + RECORD_BYTES));
        module.audioDrain(AUDIO_CAP);
        return [this.table("create")];
    }

    /** Copy `record` into the staging record, append it to the log, ingest it; returns the `nz_ingest` code. */
    ingest(record: Uint8Array): number {
        this.need().record().set(record.subarray(0, RECORD_BYTES));
        return this.ingestStaged();
    }

    /**
     * Append the staged record to the log, then ingest it. A barrier refreshes the committed image and, past the log cap,
     * trims the log to the image's `ingress_record_offset` (the log base then rises).
     * @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-022
     */
    private ingestStaged(): number {
        const m = this.need();
        this.ingressLog.append(m.record());
        const code = m.ingest();
        this.version += 1;
        if (code === Ingest.Applied || code === Ingest.Replayed) this.changed = true;
        if (code === Ingest.Checkpoint) {
            // a barrier bounds the log: the records before the image's ingress_record_offset are no longer needed
            this.committedImage = m.image();
            if (this.committedImage.length > 0) this.ingressLog.onBarrier(imageHeader(this.committedImage).ingressRecordOffset);
        }
        return code;
    }

    private command(
        kind: number,
        subject: number,
        target: number,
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
    ): number {
        this.need().encodeCommand(kind, subject, target, PLAYER, targetTick, x, y, z, vx, vy, vz, amount, entityType, anim);
        return this.ingestStaged();
    }

    private control(status: number, sequenceId: bigint, timestampNs: bigint): number {
        this.need().encodeControl(status, sequenceId, timestampNs);
        return this.ingestStaged();
    }

    // --- tick ----------------------------------------------------------------------------------------------------

    /**
     * A `CHECKPOINT` for the next epoch when `current_tick` is a positive multiple of 40, then the `TICK` for
     * `current_tick`; the time the ingests took rides the table.
     * @spec NC-ZOO-VIEW-001
     */
    private tick(): TableReply {
        const m = this.need();
        const t0 = performance.now();
        const tick = m.currentTick();
        if (tick > 0n && tick % CHECKPOINT_EVERY === 0n) this.control(Status.Checkpoint, m.epoch() + 1n, tick * TICK_NS);
        this.control(Status.Tick, tick, tick * TICK_NS);
        return this.table("tick", performance.now() - t0);
    }

    // --- actions -------------------------------------------------------------------------------------------------

    /**
     * The commands of a key action at the air point `g` (§8.3): every one targets `current_tick`, player `1`, and is
     * encoded by the module. A `table` when a command changed the live table, a `status` otherwise.
     * @spec NC-ZOO-VIEW-008
     */
    private action(kind: ActionKind, g: AirPoint): Reply[] {
        const m = this.need();
        this.changed = false;
        switch (kind) {
            case "spawnBoids":
                this.spawnBoids(m, g);
                break;
            case "spawnPredator":
                this.spawnPredator(m, g);
                break;
            case "pulse": {
                const near = m.entityNear(g.x, g.y, g.z);
                if (near >= 0) this.command(Cmd.Ability, near, near, m.currentTick(), 0, 0, 0, 0, 0, 0, 0, 0, 0);
                break;
            }
            case "despawnPredators": {
                const tick = m.currentTick();
                for (const slot of m.slotsOfType(1)) this.command(Cmd.Despawn, slot, slot, tick, 0, 0, 0, 0, 0, 0, 0, 0, 0);
                break;
            }
            case "poison":
                m.encodePoison();
                this.ingestStaged();
                break;
        }
        return [this.changed ? this.table("action") : this.status("action")];
    }

    /** `Space`: 64 boids on a golden-angle disc of 1 m around `g`, climbing away, species `k mod 4`, into the lowest dead mobile slots. */
    private spawnBoids(m: ZooModule, g: AirPoint): void {
        const tick = m.currentTick();
        for (let k = 0; k < SPAWN_BOIDS; k++) {
            const slot = m.lowestDeadSlot(CONSTS.STATIC_SLOTS);
            if (slot < 0) return;
            const radius = SPAWN_RADIUS_UM * Math.sqrt((k + 0.5) / SPAWN_BOIDS);
            const place = k * GOLDEN_ANGLE;
            const heading = (2 * Math.PI * k) / SPAWN_BOIDS;
            this.command(
                Cmd.Spawn,
                slot,
                slot,
                tick,
                Math.round(g.x + radius * Math.cos(place)),
                Math.round(g.y + radius * Math.sin(place)),
                g.z,
                Math.round(SPAWN_SPEED_MM_S * Math.cos(heading)),
                Math.round(SPAWN_SPEED_MM_S * Math.sin(heading)),
                SPAWN_CLIMB_MM_S,
                SPAWN_HEALTH,
                0,
                k % SPECIES,
            );
        }
    }

    /** `KeyP`: one hunter at `g`, at rest, `health = 1`, `anim_state = 0`, into the lowest dead mobile slot. */
    private spawnPredator(m: ZooModule, g: AirPoint): void {
        const slot = m.lowestDeadSlot(CONSTS.STATIC_SLOTS);
        if (slot < 0) return;
        this.command(Cmd.Spawn, slot, slot, m.currentTick(), g.x, g.y, g.z, 0, 0, 0, 1, 1, 0);
    }

    // --- scrub ---------------------------------------------------------------------------------------------------

    /**
     * Time scrub (§8.6): `enter` shows ring slot `current_tick`; `left` and `right` move the scrub tick within
     * `[window low, current_tick]`, answering a frame only when it moved; `exit` answers the live table; `late` issues the
     * deliberately late `SET_VELOCITY` at the scrub tick.
     * @spec NC-ZOO-VIEW-011
     */
    private scrubStep(op: ScrubOp, g: AirPoint | undefined): Reply[] {
        const m = this.need();
        switch (op) {
            case "enter":
                if (this.scrub.active) return [];
                this.scrub.active = true;
                this.scrub.tick = m.currentTick();
                return this.frame(m);
            case "left":
            case "right": {
                if (!this.scrub.active) return [];
                const low = m.windowLow();
                const high = m.currentTick();
                const wanted = this.scrub.tick + (op === "left" ? -1n : 1n);
                const next = wanted < low ? low : wanted > high ? high : wanted;
                if (next === this.scrub.tick) return [];
                this.scrub.tick = next;
                return this.frame(m);
            }
            case "exit":
                if (!this.scrub.active) return [];
                this.scrub.active = false;
                return [this.table("scrub")];
            case "late": {
                if (!this.scrub.active || !g || this.scrub.tick >= m.currentTick()) return [];
                const near = m.entityNear(g.x, g.y, g.z);
                if (near < 0) return [];
                this.lateVelocity(m, near, this.scrub.tick);
                return [this.table("scrub")];
            }
        }
    }

    private frame(m: ZooModule): Reply[] {
        const slot = m.ringSlot(this.scrub.tick);
        return slot ? [{ type: "scrubFrame", tick: this.scrub.tick, bytes: slot.slice().buffer }] : [];
    }

    /**
     * A deliberately late `SET_VELOCITY` of `(1500, 0, 0)` on `subject` at `tick`: the module rolls back and replays. The
     * verify line then names the tick, the window that admitted it and the replayed root.
     */
    private lateVelocity(m: ZooModule, subject: number, tick: bigint): void {
        const code = this.command(Cmd.SetVelocity, subject, subject, tick, 0, 0, 0, LATE_VELOCITY_MM_S, 0, 0, 0, 0, 0);
        const outcome = code === Ingest.Replayed ? "rolled back and replayed" : code === Ingest.Applied ? "applied" : "dead-lettered";
        this.verifyLine =
            `late SET_VELOCITY at tick ${tick} ${outcome}, window [${m.windowLow()}, ${m.currentTick()}], ` +
            `replayed state_root ${this.root().slice(0, 16)}…`;
    }

    // --- export, import and the restore drill ----------------------------------------------------------------------

    /** The committed image as `murmuration-epoch-E.bin`; before the first barrier a status whose verify line says so. @spec NC-ZOO-VIEW-012 */
    private exportImage(): Reply[] {
        const image = this.committedImage;
        if (!image || image.length === 0) {
            this.verifyLine = "no committed image yet: the first CHECKPOINT commits one";
            return [this.status("exportImage")];
        }
        return [{ type: "file", name: `murmuration-epoch-${imageHeader(image).epochId}.bin`, bytes: image.slice().buffer }];
    }

    /**
     * `nz_restore` of a picked image; only on success the committed image is refreshed, the log reconciled and the scrub
     * ended. A refusal leaves everything alone and says so on the verify line.
     * @spec NC-ZOO-VIEW-012
     */
    private importImage(bytes: Uint8Array): Reply[] {
        const m = this.need();
        const code = m.restore(bytes);
        if (code !== 0) {
            this.verifyLine = `import refused (nz_restore ${code}): ${RESTORE_REFUSALS[code] ?? "unknown refusal"}`;
            return [this.status("import")];
        }
        const header = imageHeader(bytes);
        const outcome = reconcileToImage(this.ingressLog, header.ingressRecordOffset, header.epochId);
        this.committedImage = m.image();
        this.version += 1;
        this.scrub.active = false;
        this.verifyLine = `restored epoch ${header.epochId} from file, ingress log ${outcome} to ${this.ingressLog.end} records`;
        return [this.table("import")];
    }

    /**
     * zoo-design.md §8.7: destroy the instance, create a new one with the same `slot_count`, restore the committed image,
     * re-ingest the log tail without appending it again, and report whether the root matches the one before the drill.
     * @spec NC-ZOO-VIEW-013
     */
    restoreDrill(): { replayed: number; match: boolean } {
        const before = this.need();
        const root = hex(before.stateRoot());
        const image = this.committedImage;
        const fresh = before.recreate();
        this.module = fresh;

        let from = 0;
        let note = "no committed image, whole log";
        if (image && image.length > 0) {
            const code = fresh.restore(image);
            if (code === 0) {
                from = imageHeader(image).ingressRecordOffset; // a stream index; the log addresses it through its base
                note = "";
            } else {
                note = `image refused (nz_restore ${code}), whole log`;
            }
        }
        // the records are already in the log: they go to the module without being appended again
        const tail = this.ingressLog.fromStream(from);
        const staging = fresh.record();
        for (let i = 0; i < tail.length; i += RECORD_BYTES) {
            staging.set(tail.subarray(i, i + RECORD_BYTES));
            fresh.ingest();
        }
        fresh.audioDrain(AUDIO_CAP); // replayed commands are history, not new sounds
        const replayed = tail.length / RECORD_BYTES;
        const match = hex(fresh.stateRoot()) === root;
        this.committedImage = fresh.imageLen() > 0 ? fresh.image() : undefined;
        this.version += 1;
        this.scrub.active = false;
        this.verifyLine =
            `restored epoch ${fresh.epoch()}, replayed ${replayed} records, state_root ${match ? "matches" : "DIFFERS"}` +
            (note ? ` (${note})` : "");
        return { replayed, match };
    }

    // --- replies -------------------------------------------------------------------------------------------------

    /** Move what the module's audio ring holds into the pending list. @spec NC-ZOO-VIEW-009 */
    private drainAudio(): void {
        if (this.module) this.pendingAudio.push(...this.module.audioDrain(AUDIO_CAP));
    }

    /** The live table's state root, cached until the next ingest or restore. */
    private root(): string {
        if (this.rootVersion !== this.version) {
            this.rootHex = hex(this.need().stateRoot());
            this.rootVersion = this.version;
        }
        return this.rootHex;
    }

    private fields(answers: RequestType, tickMs: number): StatusFields {
        const m = this.need();
        // the five flock statistics: species 0..3 and all birds (zoo-design.md §8.1)
        const tick = m.currentTick();
        return {
            answers,
            tick,
            epoch: m.epoch(),
            stats: [0, 1, 2, 3, 4].map((species) => m.flockStats(species)),
            alive: [m.alive(0), m.alive(1), m.alive(2), m.alive(3)],
            dlqCount: m.dlqCount(),
            lastDlqReason: m.lastDlqReason(),
            windowLow: m.windowLow(),
            windowHigh: tick,
            audioDropped: m.audioDropped(),
            logBase: this.ingressLog.base,
            tickMs,
            verifyLine: this.verifyLine,
            stateRootHex: this.hudShown ? this.root() : "",
            imageAvailable: this.committedImage !== undefined && this.committedImage.length > 0,
            slotCount: m.slotCount,
        };
    }

    /** The live table (a copy the receiver owns) with the status and the audio events drained since the previous reply. */
    private table(answers: RequestType, tickMs = 0): TableReply {
        const m = this.need();
        this.drainAudio();
        const fields = this.fields(answers, tickMs);
        return { type: "table", ...fields, bytes: m.table().slice().buffer, audio: this.pendingAudio.splice(0) };
    }

    private status(answers: RequestType): StatusReply {
        return { type: "status", ...this.fields(answers, 0) };
    }
}

function fatal(message: string): FatalReply {
    return { type: "fatal", message };
}
