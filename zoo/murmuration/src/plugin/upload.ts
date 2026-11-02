import type { Resource, System, World } from "@dylanebert/shallot";
import type { TgpuBuffer } from "typegpu";
import type * as d from "typegpu/data";
import { SLOT_BYTES } from "../sim/module";
import { CameraView } from "./camera";
import { FIXED_PER_TICK } from "./clock";
import { ZooHost } from "./host";
import { blended, scheduleAt, type BlendedPalette } from "./palette";
import { nightLevel } from "./sky";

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

export interface UploadStateValue {
    /** Which half of the slot buffer is `curr` (the material parameter `curr_half`). */
    currHalf: 0 | 1;
    /** The material parameter `alpha`. */
    alpha: number;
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
            writeBufferCalls: 0,
            slots: undefined,
            gpuBuffer: undefined,
            slotCount: 0,
            material: undefined,
        };
    },
};

function write(device: GPUDevice, state: UploadStateValue, half: 0 | 1, bytes: Uint8Array): void {
    device.queue.writeBuffer(state.gpuBuffer!, half * state.slotCount * SLOT_BYTES, bytes);
    state.writeBufferCalls += 1;
}

/** Upload `bytes` into both halves of the slot buffer (the initial table and scrub frames). */
export function writeBoth(world: World, bytes: Uint8Array): void {
    const state = world.resource(UploadState);
    write(world.gpu.device, state, 0, bytes);
    write(world.gpu.device, state, 1, bytes);
}

/**
 * `Murmuration/Upload` (simulation group): when sim ticks completed, one `writeBuffer` of the newest
 * table into the half that becomes `curr`; every frame the interpolation `alpha`; in scrub mode ring
 * slot `s` into both halves; every frame the sky clock's night level goes to the material updater.
 * @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-011, NC-ZOO-VIEW-021, NC-ZOO-VIEW-024
 */
export const UploadSystem: System = {
    name: "Murmuration/Upload",
    group: "simulation",
    update(world) {
        const state = world.resource(UploadState);
        const host = world.resource(ZooHost);
        const module = host.module;
        if (!state.gpuBuffer || !module?.table) return;
        const device = world.gpu.device;

        if (host.scrub.active) {
            if (host.scrubDirty) {
                host.scrubDirty = false;
                const slot = module.ringSlot?.(host.scrub.tick);
                if (slot) writeBoth(world, slot);
            }
        } else if (host.tablePending) {
            host.tablePending = false;
            const next: 0 | 1 = state.currHalf === 0 ? 1 : 0;
            write(device, state, next, module.table());
            state.currHalf = next;
            // once per frame, after the last tick of the frame: the flock's centroid and radius are the camera's targets
            const stats = module.flockStats?.();
            if (stats) world.resource(CameraView).rig?.observe(stats);
        }

        const time = world.time;
        state.alpha = ((time.fixedTick % FIXED_PER_TICK) + time.fixedAlpha) / FIXED_PER_TICK;
        state.material?.update({
            currHalf: state.currHalf,
            alpha: state.alpha,
            time: time.elapsed,
            palette: blended(scheduleAt(time.elapsed)),
            night: nightLevel(time.elapsed),
        });
    },
};
