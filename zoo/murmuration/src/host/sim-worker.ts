// The browser's host of the sim server: a module Web Worker (zoo-design.md §8.1). Every message from the page is a
// request, served in arrival order; every reply is posted back with its byte payload transferred, so a table crosses as
// a copy the page owns. The wasm module loads asynchronously; requests that arrive meanwhile wait for it, in order.
// @spec NC-ZOO-VIEW-015
import { type Reply, type Request, transferables } from "./protocol";
import { SimServer } from "./sim-server";

function post(replies: readonly Reply[]): void {
    for (const reply of replies) self.postMessage(reply, { transfer: transferables(reply) });
}

const ready = SimServer.load();
// a module that cannot load is a fatal error for the page; each request that follows gets no further reply
ready.catch((error: unknown) => post([{ type: "fatal", message: error instanceof Error ? error.message : String(error) }]));

self.onmessage = (event: MessageEvent<Request>) => {
    const request = event.data;
    void ready.then(
        (server) => post(server.handle(request)),
        () => {},
    );
};
