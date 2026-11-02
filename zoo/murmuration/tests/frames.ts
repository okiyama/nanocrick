import { captureTexture } from "@dylanebert/shallot/rendering";
import { type CameraPose, CameraRig } from "../src/plugin/camera";
import { UploadState } from "../src/plugin/upload";
import { FRAME_H, FRAME_W, type Exhibit } from "./exhibit";

export interface Frame {
    rgba: Uint8ClampedArray;
    width: number;
    height: number;
}

/**
 * Show a synthetic pair of tables: write `prev` and `curr` into the halves of the slot buffer (`curr` into the
 * half the upload state names), run one frame without advancing time or fixed ticks, and capture it. The caller
 * must not have a table waiting: a sim tick completed since the last frame (`ticks(n)` with `n >= 3`, or a request the
 * channel has answered) would have the frame's upload system write that table over the pair.
 */
export async function showTables(x: Exhibit, prev: Uint8Array, curr: Uint8Array): Promise<Frame> {
    const state = x.world.resource(UploadState);
    const bytes = x.module().slotCount * 64;
    const device = x.world.gpu.device;
    const half = state.currHalf;
    device.queue.writeBuffer(state.gpuBuffer!, half * bytes, curr as Uint8Array<ArrayBuffer>);
    device.queue.writeBuffer(state.gpuBuffer!, (1 - half) * bytes, prev as Uint8Array<ArrayBuffer>);
    x.world.step(0);
    return captureTexture(x.world, x.camera);
}

/** Pixels where `a` and `b` differ by at least `threshold` in some channel. */
export function diffMask(a: Frame, b: Frame, threshold = 16): Uint8Array {
    const mask = new Uint8Array(FRAME_W * FRAME_H);
    for (let i = 0; i < mask.length; i++) {
        for (let c = 0; c < 3; c++)
            if (Math.abs(a.rgba[i * 4 + c]! - b.rgba[i * 4 + c]!) >= threshold) {
                mask[i] = 1;
                break;
            }
    }
    return mask;
}

export const count = (mask: Uint8Array) => mask.reduce((n, v) => n + v, 0);

/** Centroid `(cx, cy)` in pixels of a mask, or `undefined` when empty. */
export function centroid(mask: Uint8Array): { cx: number; cy: number } | undefined {
    let n = 0;
    let sx = 0;
    let sy = 0;
    for (let i = 0; i < mask.length; i++)
        if (mask[i]) {
            n++;
            sx += i % FRAME_W;
            sy += Math.floor(i / FRAME_W);
        }
    return n === 0 ? undefined : { cx: sx / n, cy: sy / n };
}

/** Number of pixels in which two frames differ by at least `threshold`. */
export const differing = (a: Frame, b: Frame, threshold = 16) => count(diffMask(a, b, threshold));

/** Mean luminance of a frame: Rec. 709 weights on the encoded (display) bytes, alpha ignored. */
export function meanLuminance(frame: Frame): number {
    let sum = 0;
    const pixels = frame.rgba.length / 4;
    for (let i = 0; i < frame.rgba.length; i += 4) sum += 0.2126 * frame.rgba[i]! + 0.7152 * frame.rgba[i + 1]! + 0.0722 * frame.rgba[i + 2]!;
    return sum / pixels;
}

/**
 * Move the presentation clock forward to `seconds` of virtual time in one frame: the scheduler clamps a frame to
 * `4 / 60` s of real time and scales it, so a time scale of `remaining / (4 / 60)` covers the whole gap at once
 * (four fixed ticks run in that frame, so a sim tick completes and the upload system takes its table).
 */
export function jumpTo(x: Exhibit, seconds: number): void {
    const step = 4 / 60;
    const remaining = seconds - x.world.time.elapsed;
    if (remaining < 0) throw new Error(`the presentation clock only runs forward: now ${x.world.time.elapsed} s, asked ${seconds} s`);
    x.world.setTimeScale(remaining / step);
    x.world.step(step);
    x.world.setTimeScale(1);
}

/** A camera rig that stays where it is: a capture from a fixed pose, with only the sky clock and the table moving. */
export class StillRig extends CameraRig {
    private readonly pose: CameraPose;
    constructor(pose: CameraPose) {
        super(pose.centre, 2);
        this.pose = pose;
    }
    override advance(): CameraPose {
        return this.pose;
    }
}
