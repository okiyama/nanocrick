// The requests the page sends the sim server and the replies it gets back (zoo-design.md §8.1). The same messages
// travel by `postMessage` on the worker channel and by a direct call on the same-thread channel. Byte payloads are
// `ArrayBuffer`s whose ownership passes to the receiver (transferred on the worker channel, never a view over the
// module's memory). Plain data only: structured-cloneable, no DOM and no GPU.
// @spec NC-ZOO-VIEW-015
import type { AudioEvent, FlockStats } from "../sim/module";

/** A simulation position in integer micrometres: `x`, `y` horizontal, `z` altitude (the pointer's air point, §8.3). */
export interface AirPoint {
    x: number;
    y: number;
    z: number;
}

/** The key actions of §8.3 that issue commands at the air point. */
export type ActionKind = "spawnBoids" | "spawnPredator" | "pulse" | "despawnPredators" | "poison";

/** The time-scrub operations of §8.6; `late` carries the air point that picks the boid. */
export type ScrubOp = "enter" | "left" | "right" | "exit" | "late";

/** Page to server. */
export type Request =
    | { type: "create"; slotCount: number; /** the genesis ingress stream, whole 128-byte records */ genesis: ArrayBuffer }
    | { type: "tick" }
    | { type: "action"; kind: ActionKind; airPoint: AirPoint }
    | { type: "scrub"; op: ScrubOp; airPoint?: AirPoint }
    | { type: "hud"; shown: boolean }
    | { type: "exportImage" }
    | { type: "exportIngress" }
    | { type: "import"; bytes: ArrayBuffer }
    | { type: "drill" }
    | { type: "destroy" };

export type RequestType = Request["type"];

/** The five flock statistics of a table: species `0..3`, then all birds. */
export const ALL_BIRDS = 4;

/** What a `table` and a `status` reply say about the simulation, after the request they answer. */
export interface StatusFields {
    /** The request this reply answers. A `table` that answers a `tick` frees one place of the in-flight window. */
    answers: RequestType;
    tick: bigint;
    epoch: bigint;
    /** Species `0..3` and all birds (index {@link ALL_BIRDS}). */
    stats: readonly FlockStats[];
    /** Alive counts for the entity types 0 (boid), 1 (predator), 2 (bug) and 3 (tree). */
    alive: readonly [number, number, number, number];
    dlqCount: bigint;
    lastDlqReason: number;
    windowLow: bigint;
    windowHigh: bigint;
    audioDropped: bigint;
    /** Stream index of the ingress log's first record. */
    logBase: number;
    /** Milliseconds the ingests of a `tick` request took; `0` for any other request. */
    tickMs: number;
    /** The outcome of the last import or restore drill. */
    verifyLine: string;
    /** Lowercase hexadecimal Merkle root of the live table; empty while the HUD is hidden. */
    stateRootHex: string;
    /** A committed image exists (the first `CHECKPOINT` commits one). */
    imageAvailable: boolean;
    slotCount: number;
}

/** The live table after the request, with the audio events drained since the previous reply. */
export interface TableReply extends StatusFields {
    type: "table";
    bytes: ArrayBuffer;
    audio: AudioEvent[];
}

/** The status without the bytes and the audio events: the live table did not change. */
export interface StatusReply extends StatusFields {
    type: "status";
}

/** Ring slot `tick mod 64` for the scrub; the page shows it in both halves of the slot buffer. */
export interface ScrubFrameReply {
    type: "scrubFrame";
    tick: bigint;
    bytes: ArrayBuffer;
}

/** A file for the viewer to save: the committed image or the ingress log. */
export interface FileReply {
    type: "file";
    name: string;
    bytes: ArrayBuffer;
}

/** The simulation cannot continue (`nz_create` returned 0, the wasm failed to load, a trap): the page shows the message and sends nothing more. */
export interface FatalReply {
    type: "fatal";
    message: string;
}

/** Server to page. */
export type Reply = TableReply | StatusReply | ScrubFrameReply | FileReply | FatalReply;

/** The `ArrayBuffer`s of a request or reply, for a `postMessage` transfer list. */
export function transferables(message: Request | Reply): ArrayBuffer[] {
    switch (message.type) {
        case "create":
            return [message.genesis];
        case "import":
        case "table":
        case "scrubFrame":
        case "file":
            return [message.bytes];
        default:
            return [];
    }
}
