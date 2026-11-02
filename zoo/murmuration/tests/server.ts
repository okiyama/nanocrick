// Drive the sim server directly (no channel, no GPU): the request/reply protocol of zoo-design.md §8.1.
import { SimServer } from "../src/host/sim-server";
import type { AirPoint, Reply, Request, StatusReply, TableReply } from "../src/host/protocol";
import { PureModule } from "../src/sim/module";
import { decodeAll, type Rec } from "./records";
import { genesisBytes } from "./helpers";

/** Slot count of the default load (`genesisBytes()`). */
export const SLOTS = 8192;
/** An air point over the hill, in micrometres: 8 m east, 2 m north, 9 m up. */
export const AIR: AirPoint = { x: 8_388_608, y: 2_097_152, z: 9_437_184 };

export interface Booted {
    server: SimServer;
    /** The replies to `create`. */
    created: Reply[];
    /** Send one request and return its replies. */
    send(request: Request): Reply[];
    /** `n` `tick` requests; the replies of all of them. */
    tick(n: number): Reply[];
}

/** A server over `slots` slots with `genesis` (the default load's by default) already created. */
export async function boot(options: { slots?: number; genesis?: Uint8Array } = {}): Promise<Booted> {
    const server = await SimServer.load();
    const genesis = options.genesis ?? genesisBytes();
    const send = (request: Request) => server.handle(request);
    const created = send({ type: "create", slotCount: options.slots ?? SLOTS, genesis: genesis.slice().buffer });
    return {
        server,
        created,
        send,
        tick(n) {
            const replies: Reply[] = [];
            for (let i = 0; i < n; i++) replies.push(...send({ type: "tick" }));
            return replies;
        },
    };
}

/** A genesis stream for a small capacity, from the page module's generator. */
export async function smallGenesis(slots: number, boids: number): Promise<Uint8Array> {
    const page = await PureModule.load();
    return page.gen(7n, slots, boids, 0, 0n, 40n, true);
}

export function tables(replies: readonly Reply[]): TableReply[] {
    return replies.filter((r): r is TableReply => r.type === "table");
}
export function statuses(replies: readonly Reply[]): StatusReply[] {
    return replies.filter((r): r is StatusReply => r.type === "status");
}
export function only<T extends Reply["type"]>(replies: readonly Reply[], type: T): Extract<Reply, { type: T }> {
    const found = replies.filter((r) => r.type === type);
    if (found.length !== 1) throw new Error(`expected exactly one ${type} reply, got [${replies.map((r) => r.type).join(", ")}]`);
    return found[0] as Extract<Reply, { type: T }>;
}

export const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");

/** The records the server logged after the first `from` entries, decoded. */
export function logged(server: SimServer, from: number): Rec[] {
    return decodeAll(server.ingressLog.bytes(), from);
}
