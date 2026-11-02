// The HUD's frame statistics (zoo-design.md §8.4): frames per second over the last second with its band, the median and
// 99th-percentile frame time over the last 120 frames, and the achieved sim tick rate and the skipped ticks over the last
// second. Presentation arithmetic over the frame clock and two counters; no state value is computed here. The HUD feeds it
// only while it is shown, so while hidden nothing is computed, and the statistics start when the HUD is shown.
// @spec NC-ZOO-VIEW-010

/** The lower bounds of the bands the HUD names the frame rate by. */
export const FPS_BANDS = { target: 144, good: 60, fine: 20 } as const;

/** Frames the median and the 99th percentile cover. */
export const FRAME_WINDOW = 120;

/** The seconds the rates cover. */
const RATE_WINDOW_S = 1;

export type FpsBand = "target" | "good" | "fine" | "poor";

/** `target` at 144 frames per second or more, `good` from 60, `fine` from 20, `poor` below. */
export function fpsBand(fps: number): FpsBand {
    if (fps >= FPS_BANDS.target) return "target";
    if (fps >= FPS_BANDS.good) return "good";
    if (fps >= FPS_BANDS.fine) return "fine";
    return "poor";
}

export interface FrameSnapshot {
    /** Frames per second over the last second, a whole number as the HUD shows it; the band is named from this number. */
    fps: number;
    band: FpsBand;
    /** milliseconds */
    medianMs: number;
    /** 99th percentile by nearest rank, milliseconds */
    p99Ms: number;
    /** sim ticks completed per second */
    tickRate: number;
    /** ticks skipped in the last second */
    skippedPerSecond: number;
}

export class FrameStats {
    /** Seconds of frame time since the last reset. */
    private clock = 0;
    private readonly ring = new Float64Array(FRAME_WINDOW);
    private frames = 0;
    private next = 0;
    // one sample per frame: the clock and the two cumulative counters at its end. `first` indexes the oldest sample the
    // one-second window still needs: the newest one at or before the window's start, or the very first.
    private times: number[] = [];
    private ticks: number[] = [];
    private skips: number[] = [];
    private first = 0;

    /** Forget everything: the statistics start when the HUD is shown. */
    reset(): void {
        this.clock = 0;
        this.frames = 0;
        this.next = 0;
        this.times = [];
        this.ticks = [];
        this.skips = [];
        this.first = 0;
    }

    /**
     * One frame of `dtSeconds`, with the cumulative counts of sim ticks completed and ticks skipped at its end. A frame of
     * no time (a manual step) or of a non-finite time is ignored.
     */
    frame(dtSeconds: number, ticksDone: number, skipped: number): void {
        if (!(dtSeconds > 0) || !Number.isFinite(dtSeconds)) return;
        this.clock += dtSeconds;
        this.ring[this.next] = dtSeconds * 1000;
        this.next = (this.next + 1) % FRAME_WINDOW;
        this.frames = Math.min(this.frames + 1, FRAME_WINDOW);

        this.times.push(this.clock);
        this.ticks.push(ticksDone);
        this.skips.push(skipped);
        while (this.times.length - this.first >= 2 && this.times[this.first + 1]! <= this.clock - RATE_WINDOW_S) this.first += 1;
        if (this.first >= 256) {
            this.times.splice(0, this.first);
            this.ticks.splice(0, this.first);
            this.skips.splice(0, this.first);
            this.first = 0;
        }
    }

    snapshot(): FrameSnapshot {
        let fps = 0;
        let tickRate = 0;
        let skippedPerSecond = 0;
        const last = this.times.length - 1;
        if (last - this.first >= 1) {
            const span = this.times[last]! - this.times[this.first]!;
            if (span > 0) {
                fps = Math.round((last - this.first) / span);
                tickRate = (this.ticks[last]! - this.ticks[this.first]!) / span;
            }
            skippedPerSecond = this.skips[last]! - this.skips[this.first]!;
        }

        let medianMs = 0;
        let p99Ms = 0;
        const n = this.frames;
        if (n > 0) {
            const sorted = Array.from(this.ring.subarray(0, n)).sort((a, b) => a - b);
            medianMs = n % 2 === 1 ? sorted[(n - 1) / 2]! : (sorted[n / 2 - 1]! + sorted[n / 2]!) / 2;
            p99Ms = sorted[Math.ceil(0.99 * n) - 1]!;
        }
        return { fps, band: fpsBand(fps), medianMs, p99Ms, tickRate, skippedPerSecond };
    }
}
