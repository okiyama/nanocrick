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
import { MurmurationClockPlugin } from "./clock";
import { commandsSystem } from "./commands";
import { ZooHost } from "./host";
import { HudSystem } from "./hud";
import { CameraSystem, CameraView, openingRig } from "./camera-system";
import { BirdMaterial, FlowerMaterial, TreeMaterial } from "./material";
import { atmosphere, instanceSets, park, surround } from "./scene";
import { SkySystem } from "./sky";
import { fail, UploadState, UploadSystem, writeBoth } from "./upload";

export { hud } from "./hud";

/** Default entity capacity (zoo-design.md §3.2). */
export const DEFAULT_SLOT_COUNT = 8192;

export interface MurmurationConfigValue {
    /** Entity capacity `nz_create` is given. */
    slotCount: number;
    /** The genesis ingress stream (`public/genesis.bin`) the page fetched; the plugin loads the file itself when absent. */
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
    create: () => ({ slotCount: DEFAULT_SLOT_COUNT, genesis: undefined, host: defaultHost() }),
};

/** Genesis bytes for a host that did not hand any over: Bun reads the public file, a browser fetches it. */
async function defaultGenesis(): Promise<Uint8Array> {
    const bun = (globalThis as { Bun?: { file(url: URL): { arrayBuffer(): Promise<ArrayBuffer> } } }).Bun;
    if (bun) {
        const relative = "../../public/genesis.bin";
        return new Uint8Array(await bun.file(new URL(relative, import.meta.url)).arrayBuffer());
    }
    const response = await fetch("./genesis.bin");
    if (!response.ok) throw new Error(`genesis.bin: HTTP ${response.status}`);
    return new Uint8Array(await response.arrayBuffer());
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
        // the page module: the wasm module without a simulation, for every ground height and (soon) the genesis
        const page = await PureModule.load();
        host.pageModule = page;

        // TODO(round 4 ABI): the genesis is the page module's nz_gen over the URL's boids, bugs and slots (NC-ZOO-VIEW-014);
        // until the module takes `bugs`, the committed public/genesis.bin stands in
        const genesis = config.genesis ?? (await defaultGenesis());
        const channel = await openChannel(config.host);
        host.channel = channel;
        // the server creates the simulation, ingests the genesis in order (into its log) and answers with the first table
        channel.send({ type: "create", slotCount: config.slotCount, genesis: genesis.slice().buffer });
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
