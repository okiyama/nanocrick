// The two channels between the page and the sim server (zoo-design.md §8.1): the same requests and replies, carried by
// `postMessage` to a Web Worker or by a direct call to a server in the page. Replies queue until the plugin's upload
// system takes them.
// @spec NC-ZOO-VIEW-015, NC-ZOO-CONF-009
import { type Reply, type Request, transferables } from "./protocol";
import { SimServer } from "./sim-server";

/** Where the sim server runs: in a Web Worker, or in the page (the headless tests' host and the fallback). */
export type HostKind = "worker" | "direct";

export interface SimChannel {
    /** Hand the server a request. Byte payloads pass to the server: the sender must not use them afterwards. */
    send(request: Request): void;
    /** The replies that arrived since the last call, oldest first. */
    drain(): Reply[];
    /** Resolves once a reply is queued (at once when one already is). */
    ready(): Promise<void>;
    close(): void;
}

/** Resolves the promises of callers waiting for a reply. */
class Waiters {
    private pending: (() => void)[] = [];
    wait(): Promise<void> {
        return new Promise((resolve) => this.pending.push(resolve));
    }
    wake(): void {
        const waiting = this.pending;
        this.pending = [];
        for (const resolve of waiting) resolve();
    }
}

/**
 * The same-thread channel: `send` serves the request at once and queues the replies. The server is exposed for white-box
 * tests (the module, the ingress log).
 */
export class DirectChannel implements SimChannel {
    readonly server: SimServer;
    private queue: Reply[] = [];
    private readonly waiters = new Waiters();
    private closed = false;

    constructor(server: SimServer) {
        this.server = server;
    }

    send(request: Request): void {
        if (this.closed) return;
        const replies = this.server.handle(request);
        if (replies.length === 0) return;
        this.queue.push(...replies);
        this.waiters.wake();
    }

    drain(): Reply[] {
        const out = this.queue;
        this.queue = [];
        return out;
    }

    ready(): Promise<void> {
        return this.queue.length > 0 ? Promise.resolve() : this.waiters.wait();
    }

    close(): void {
        this.closed = true;
        this.queue = [];
        this.waiters.wake();
    }
}

/** The worker channel: the server runs in a module Web Worker built from `sim-worker.ts`. Throws when no Worker can be constructed. */
export class WorkerChannel implements SimChannel {
    private readonly worker: Worker;
    private queue: Reply[] = [];
    private readonly waiters = new Waiters();
    private closed = false;

    constructor() {
        this.worker = new Worker(new URL("./sim-worker.ts", import.meta.url), { type: "module" });
        this.worker.onmessage = (event: MessageEvent<Reply>) => {
            this.queue.push(event.data);
            this.waiters.wake();
        };
        // a worker that fails to load or throws outside a request: the page cannot recover, it is told
        this.worker.onerror = (event: ErrorEvent) => {
            this.queue.push({ type: "fatal", message: `the sim worker failed: ${event.message || "unknown error"}` });
            this.waiters.wake();
        };
    }

    send(request: Request): void {
        if (this.closed) return;
        this.worker.postMessage(request, { transfer: transferables(request) });
    }

    drain(): Reply[] {
        const out = this.queue;
        this.queue = [];
        return out;
    }

    ready(): Promise<void> {
        return this.queue.length > 0 ? Promise.resolve() : this.waiters.wait();
    }

    close(): void {
        this.closed = true;
        this.worker.terminate();
        this.queue = [];
        this.waiters.wake();
    }
}

/** The host a page uses when none is configured: a Web Worker where the browser has one. */
export function defaultHost(): HostKind {
    return typeof Worker !== "undefined" ? "worker" : "direct";
}

/**
 * Open the channel of `kind`. A Worker that cannot be constructed falls back to the same-thread channel, which loads
 * the module in the page.
 * @spec NC-ZOO-VIEW-015
 */
export async function openChannel(kind: HostKind): Promise<SimChannel> {
    if (kind === "worker") {
        try {
            return new WorkerChannel();
        } catch {
            // no usable Worker: the same-thread channel runs the same server in the page
        }
    }
    return new DirectChannel(await SimServer.load());
}

/** Wait for the first `table` or `fatal` reply (the answer to `create`); other replies that arrive first are dropped. */
export async function firstReply(channel: SimChannel): Promise<Reply> {
    for (;;) {
        for (const reply of channel.drain()) if (reply.type === "table" || reply.type === "fatal") return reply;
        await channel.ready();
    }
}
