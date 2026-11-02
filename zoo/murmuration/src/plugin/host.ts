import type { Resource } from "@dylanebert/shallot";
import type { SimChannel } from "../host/channel";
import type { Request, StatusFields, StatusReply, TableReply } from "../host/protocol";
import type { AudioEvent, PureModule } from "../sim/module";

/** Scrub mode (zoo-design.md §8.6): while active the clock sends no `tick` and the world shows ring slot `tick`. */
export interface ScrubState {
    active: boolean;
    tick: bigint;
}

/**
 * The page's mirror of the sim server (zoo-design.md §8.1): the last status it reported, the channel to it, the counters
 * of the in-flight window and of the sim ticks completed, and the page module. Nothing here is a simulation: a page that
 * wants a state-derived number reads it from the mirror.
 * @spec NC-ZOO-VIEW-015, NC-ZOO-VIEW-016
 */
export interface ZooHostValue {
    /** The channel to the sim server (a Web Worker, or the server in the page); set by the plugin. */
    channel: SimChannel | undefined;
    /** The page module: `nz_ground_z` and `nz_gen` without a simulation. The page never holds an instance. */
    pageModule: PureModule | undefined;
    /** Camera entity the pointer ray is cast from (set by the plugin). */
    camera: number;
    /** The last `table` or `status` reply, without its bytes and audio events: the only state-derived numbers the page holds. */
    status: StatusFields | undefined;
    /** The time the server measured for the ingests of the last `tick` request, milliseconds. */
    tickMs: number;
    /** Tick requests sent whose `table` has not arrived. */
    inFlight: number;
    /** Fixed ticks on which no `tick` was sent because the in-flight window was full (cumulative). */
    skippedTicks: number;
    /** Tables that answered a `tick` (cumulative): the achieved sim tick rate is read from its growth. */
    ticksDone: number;
    scrub: ScrubState;
    /** The HUD is shown, as last told to the server. */
    hudShown: boolean;
    /** Audio events reported by replies and not yet played. */
    audio: AudioEvent[];
    /** The message of a `fatal` reply: the page shows it on the HUD and sends no further request. */
    fatal: string | undefined;

    /** Hand the request to the channel, counting a `tick` in flight; nothing is sent after a fatal reply. */
    send(request: Request): void;
    /** Take a `table` or `status` reply into the mirror: the status, the counters, the audio events. */
    take(reply: TableReply | StatusReply): void;
}

/** The status fields of a reply, copied one by one so that no byte payload stays reachable from the mirror. */
function statusOf(r: StatusFields): StatusFields {
    return {
        answers: r.answers,
        tick: r.tick,
        epoch: r.epoch,
        stats: r.stats,
        alive: r.alive,
        dlqCount: r.dlqCount,
        lastDlqReason: r.lastDlqReason,
        windowLow: r.windowLow,
        windowHigh: r.windowHigh,
        audioDropped: r.audioDropped,
        logBase: r.logBase,
        tickMs: r.tickMs,
        verifyLine: r.verifyLine,
        stateRootHex: r.stateRootHex,
        imageAvailable: r.imageAvailable,
        slotCount: r.slotCount,
    };
}

class Host implements ZooHostValue {
    channel: SimChannel | undefined;
    pageModule: PureModule | undefined;
    camera = -1;
    status: StatusFields | undefined;
    tickMs = 0;
    inFlight = 0;
    skippedTicks = 0;
    ticksDone = 0;
    readonly scrub: ScrubState = { active: false, tick: 0n };
    hudShown = false;
    audio: AudioEvent[] = [];
    fatal: string | undefined;

    /** @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-015 */
    send(request: Request): void {
        if (this.fatal !== undefined || !this.channel) return;
        if (request.type === "tick") this.inFlight += 1;
        this.channel.send(request);
    }

    take(reply: TableReply | StatusReply): void {
        this.status = statusOf(reply);
        if (reply.answers === "tick") {
            this.inFlight = Math.max(0, this.inFlight - 1);
            this.ticksDone += 1;
            this.tickMs = reply.tickMs;
        }
        if (reply.type !== "table") return;
        for (const event of reply.audio) this.audio.push(event);
        // an import or a restore drill that took effect ended the scrub on the server
        if (reply.answers === "import" || reply.answers === "drill") this.scrub.active = false;
    }
}

/** Per-world mirror of the sim server's status, with the channel to it and the page module. */
export const ZooHost: Resource<ZooHostValue> = {
    create: () => new Host(),
};
