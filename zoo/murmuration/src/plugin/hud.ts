import type { Resource, System, World } from "@dylanebert/shallot";
import { CameraView, FLOCK_NAMES } from "./camera";
import { type FrameSnapshot, FrameStats } from "./frame-stats";
import { ZooHost } from "./host";
import { dominant, scheduleAt } from "./palette";
import { timeOfDay } from "./sky";
import { presentationTime } from "./upload";

export interface HudState {
    tick: bigint;
    epoch: bigint;
    /** Alive counts for the entity types 0 (boid), 1 (predator), 2 (bug) and 3 (tree). */
    alive: [number, number, number, number];
    /** Alive boids per species: starlings, swifts, finches, gulls (the flock statistics' counts, `zoo-design.md` §8.4). */
    species: [number, number, number, number];
    /** The name of the flock the camera follows (`all birds`, `starlings`, `swifts`, `finches` or `gulls`, `zoo-design.md` §8.8). */
    following: string;
    /** Stream index of the ingress log's first record (0 until a barrier trims the log). */
    logBase: number;
    /** Lowercase hexadecimal Merkle root of the live table, 64 characters; empty until the server reports one (it computes none while the HUD is hidden). */
    stateRoot: string;
    dlqCount: bigint;
    /** The last dead-letter reason's name (`POISON_MARKED`), or `none`. */
    lastDlqReasonName: string;
    /** The last dead-letter reason as number and name (`1 POISON_MARKED`), or `none`. */
    lastDlqReason: string;
    windowLow: bigint;
    windowHigh: bigint;
    audioDropped: bigint;
    /** The current palette's name (`sunset`, ...), NC-ZOO-VIEW-010 / NC-ZOO-VIEW-017. */
    palette: string;
    /** The sky clock's time of day as `hh:mm`, dawn at `06:00` (NC-ZOO-VIEW-010 / NC-ZOO-VIEW-024). */
    timeOfDay: string;
    slotCount: number;
    /** The frame statistics (zoo-design.md §8.4): frames per second with its band, the median and 99th-percentile frame time, the achieved sim tick rate and the skipped ticks over the last second. */
    frame: FrameSnapshot;
    /** Milliseconds the server measured for the ingests of its last `tick` request. */
    tickMs: number;
    /** The verify line: the outcome of the last import or restore drill, e.g. `restored epoch 1, replayed 12 records, state_root matches`; empty before any. */
    verifyLine: string;
    /** The scrub tick while scrub mode is active. */
    scrubTick: bigint | undefined;
    /** The message of the server's fatal reply, when it sent one. */
    fatal: string | undefined;
}

/** `dlq_reason` names (nanocrick_abi.h `nc_dlq_reason`). */
export const DLQ_REASONS = [
    "NONE",
    "POISON_MARKED",
    "UNKNOWN_STATUS",
    "UNEXPECTED_STATUS",
    "CRC_MISMATCH",
    "RESERVED_NONZERO",
    "UNKNOWN_LAYOUT",
    "LAYOUT_MISMATCH",
    "DOMAIN_OUT_OF_RANGE",
    "BARRIER_REGRESSION",
    "MALFORMED_CONTROL",
    "OPERATOR_REJECT",
    "OPERATOR_TRAP",
    "OPERATOR_PROTOCOL",
] as const;

/**
 * The values the DOM overlay shows (NC-ZOO-VIEW-010), read from the page's mirror of the server's last reply, the
 * presentation clocks and the frame statistics.
 * @spec NC-ZOO-VIEW-010, NC-ZOO-VIEW-024
 */
export function hudState(world: World): HudState {
    const host = world.resource(ZooHost);
    const status = host.status;
    const reason = status?.lastDlqReason ?? 0;
    const name = reason === 0 ? "none" : (DLQ_REASONS[reason] ?? `REASON_${reason}`);
    const time = presentationTime(world);
    return {
        tick: status?.tick ?? 0n,
        epoch: status?.epoch ?? 0n,
        alive: status ? [status.alive[0], status.alive[1], status.alive[2], status.alive[3]] : [0, 0, 0, 0],
        species: status ? [status.stats[0]!.n, status.stats[1]!.n, status.stats[2]!.n, status.stats[3]!.n] : [0, 0, 0, 0],
        following: world.resource(CameraView).following.name,
        logBase: status?.logBase ?? 0,
        stateRoot: status?.stateRootHex ?? "",
        dlqCount: status?.dlqCount ?? 0n,
        lastDlqReasonName: name,
        lastDlqReason: reason === 0 ? "none" : `${reason} ${name}`,
        windowLow: status?.windowLow ?? 0n,
        windowHigh: status?.windowHigh ?? 0n,
        audioDropped: status?.audioDropped ?? 0n,
        palette: dominant(scheduleAt(time)).name,
        timeOfDay: timeOfDay(time),
        slotCount: status?.slotCount ?? 0,
        frame: world.resource(HudView).stats.snapshot(),
        tickMs: host.tickMs,
        verifyLine: status?.verifyLine ?? "",
        scrubTick: host.scrub.active ? host.scrub.tick : undefined,
        fatal: host.fatal,
    };
}

