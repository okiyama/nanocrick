// Builders of protocol replies for tests of the page's side of the channel (no server involved).
import type { Reply, ScrubFrameReply, StatusReply, TableReply } from "../src/host/protocol";
import type { FlockStats } from "../src/sim/module";

export const stat = (n: number, cx = 0, cy = 0, cz = 0, r = 0): FlockStats => ({ n, cx, cy, cz, r });

const fields = {
    tick: 10n,
    epoch: 0n,
    stats: [stat(1, 1, 2, 3, 4), stat(2, 1, 2, 3, 4), stat(3, 1, 2, 3, 4), stat(4, 1, 2, 3, 4), stat(10, 1_000_000, 2_000_000, 3_000_000, 4_000_000)],
    alive: [10, 1, 2, 3] as [number, number, number, number],
    dlqCount: 0n,
    lastDlqReason: 0,
    windowLow: 0n,
    windowHigh: 10n,
    audioDropped: 0n,
    logBase: 0,
    tickMs: 0,
    verifyLine: "",
    stateRootHex: "",
    imageAvailable: false,
    slotCount: 4,
    answers: "tick" as const,
};

/** A `table` reply; `bytes` is a 4-slot table of `fill` bytes. */
export function table(over: Partial<TableReply> = {}, fill = 0): TableReply {
    return { type: "table", ...fields, bytes: new Uint8Array(4 * 64).fill(fill).buffer, audio: [], ...over };
}

export function status(over: Partial<StatusReply> = {}): StatusReply {
    return { type: "status", ...fields, answers: "action", ...over };
}

export function frame(tick: bigint, fill = 0): ScrubFrameReply {
    return { type: "scrubFrame", tick, bytes: new Uint8Array(4 * 64).fill(fill).buffer };
}

export const event = (sourceEntityId: number, soundPatchId = 1) => ({
    tickId: 0n, posXMm: 1, posYMm: 2, posZMm: 3, soundPatchId, pitchOffsetCents: 0, gainMilliDb: 0, flags: 2, sourceEntityId,
});

export type { Reply };
