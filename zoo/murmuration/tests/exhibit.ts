import { Camera, type Plugin, type World } from "@dylanebert/shallot";
import { attachTexture, RenderingPlugin } from "@dylanebert/shallot/rendering";
import { openGpuApp } from "@dylanebert/shallot/testing/gpu";
import { MurmurationConfig, MurmurationPlugin } from "../src/plugin";
import { type ZooHostValue, ZooHost } from "../src/plugin/host";
import type { ZooModule } from "../src/sim/module";

export const FRAME_W = 640;
export const FRAME_H = 360;

export interface Exhibit {
    world: World;
    host: ZooHostValue;
    /** The exhibit's one module instance (changes identity across a restore drill). */
    module: () => ZooModule;
    camera: number;
    /** `n` exact fixed ticks (three per sim tick). */
    ticks(n: number): void;
    dispose(): void;
}

/**
 * Open the exhibit headlessly: `MurmurationPlugin` plus a capture plugin that attaches a
 * 640x360 texture to the exhibit's (single) camera.
 */
export async function openExhibit(options: { genesis?: Uint8Array } = {}): Promise<Exhibit> {
    const out = { camera: 0 };
    const Capture: Plugin = {
        name: "MurmurationCapture",
        dependencies: [RenderingPlugin, MurmurationPlugin],
        initialize(world) {
            out.camera = world.only([Camera]);
            attachTexture(world, out.camera, { width: FRAME_W, height: FRAME_H });
        },
    };
    const app = await openGpuApp({
        plugins: [MurmurationPlugin, Capture],
        // an explicit (possibly empty) genesis replaces the exhibit's default public/genesis.bin
        setup: options.genesis ? (world) => void (world.resource(MurmurationConfig).genesis = options.genesis) : undefined,
    });
    const world = app.world;
    const host = world.resource(ZooHost);
    return {
        world,
        host,
        module: () => host.module as ZooModule,
        camera: out.camera,
        ticks(n) {
            for (let i = 0; i < n; i++) world.tick();
        },
        dispose: () => app.dispose(),
    };
}

/** Run `fn` on a fresh exhibit and always dispose it. */
export async function withExhibit<T>(fn: (x: Exhibit) => T | Promise<T>, options: { genesis?: Uint8Array } = {}): Promise<T> {
    const x = await openExhibit(options);
    try {
        return await fn(x);
    } finally {
        x.dispose();
    }
}
