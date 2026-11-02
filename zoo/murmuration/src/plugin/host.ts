import type { Resource, World } from "@dylanebert/shallot";
import { imageHeader } from "../sim/image";
import { RECORD_BYTES, type ZooModule } from "../sim/module";
import { FileIo } from "./files";
import { IngressLog, reconcileToImage } from "./ingress-log";

/** The subset of {@link ZooModule} the fixed-group clock uses. */
export type ClockModule = Pick<
    ZooModule,
    "currentTick" | "epoch" | "encodeControl" | "record" | "ingest"
>;

/** Scrub mode (zoo-design.md §8.6): while active no `TICK` is ingested and the upload shows ring slot `tick`. */
export interface ScrubState {
    active: boolean;
    tick: bigint;
}

export interface ZooHostValue {
    /** The one module instance the page holds (zoo-design.md §8.1); tests may assign a double. */
    module: (ClockModule & Partial<ZooModule>) | undefined;
    /** Every record ingested, in ingress order. */
    ingressLog: IngressLog;
    /** The page's copy of the module's committed image; refreshed after every barrier and successful restore. */
    committedImage: Uint8Array | undefined;
    /** Camera entity the pointer ray is cast from (set by the plugin). */
    camera: number;
    scrub: ScrubState;
    /** Counts every ingest and restore: the HUD recomputes the state root only when it moved. */
    version: number;
    /** A sim tick or restore changed the live table since the last upload. */
    tablePending: boolean;
    /** The scrub tick changed since the last upload. */
    scrubDirty: boolean;
    /** The outcome of the last import or restore drill. */
    verifyLine: string;
    frameMs: number;

    /** Append the module's staging record to the log, then ingest it; returns the `nz_ingest` code. */
    ingestStaged(): number;
    /** Copy `record` into the staging record, then {@link ingestStaged}. */
    ingest(record: Uint8Array): number;
    command(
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
    ): number;
    control(status: number, sequenceId: bigint, timestampNs: bigint): number;
    poison(): number;
    /** The live table's state root, cached until the next ingest. */
    stateRootHex(): string;
    exportImage(): void;
    exportIngress(): void;
    /** `nz_restore` of a picked image; only on success reconcile the log and refresh the committed image. */
    importImage(bytes: Uint8Array): boolean;
    /** zoo-design.md §8.7: destroy, create, restore the committed image, re-ingest the log tail. */
    restoreDrill(): { replayed: number; match: boolean };
}

const RESTORE_REFUSALS: Record<number, string> = {
    1: "not a valid savepoint image",
    2: "slot_count or profile does not match",
    3: "barrier timestamp is not a tick multiple",
    4: "a slot violates the entity bounds",
};

const hex = (bytes: Uint8Array) => Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");

class Host implements ZooHostValue {
    module: (ClockModule & Partial<ZooModule>) | undefined;
    readonly ingressLog = new IngressLog();
    committedImage: Uint8Array | undefined;
    camera = -1;
    readonly scrub: ScrubState = { active: false, tick: 0n };
    version = 0;
    tablePending = false;
    scrubDirty = false;
    verifyLine = "";
    frameMs = 0;
    private rootVersion = -1;
    private rootHex = "";

    private readonly world: World;

    constructor(world: World) {
        this.world = world;
    }

    private full(): ZooModule {
        if (!this.module) throw new Error("the exhibit's module is not loaded");
        return this.module as ZooModule;
    }

    private afterIngest(code: number): void {
        this.version += 1;
        if (code === 4) {
            this.committedImage = this.module?.image?.();
            // a barrier bounds the log: the records before the image's ingress_record_offset are no longer needed
            if (this.committedImage && this.committedImage.length > 0)
                this.ingressLog.onBarrier(imageHeader(this.committedImage).ingressRecordOffset);
        }
    }

    ingestStaged(): number {
        const m = this.module;
        if (!m) throw new Error("the exhibit's module is not loaded");
        this.ingressLog.append(m.record());
        const code = m.ingest();
        this.afterIngest(code);
        return code;
    }

    ingest(record: Uint8Array): number {
        this.full().record().set(record.subarray(0, RECORD_BYTES));
        return this.ingestStaged();
    }

    command(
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
    ): number {
        this.full().encodeCommand(kind, domain, target, player, targetTick, x, y, z, vx, vy, vz, amount, entityType, anim);
        return this.ingestStaged();
    }

    control(status: number, sequenceId: bigint, timestampNs: bigint): number {
        const m = this.module;
        if (!m) throw new Error("the exhibit's module is not loaded");
        m.encodeControl(status, sequenceId, timestampNs);
        return this.ingestStaged();
    }

    poison(): number {
        this.full().encodePoison();
        return this.ingestStaged();
    }

    stateRootHex(): string {
        const m = this.module;
        if (!m?.stateRoot) return "";
        if (this.rootVersion !== this.version) {
            this.rootHex = hex(m.stateRoot());
            this.rootVersion = this.version;
        }
        return this.rootHex;
    }

    exportImage(): void {
        const image = this.committedImage;
        if (!image || image.length === 0) {
            this.verifyLine = "no committed image yet: the first CHECKPOINT commits one";
            return;
        }
        this.world.resource(FileIo).save(`murmuration-epoch-${imageHeader(image).epochId}.bin`, image);
    }

    exportIngress(): void {
        this.world.resource(FileIo).save(this.ingressLog.filename(), this.ingressLog.bytes());
    }

    importImage(bytes: Uint8Array): boolean {
        const m = this.full();
        const code = m.restore(bytes);
        if (code !== 0) {
            this.verifyLine = `import refused (nz_restore ${code}): ${RESTORE_REFUSALS[code] ?? "unknown refusal"}`;
            return false;
        }
        const header = imageHeader(bytes);
        const outcome = reconcileToImage(this.ingressLog, header.ingressRecordOffset);
        this.committedImage = m.image();
        this.version += 1;
        this.tablePending = true;
        this.scrub.active = false;
        this.verifyLine = `restored epoch ${header.epochId} from file, ingress log ${outcome} to ${this.ingressLog.end} records`;
        return true;
    }

    restoreDrill(): { replayed: number; match: boolean } {
        const before = this.full();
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
        fresh.audioDrain(1024); // replayed commands are history, not new sounds
        const replayed = tail.length / RECORD_BYTES;
        const after = hex(fresh.stateRoot());
        const match = after === root;
        this.committedImage = fresh.imageLen() > 0 ? fresh.image() : undefined;
        this.version += 1;
        this.tablePending = true;
        this.scrub.active = false;
        this.verifyLine =
            `restored epoch ${fresh.epoch()}, replayed ${replayed} records, state_root ${match ? "matches" : "DIFFERS"}` +
            (note ? ` (${note})` : "");
        return { replayed, match };
    }
}

/** Per-world holder of the module instance, the ingress log and the page's copy of the committed image. */
export const ZooHost: Resource<ZooHostValue> = {
    create: (world) => new Host(world),
};
