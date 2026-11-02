import type { Resource, System, World } from "@dylanebert/shallot";
import type { TgpuBuffer } from "typegpu";
import type * as d from "typegpu/data";
import { ALL_BIRDS, type TableReply } from "../host/protocol";
import { SLOT_BYTES } from "../sim/module";
import { CameraView } from "./camera";
import { FileIo } from "./files";
import { ZooHost } from "./host";
import { setHudVisible } from "./hud";
import { blended, scheduleAt, type BlendedPalette } from "./palette";
import { nightLevel } from "./sky";

/** The seconds one sim tick lasts: alpha climbs from 0 to 1 over this long after a table is uploaded. */
export const TABLE_PERIOD_S = 0.05;

/** The interpolation parameter at presentation time `elapsed` when the newest table was uploaded at `tTable` (NC-ZOO-VIEW-004). */
export function alphaAt(elapsed: number, tTable: number): number {
    return Math.max(0, Math.min(1, (elapsed - tTable) / TABLE_PERIOD_S));
}

/** What the upload system publishes to the material rows every frame. */
export interface FrameValues {
    currHalf: number;
    alpha: number;
    /** presentation seconds */
    time: number;
    /** the palette schedule at `time`, resolved to colours */
    palette: BlendedPalette;
    /** the sky clock's night level at `time`, `0 … 1` (`zoo-design.md` §8.9): the birds' glow and the fireflies' pulse follow it */
    night: number;
}

/** The materials' mutable parameter rows (see `material.ts`): the two instance sets and the flowers. */
export interface MaterialParams {
    update(values: FrameValues): void;
}

/** What the next frame writes into the slot buffer: the newest live table, or a scrub frame for both halves. */
export interface PendingUpload {
    kind: "table" | "frame";
    bytes: ArrayBuffer;
}

export interface UploadStateValue {
    /** Which half of the slot buffer is `curr` (the material parameter `curr_half`). */
    currHalf: 0 | 1;
    /** The material parameter `alpha`. */
    alpha: number;
    /** The presentation time at which the newest table was uploaded (`t_table`). */
    tTable: number;
    /** What the replies taken since the last frame leave to be written; the upload system writes it and clears it. */
    pending: PendingUpload | undefined;
    /** Cumulative count of table `queue.writeBuffer` calls made by the upload system. */
    writeBufferCalls: number;
    /** The slot buffer: `2 * slot_count * 64` bytes, two table copies (zoo-design.md §8.2). */
    slots: TgpuBuffer<d.WgslArray<d.U32>> | undefined;
    gpuBuffer: GPUBuffer | undefined;
    slotCount: number;
    material: MaterialParams | undefined;
}

/** Per-world state of `Murmuration/Upload` (NC-ZOO-VIEW-004). */
export const UploadState: Resource<UploadStateValue> = {
    create() {
        return {
            currHalf: 0,
            alpha: 0,
            tTable: 0,
            pending: undefined,
            writeBufferCalls: 0,
            slots: undefined,
            gpuBuffer: undefined,
            slotCount: 0,
            material: undefined,
        };
    },
};

function write(device: GPUDevice, state: UploadStateValue, half: 0 | 1, bytes: Uint8Array): void {
    device.queue.writeBuffer(state.gpuBuffer!, half * state.slotCount * SLOT_BYTES, bytes as Uint8Array<ArrayBuffer>);
    state.writeBufferCalls += 1;
}

/** Upload `bytes` into both halves of the slot buffer (the initial table and scrub frames). */
export function writeBoth(world: World, bytes: Uint8Array): void {
    const state = world.resource(UploadState);
    write(world.gpu.device, state, 0, bytes);
    write(world.gpu.device, state, 1, bytes);
}

/** The page shows the message of a fatal reply on the HUD and sends nothing more (NC-ZOO-VIEW-015). */
export function fail(world: World, message: string): void {
    world.resource(ZooHost).fatal = message;
    setHudVisible(world, true); // the host no longer sends: the server is not told
}

/**
 * Take the replies that arrived since the last call, oldest first: each `table` and `status` updates the mirror (and a
 * `table` queues its audio events); the newest `table` becomes the pending upload, unless scrub mode is active, when the
 * world keeps showing the ring slot; a `scrubFrame` becomes the pending upload in scrub mode and is dropped otherwise (a
 * stale frame); a `file` goes to the file seam; a `fatal` stops the page. The newest table's all-birds statistics go to the
 * camera.
 * @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-011, NC-ZOO-VIEW-012, NC-ZOO-VIEW-015, NC-ZOO-VIEW-021
 */
export function receive(world: World): void {
    const host = world.resource(ZooHost);
    const channel = host.channel;
    if (!channel) return;
    const replies = channel.drain();
    if (replies.length === 0) return;
    const state = world.resource(UploadState);
    let newest: TableReply | undefined;
    for (const reply of replies) {
        switch (reply.type) {
            case "table":
                host.take(reply);
                if (!host.scrub.active) state.pending = { kind: "table", bytes: reply.bytes };
                newest = reply;
                break;
            case "status":
                host.take(reply);
                break;
            case "scrubFrame":
                if (!host.scrub.active) break;
                host.scrub.tick = reply.tick;
                state.pending = { kind: "frame", bytes: reply.bytes };
                break;
            case "file":
                world.resource(FileIo).save(reply.name, new Uint8Array(reply.bytes));
                break;
            case "fatal":
                fail(world, reply.message);
                break;
        }
    }
    // once per intake: the newest flock's centroid and radius are the camera's targets
    if (newest) world.resource(CameraView).rig?.observe(newest.stats[ALL_BIRDS]!);
}

/**
 * `Murmuration/Upload` (simulation group): takes the replies that arrived since the last frame; when a table is pending,
 * one `writeBuffer` of the newest into the half that becomes `curr` and `t_table` = now; a scrub frame goes into both
 * halves; every frame `alpha = clamp((time − t_table) / 0.05, 0, 1)` and the sky clock's night level go to the material
 * updater.
 * @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-011, NC-ZOO-VIEW-021, NC-ZOO-VIEW-024
 */
export const UploadSystem: System = {
    name: "Murmuration/Upload",
    group: "simulation",
    update(world) {
        receive(world);
        const state = world.resource(UploadState);
        if (!state.gpuBuffer) return;
        const time = world.time;

        const pending = state.pending;
        if (pending) {
            state.pending = undefined;
            const bytes = new Uint8Array(pending.bytes);
            if (pending.kind === "frame") {
                writeBoth(world, bytes);
            } else {
                const next: 0 | 1 = state.currHalf === 0 ? 1 : 0;
                write(world.gpu.device, state, next, bytes);
                state.currHalf = next;
                state.tTable = time.elapsed;
            }
        }

        state.alpha = alphaAt(time.elapsed, state.tTable);
        state.material?.update({
            currHalf: state.currHalf,
            alpha: state.alpha,
            time: time.elapsed,
            palette: blended(scheduleAt(time.elapsed)),
            night: nightLevel(time.elapsed),
        });
    },
};
