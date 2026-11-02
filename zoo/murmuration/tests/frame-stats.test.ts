import { describe, expect, test } from "bun:test";
import { FPS_BANDS, FRAME_WINDOW, FrameStats, fpsBand } from "../src/plugin/frame-stats";

/** Feed `seconds` of frames at `fps` frames per second; the cumulative counters grow at the given rates. */
function run(stats: FrameStats, seconds: number, fps: number, counters = { ticks: 0, skipped: 0 }, perSecond = { ticks: 0, skipped: 0 }) {
    const frames = Math.round(seconds * fps);
    for (let i = 0; i < frames; i++) {
        counters.ticks += perSecond.ticks / fps;
        counters.skipped += perSecond.skipped / fps;
        stats.frame(1 / fps, Math.floor(counters.ticks), Math.floor(counters.skipped));
    }
    return counters;
}

describe("the frame-rate bands", () => {
    // @spec NC-ZOO-VIEW-010
    test("the thresholds are 144, 60 and 20", () => {
        expect(FPS_BANDS).toEqual({ target: 144, good: 60, fine: 20 });
        expect(FRAME_WINDOW).toBe(120);
    });

    // @spec NC-ZOO-VIEW-010
    test("target at 144 or more, good from 60, fine from 20, poor below", () => {
        const cases: [number, string][] = [
            [240, "target"], [144, "target"], [143.99, "good"], [100, "good"], [60, "good"], [59.99, "fine"],
            [30, "fine"], [20, "fine"], [19.99, "poor"], [5, "poor"], [0, "poor"],
        ];
        for (const [fps, band] of cases) expect(fpsBand(fps), `${fps} fps`).toBe(band as ReturnType<typeof fpsBand>);
    });
});

describe("FrameStats", () => {
    // @spec NC-ZOO-VIEW-010
    test("the frames per second over the last second, a whole number, with its band named from that number", () => {
        const cases = [[240, 240, "target"], [144, 144, "target"], [143.6, 144, "target"], [120, 120, "good"], [60, 60, "good"], [59.7, 60, "good"], [30, 30, "fine"], [10, 10, "poor"]] as const;
        for (const [rate, fps, band] of cases) {
            const stats = new FrameStats();
            run(stats, 3, rate);
            const s = stats.snapshot();
            expect(s.fps, `${rate} fps`).toBe(fps);
            expect(s.band, `${rate} fps`).toBe(band);
        }
    });

    // @spec NC-ZOO-VIEW-010
    test("only the last second counts: a slow start does not drag the rate down", () => {
        const stats = new FrameStats();
        run(stats, 2, 30);
        run(stats, 1.5, 120);
        expect(stats.snapshot().fps).toBe(120);
        expect(stats.snapshot().band).toBe("good");
    });

    // @spec NC-ZOO-VIEW-010
    test("the median and the 99th percentile of the frame time over the last 120 frames", () => {
        const stats = new FrameStats();
        for (let i = 0; i < 80; i++) stats.frame(0.5, 0, 0); // old frames leave the window
        for (let ms = 1; ms <= 120; ms++) stats.frame(ms / 1000, 0, 0);
        const s = stats.snapshot();
        expect(s.medianMs).toBeCloseTo(60.5, 9); // the mean of the 60th and 61st of 1..120
        expect(s.p99Ms).toBeCloseTo(119, 9); // nearest rank: ceil(0.99 × 120) = 119th
    });

    // @spec NC-ZOO-VIEW-010
    test("with fewer than 120 frames the statistics cover the frames seen", () => {
        const stats = new FrameStats();
        for (const ms of [30, 10, 20]) stats.frame(ms / 1000, 0, 0);
        const s = stats.snapshot();
        expect(s.medianMs).toBeCloseTo(20, 9);
        expect(s.p99Ms).toBeCloseTo(30, 9);
    });

    // @spec NC-ZOO-VIEW-010
    test("the achieved sim tick rate and the skipped ticks over the last second", () => {
        const stats = new FrameStats();
        const counters = run(stats, 5, 60, undefined, { ticks: 12, skipped: 0 }); // a slow server: 12 of 20 ticks a second
        let s = stats.snapshot();
        expect(Math.abs(s.tickRate - 12)).toBeLessThanOrEqual(1); // events counted in a one-second window: one either way
        expect(s.skippedPerSecond).toBe(0);
        run(stats, 1, 60, counters, { ticks: 20, skipped: 8 });
        s = stats.snapshot();
        expect(Math.abs(s.tickRate - 20)).toBeLessThanOrEqual(1);
        expect(Math.abs(s.skippedPerSecond - 8)).toBeLessThanOrEqual(1);
        run(stats, 2, 60, counters, { ticks: 20, skipped: 0 }); // the shortfall ends: the skips leave the window
        expect(stats.snapshot().skippedPerSecond).toBe(0);
    });

    // @spec NC-ZOO-VIEW-010
    test("a frame of no time or a non-finite time is ignored", () => {
        const stats = new FrameStats();
        stats.frame(0, 0, 0);
        stats.frame(Number.NaN, 0, 0);
        stats.frame(-1, 0, 0);
        stats.frame(Infinity, 0, 0);
        expect(stats.snapshot()).toMatchObject({ fps: 0, medianMs: 0, p99Ms: 0, tickRate: 0, skippedPerSecond: 0, band: "poor" });
    });

    // @spec NC-ZOO-VIEW-010
    test("before two frames there is no rate, and reset forgets everything: the statistics start when the HUD is shown", () => {
        const stats = new FrameStats();
        expect(stats.snapshot().fps).toBe(0);
        stats.frame(1 / 60, 0, 0);
        expect(stats.snapshot().fps).toBe(0);
        run(stats, 2, 60);
        expect(stats.snapshot().fps).toBeGreaterThan(0);
        stats.reset();
        expect(stats.snapshot()).toMatchObject({ fps: 0, medianMs: 0, p99Ms: 0, tickRate: 0, skippedPerSecond: 0 });
    });
});
