import { Camera, type Plugin, type World } from "@dylanebert/shallot";
import { attachTexture, RenderingPlugin } from "@dylanebert/shallot/rendering";
import { openGpuApp } from "@dylanebert/shallot/testing/gpu";
import { DirectChannel } from "../src/host/channel";
import type { SimServer } from "../src/host/sim-server";
import { MurmurationConfig, MurmurationPlugin } from "../src/plugin";
import { FIXED_PER_TICK } from "../src/plugin/clock";
import { type ZooHostValue, ZooHost } from "../src/plugin/host";
import { receive } from "../src/plugin/upload";
import type { ZooModule } from "../src/sim/module";

export const FRAME_W = 640;
export const FRAME_H = 360;

export interface Exhibit {
    world: World;
    /** The page's mirror of the sim server's status (its channel, in-flight count, scrub flag, pending audio). */
    host: ZooHostValue;
    /** The sim server behind the same-thread channel: the tests' white-box access to the ingress log and the module. */
    server: SimServer;
    channel: DirectChannel;
    /** The server's one module instance (changes identity across a restore drill). */
    module: () => ZooModule;
    camera: number;
    /**
     * `n` exact fixed ticks (three per sim tick). The same-thread channel answers a request at once, but the plugin takes
     * the replies when its upload system next runs, which fixed ticks alone never do: so the replies are taken after every
     * third fixed tick, as a frame boundary would, and the in-flight rule sees each tick answered. The newest table
     * waits for the next frame to be uploaded.
     */
    ticks(n: number): void;
    dispose(): void;
}

export interface ExhibitOptions {
    /** The genesis stream; an explicit (possibly empty) one replaces the genesis the exhibit generates for its load. */
    genesis?: Uint8Array;
    /** The entity capacity `nz_create` is given; a value `nz_create` refuses leaves the exhibit without a scene. */
    slotCount?: number;
    /** The boids and bugs of the generated genesis (defaults: 4,096 and 512, reduced to fit the slots). */
    boids?: number;
    bugs?: number;
    /** Attach a 640x360 texture to the exhibit's camera (default); a run without a scene has no camera to attach it to. */
    capture?: boolean;
}

/**
 * Open the exhibit headlessly through the same-thread channel: `MurmurationPlugin` plus a capture plugin that
 * attaches a 640x360 texture to the exhibit's (single) camera.
 */
export async function openExhibit(options: ExhibitOptions = {}): Promise<Exhibit> {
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
        plugins: options.capture === false ? [MurmurationPlugin] : [MurmurationPlugin, Capture],
        setup: (world) => {
            const config = world.resource(MurmurationConfig);
            config.host = "direct";
            if (options.genesis) config.genesis = options.genesis;
            if (options.slotCount !== undefined) config.slotCount = options.slotCount;
            if (options.boids !== undefined) config.boids = options.boids;
            if (options.bugs !== undefined) config.bugs = options.bugs;
        },
    });
    const world = app.world;
    const host = world.resource(ZooHost);
    const channel = host.channel as DirectChannel;
    return {
        world,
        host,
        server: channel.server,
        channel,
        module: () => channel.server.module as ZooModule,
        camera: out.camera,
        ticks(n) {
            for (let i = 0; i < n; i++) {
                world.tick();
                if (world.time.fixedTick % FIXED_PER_TICK === 0) receive(world);
            }
        },
        dispose: () => app.dispose(),
    };
}

/** Run `fn` on a fresh exhibit and always dispose it. */
export async function withExhibit<T>(fn: (x: Exhibit) => T | Promise<T>, options: ExhibitOptions = {}): Promise<T> {
    const x = await openExhibit(options);
    try {
        return await fn(x);
    } finally {
        x.dispose();
    }
}