/** The DOM overlay's renderer, installed by {@link hud}. */
export interface HudViewValue {
    render: ((state: HudState) => void) | undefined;
    /** The overlay is shown (hidden when the page loads). */
    visible: boolean;
    /** Show or hide the DOM overlay itself; installed by {@link hud}. */
    apply: ((visible: boolean) => void) | undefined;
    /** The frame statistics: fed only while the HUD is shown, and started afresh when it is shown. */
    stats: FrameStats;
}

export const HudView: Resource<HudViewValue> = {
    create: () => ({ render: undefined, visible: false, apply: undefined, stats: new FrameStats() }),
};

/** Show or hide the HUD, and tell the sim server whether it is shown (it computes the `state_root` only for a shown HUD). */
export function setHudVisible(world: World, visible: boolean): void {
    const view = world.resource(HudView);
    if (view.visible === visible) return;
    view.visible = visible;
    if (visible) view.stats.reset();
    view.apply?.(visible);
    const host = world.resource(ZooHost);
    host.hudShown = visible;
    host.send({ type: "hud", shown: visible });
}

/** The keys of the control table (zoo-design.md §8.3) that show a hidden HUD, so an action is never invisible; `KeyH` toggles instead. */
export const HUD_KEYS: ReadonlySet<string> = new Set([
    "Space", "KeyP", "KeyE", "KeyX", "KeyV", "KeyT", "ArrowLeft", "ArrowRight", "Enter", "Escape", "KeyS", "KeyL", "KeyI", "KeyK",
]);

/**
 * `Murmuration/Hud` (draw group): while the HUD is shown, the frame statistics take the frame and the overlay is refreshed;
 * while hidden it does nothing (no statistic, no DOM write, and the server computes no Merkle root).
 * @spec NC-ZOO-VIEW-010
 */
export const HudSystem: System = {
    name: "Murmuration/Hud",
    group: "draw",
    update(world) {
        const view = world.resource(HudView);
        if (!view.visible) return;
        const host = world.resource(ZooHost);
        view.stats.frame(world.time.rawDeltaTime, host.ticksDone, host.skippedTicks);
        view.render?.(hudState(world));
    },
};

const STYLE = `
.mm-hud { position:absolute; inset:0; pointer-events:none; color:#d8e4ff; font:12px/1.5 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace; text-shadow:0 1px 3px #000; }
.mm-panel { position:absolute; background:rgba(8,12,24,.62); border:1px solid rgba(120,160,255,.22); border-radius:6px; padding:10px 12px; backdrop-filter:blur(6px); }
.mm-stats { left:14px; top:14px; min-width:260px; }
.mm-legend { right:14px; bottom:14px; text-align:right; color:#9fb2d8; }
.mm-title { font-weight:600; letter-spacing:.14em; text-transform:uppercase; color:#8fc2ff; margin-bottom:6px; }
.mm-row { display:flex; justify-content:space-between; gap:18px; }
.mm-row b { font-weight:500; color:#fff; font-variant-numeric:tabular-nums; }
.mm-root { word-break:break-all; color:#7fe3c4; font-size:10px; line-height:1.3; margin:4px 0; }
.mm-verify { margin-top:6px; color:#ffd479; min-height:1.5em; }
.mm-fatal { color:#ff6b6b; font-weight:600; }
.mm-scrub { color:#ff9d6b; font-weight:600; }
.mm-legend kbd { color:#fff; background:rgba(255,255,255,.1); border-radius:3px; padding:0 4px; font:inherit; }
`;

