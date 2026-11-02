import type { Plugin, Resource } from "@dylanebert/shallot";
import { StandardAudioPlugin } from "@dylanebert/shallot/standard/audio";
import { BloomPlugin, FogPlugin, SkyPlugin } from "@dylanebert/shallot/extras";
import { MaterialPlugin } from "@dylanebert/shallot/standard/rendering";
import * as d from "typegpu/data";
import { defaultHost, firstReply, type HostKind, openChannel } from "../host/channel";
import { CONSTS } from "../sim/consts";
import { eyeGround } from "./camera";
import { PureModule, SLOT_BYTES } from "../sim/module";
import { AudioSystem, registerPatches } from "./audio";
import { resolveCapacity } from "./capacity";
import { MurmurationClockPlugin } from "./clock";
import { commandsSystem } from "./commands";
import { ZooHost } from "./host";
import { HudSystem } from "./hud";
import { CameraSystem, CameraView, openingRig } from "./camera-system";
import { BirdMaterial, BugMaterial, FlowerMaterial, TreeMaterial } from "./material";
import { atmosphere, instanceSets, park, surround } from "./scene";
import { SkySystem } from "./sky-system";
import { fail, UploadState, UploadSystem, writeBoth } from "./upload";

export { hud } from "./hud";

/** The seed of the page's genesis (zoo-design.md §8.3): the bytes `nc-zoo gen --seed 7 ... --genesis-only` writes. */
export const GENESIS_SEED = 7n;

export interface MurmurationConfigValue {
    /** Entity capacity `nz_create` is given; absent: the page's `slots` query parameter, else 8,192. */
    slotCount: number | undefined;
    /** Boids and bugs of the generated genesis; absent: the `boids` and `bugs` query parameters, else 4,096 and 512 (fitted into the slots). */
    boids: number | undefined;
    bugs: number | undefined;
    /** An explicit genesis ingress stream (a headless test's); absent, the plugin generates one with the page module. */
    genesis: Uint8Array | undefined;
    /**
     * Where the sim server runs: in a Web Worker (the default where the browser has one) or in the page through the
     * same-thread channel (the default elsewhere, and what headless tests set). A Worker that cannot be constructed
     * falls back to the page.
     */
    host: HostKind;
}

/** Page-to-plugin configuration; fill it before the plugins initialize (`runApp({ setup })`). */
export const MurmurationConfig: Resource<MurmurationConfigValue> = {
    create: () => ({ slotCount: undefined, boids: undefined, bugs: undefined, genesis: undefined, host: defaultHost() }),
};

/** The page's URL query (`?boids=N&bugs=M&slots=S`) when a window exists, else none (a headless run). */
function pageQuery(): string {
    return typeof window !== "undefined" ? window.location.search : "";
}

/**
 * The murmuration exhibit (zoo-design.md §8): the page module and the channel to the sim server (which owns the wasm
 * simulation and its ingress log), the slot buffer upload, the material, the input, audio and HUD systems.
 * @spec NC-ZOO-VIEW-007, NC-ZOO-VIEW-014, NC-ZOO-VIEW-015, NC-ZOO-VIEW-020, NC-ZOO-VIEW-023, NC-ZOO-VIEW-024
 */
export const MurmurationPlugin: Plugin = {
    name: "Murmuration",
    recovery: "stateless",
    dependencies: [
        MaterialPlugin(BirdMaterial),
        MaterialPlugin(BugMaterial),
        MaterialPlugin(TreeMaterial),
        MaterialPlugin(FlowerMaterial),
        SkyPlugin,
        FogPlugin,
        BloomPlugin,
        StandardAudioPlugin,
        MurmurationClockPlugin,
    ],
    systems: [commandsSystem(), UploadSystem, CameraSystem, SkySystem, AudioSystem, HudSystem],
    async initialize(world) {
        const config = world.resource(MurmurationConfig);
        const host = world.resource(ZooHost);
        // the page module: the wasm module without a simulation, for every ground height and the genesis
        const page = await PureModule.load();
        host.pageModule = page;

        // the load: the URL's boids, bugs and slots (a headless host's configuration wins), fitted into the slots; the genesis is the
        // page module's generator over it, the bytes `nc-zoo gen --seed 7 --genesis-only` writes (NC-ZOO-VIEW-014)
        const load = resolveCapacity({ slots: config.slotCount, boids: config.boids, bugs: config.bugs }, pageQuery());
        const genesis = config.genesis ?? page.gen(GENESIS_SEED, load.slots, load.boids, load.bugs, 0n, 0n, true);
        const channel = await openChannel(config.host);
        host.channel = channel;
        // the server creates the simulation, ingests the genesis in order (into its log) and answers with the first table
        channel.send({ type: "create", slotCount: load.slots, genesis: genesis.slice().buffer });
        const first = await firstReply(channel);
        if (first.type === "fatal") {
            fail(world, first.message); // the HUD shows the message; no scene is built and nothing more is sent
            return;
        }
        if (first.type !== "table") throw new Error(`the sim server answered create with a ${first.type} reply`);
        host.take(first);

        const rig = openingRig();
        world.resource(CameraView).rig = rig;
        host.camera = atmosphere(world, rig.advance(0, 0, eyeGround((x, y) => page.groundZ(x, y), 64 * CONSTS.W)));
        const sets = instanceSets(world, first.slotCount);
        const flowers = park(world, page);
        surround(world);
        registerPatches(world);

        const upload = world.resource(UploadState);
        upload.slotCount = first.slotCount;
        upload.slots = world.gpu.root
            .createBuffer(d.arrayOf(d.u32, (2 * first.slotCount * SLOT_BYTES) / 4))
            .$usage("storage");
        upload.gpuBuffer = world.gpu.root.unwrap(upload.slots);
        upload.material = { update: (values) => (sets.update(values), flowers.update(values)) };
        writeBoth(world, new Uint8Array(first.bytes));
    },
    dispose(world) {
        const channel = world.resource(ZooHost).channel;
        channel?.send({ type: "destroy" });
        channel?.close();
        world.resource(ZooHost).channel = undefined;
    },
};
