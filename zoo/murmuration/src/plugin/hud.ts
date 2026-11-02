import type { Resource, System, World } from "@dylanebert/shallot";
import { ZooHost } from "./host";
import { dominant, scheduleAt } from "./palette";
import { timeOfDay } from "./sky";

export interface HudState {
    tick: bigint;
    epoch: bigint;
    /** Alive counts for the entity types 0 (boid), 1 (predator) and 3 (tree). */
    alive: [number, number, number];
    /** Stream index of the ingress log's first record (0 until a barrier trims the log). */
    logBase: number;
    /** Lowercase hexadecimal Merkle root of the live table, 64 characters. */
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
    frameMs: number;
    /** The verify line: the outcome of the last import or restore drill, e.g. `restored epoch 1, replayed 12 records, state_root matches`; empty before any. */
    verifyLine: string;
    /** The scrub tick while scrub mode is active. */
    scrubTick: bigint | undefined;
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
 * The values the DOM overlay shows (NC-ZOO-VIEW-010), read from the module on demand; the state root
 * is recomputed only after an ingest or restore moved the host's version.
 * @spec NC-ZOO-VIEW-010, NC-ZOO-VIEW-024
 */
export function hudState(world: World): HudState {
    const host = world.resource(ZooHost);
    const m = host.module;
    const reason = m?.lastDlqReason?.() ?? 0;
    const name = reason === 0 ? "none" : (DLQ_REASONS[reason] ?? `REASON_${reason}`);
    return {
        tick: m?.currentTick() ?? 0n,
        epoch: m?.epoch() ?? 0n,
        alive: [m?.alive?.(0) ?? 0, m?.alive?.(1) ?? 0, m?.alive?.(3) ?? 0],
        logBase: host.ingressLog.base,
        stateRoot: host.stateRootHex(),
        dlqCount: m?.dlqCount?.() ?? 0n,
        lastDlqReasonName: name,
        lastDlqReason: reason === 0 ? "none" : `${reason} ${name}`,
        windowLow: m?.windowLow?.() ?? 0n,
        windowHigh: m?.currentTick() ?? 0n,
        audioDropped: m?.audioDropped?.() ?? 0n,
        palette: dominant(scheduleAt(world.time.elapsed)).name,
        timeOfDay: timeOfDay(world.time.elapsed),
        frameMs: host.frameMs,
        verifyLine: host.verifyLine,
        scrubTick: host.scrub.active ? host.scrub.tick : undefined,
    };
}

/** The DOM overlay's renderer, installed by {@link hud}. */
export interface HudViewValue {
    render: ((state: HudState) => void) | undefined;
    /** The overlay is shown (hidden when the page loads). */
    visible: boolean;
    /** Show or hide the DOM overlay itself; installed by {@link hud}. */
    apply: ((visible: boolean) => void) | undefined;
}

export const HudView: Resource<HudViewValue> = {
    create: () => ({ render: undefined, visible: false, apply: undefined }),
};

/** Show or hide the HUD. */
export function setHudVisible(world: World, visible: boolean): void {
    const view = world.resource(HudView);
    if (view.visible === visible) return;
    view.visible = visible;
    view.apply?.(visible);
}

/** The keys of the control table (zoo-design.md §8.3) that show a hidden HUD, so an action is never invisible; `KeyH` toggles instead. */
export const HUD_KEYS: ReadonlySet<string> = new Set([
    "Space", "KeyP", "KeyE", "KeyX", "KeyV", "KeyT", "ArrowLeft", "ArrowRight", "Enter", "Escape", "KeyS", "KeyL", "KeyI", "KeyK",
]);

/**
 * `Murmuration/Hud` (draw group): frame time, and the overlay refresh while the HUD is shown; while hidden it does
 * nothing (no state, no Merkle root, no DOM write).
 * @spec NC-ZOO-VIEW-010
 */
export const HudSystem: System = {
    name: "Murmuration/Hud",
    group: "draw",
    update(world) {
        if (!world.resource(HudView).visible) return;
        const host = world.resource(ZooHost);
        const ms = world.time.realDeltaTime * 1000;
        if (Number.isFinite(ms) && ms > 0) host.frameMs = host.frameMs === 0 ? ms : host.frameMs * 0.9 + ms * 0.1;
        world.resource(HudView).render?.(hudState(world));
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
        const row = (label: string, value: string, cls = "") => `<div class="mm-row ${cls}"><span>${label}</span><b>${value}</b></div>`;
        rows.innerHTML =
            (s.scrubTick === undefined
                ? row("tick", String(s.tick))
                : row("scrub tick", `${s.scrubTick} / ${s.tick}`, "mm-scrub")) +
            row("epoch", String(s.epoch)) +
            row("alive", `${s.alive[0]} boids · ${s.alive[1]} pred · ${s.alive[2]} trees`) +
            row("log base", String(s.logBase)) +
            row("rollback window", `[${s.windowLow}, ${s.windowHigh}]`) +
            row("dlq", `${s.dlqCount} · ${s.lastDlqReason}`) +
            row("audio dropped", String(s.audioDropped)) +
            row("palette", s.palette) +
            row("time of day", s.timeOfDay) +
            row("frame", `${s.frameMs.toFixed(1)} ms`);
        rootLine.textContent = `state_root ${s.stateRoot}`;
        verify.textContent = s.verifyLine;
    };
    return () => {
        view.render = undefined;
        view.apply = undefined;
        root.remove();
    };
}