export const LEGEND: [string, string][] = [
    ["Space", "spawn 64 boids"],
    ["P", "spawn a predator"],
    ["E", "pulse nearest boid"],
    ["X", "despawn predators"],
    ["V", "poison record (DLQ)"],
    ["T  ← →  Enter  Esc", "time scrub, late command"],
    ["S / L", "save / load savepoint"],
    ["I", "save ingress log"],
    ["K", "restore drill"],
    ["H", "show / hide this HUD"],
];

/** One line of the HUD: a label, its value, and an optional class. */
export interface HudRow {
    label: string;
    value: string;
    cls?: string;
}

/**
 * The lines of the HUD's panel, top to bottom, for a state (NC-ZOO-VIEW-010): the tick, the epoch, the alive counts per type
 * and per bird species, the flock the camera follows, the slots, the log base, the rollback window, the DLQ, the audio drops, the
 * palette, the sky clock's time of day and the frame statistics.
 * @spec NC-ZOO-VIEW-010, NC-ZOO-VIEW-011
 */
export function hudRows(s: HudState): HudRow[] {
    const f = s.frame;
    const [starlings, swifts, finches, gulls] = s.species;
    return [
        s.scrubTick === undefined
            ? { label: "tick", value: String(s.tick) }
            : { label: "scrub tick", value: `${s.scrubTick} / ${s.tick}`, cls: "mm-scrub" },
        { label: "epoch", value: String(s.epoch) },
        { label: "alive", value: `${s.alive[0]} boids · ${s.alive[1]} pred · ${s.alive[2]} bugs · ${s.alive[3]} trees` },
        { label: "birds", value: `${starlings} ${FLOCK_NAMES[0]} · ${swifts} ${FLOCK_NAMES[1]} · ${finches} ${FLOCK_NAMES[2]} · ${gulls} ${FLOCK_NAMES[3]}` },
        { label: "following", value: s.following },
        { label: "slots", value: String(s.slotCount) },
        { label: "log base", value: String(s.logBase) },
        { label: "rollback window", value: `[${s.windowLow}, ${s.windowHigh}]` },
        { label: "dlq", value: `${s.dlqCount} · ${s.lastDlqReason}` },
        { label: "audio dropped", value: String(s.audioDropped) },
        { label: "palette", value: s.palette },
        { label: "time of day", value: s.timeOfDay },
        { label: "fps", value: `${f.fps} · ${f.band}` },
        { label: "frame time", value: `${f.medianMs.toFixed(1)} ms med · ${f.p99Ms.toFixed(1)} ms p99` },
        { label: "server tick", value: `${s.tickMs.toFixed(2)} ms` },
        { label: "sim rate", value: `${f.tickRate.toFixed(0)} /s · ${f.skippedPerSecond} skipped` },
    ];
}

/**
 * DOM overlay for `runApp({ ui })`: plain DOM, refreshed by the `Murmuration/Hud` draw system.
 * @spec NC-ZOO-VIEW-010
 */
export function hud(container: HTMLElement, world: World): () => void {
    const root = document.createElement("div");
    root.className = "mm-hud";
    root.innerHTML =
        `<style>${STYLE}</style>` +
        `<div class="mm-panel mm-stats"><div class="mm-title">murmuration</div><div data-mm="rows"></div>` +
        `<div class="mm-root" data-mm="root"></div><div class="mm-verify" data-mm="verify"></div></div>` +
        `<div class="mm-panel mm-legend">${LEGEND.map(([k, v]) => `<div><kbd>${k}</kbd> ${v}</div>`).join("")}</div>`;
    container.append(root);
    const rows = root.querySelector<HTMLElement>('[data-mm="rows"]')!;
    const rootLine = root.querySelector<HTMLElement>('[data-mm="root"]')!;
    const verify = root.querySelector<HTMLElement>('[data-mm="verify"]')!;

    const view = world.resource(HudView);
    view.apply = (visible) => void (root.style.display = visible ? "" : "none");
    view.apply(view.visible);
    view.render = (s) => {
        const row = ({ label, value, cls = "" }: HudRow) => `<div class="mm-row ${cls}"><span>${label}</span><b>${value}</b></div>`;
        rows.innerHTML = hudRows(s).map(row).join("");
        rootLine.textContent = `state_root ${s.stateRoot}`;
        verify.textContent = s.fatal === undefined ? s.verifyLine : `fatal: ${s.fatal}`;
        verify.classList.toggle("mm-fatal", s.fatal !== undefined);
    };
    return () => {
        view.render = undefined;
        view.apply = undefined;
        root.remove();
    };
}
