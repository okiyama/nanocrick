import { shallot } from "@dylanebert/shallot/vite";

export default {
    plugins: [shallot()],
    // the sim server's Web Worker (src/host/sim-worker.ts) is a module worker: it loads the wasm module with a dynamic import
    worker: { format: "es" },
};
