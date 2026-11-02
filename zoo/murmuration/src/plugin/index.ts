import type { Plugin, Resource } from "@dylanebert/shallot";
import { StandardAudioPlugin } from "@dylanebert/shallot/standard/audio";
import { BloomPlugin, FogPlugin, SkyPlugin } from "@dylanebert/shallot/extras";
import { MaterialPlugin } from "@dylanebert/shallot/standard/rendering";
import * as d from "typegpu/data";
import { CONSTS } from "../sim/consts";
import { eyeGround } from "./camera";
import { RECORD_BYTES, SLOT_BYTES, ZooModule } from "../sim/module";
import { AudioSystem, registerPatches } from "./audio";
import { MurmurationClockPlugin } from "./clock";
import { commandsSystem } from "./commands";
import { ZooHost } from "./host";
import { HudSystem } from "./hud";
import { CameraSystem, CameraView, openingRig } from "./camera-system";
import { BirdMaterial, FlowerMaterial, TreeMaterial } from "./material";
import { atmosphere, instanceSets, park, surround } from "./scene";
import { SkySystem } from "./sky";
import { UploadState, UploadSystem, writeBoth } from "./upload";

export { hud } from "./hud";

/** Default entity capacity (zoo-design.md §3.2). */
export const DEFAULT_SLOT_COUNT = 8192;

export interface MurmurationConfigValue {
    /** Entity capacity `nz_create` is given. */
    slotCount: number;
    /** The genesis ingress stream (`public/genesis.bin`) the page fetched; the plugin loads the file itself when absent. */
    genesis: Uint8Array | undefined;
}

/** Page-to-plugin configuration; fill it before the plugins initialize (`runApp({ setup })`). */
export const MurmurationConfig: Resource<MurmurationConfigValue> = {
    create: () => ({ slotCount: DEFAULT_SLOT_COUNT, genesis: undefined }),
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
 * The murmuration exhibit (zoo-design.md §8): the wasm simulation, its ingress log, the slot buffer
 * upload, the material, the input, audio and HUD systems.
 * @spec NC-ZOO-VIEW-007, NC-ZOO-VIEW-014, NC-ZOO-VIEW-020, NC-ZOO-VIEW-023, NC-ZOO-VIEW-024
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
        const module = await ZooModule.create(config.slotCount);
        host.module = module;

        // the genesis stream goes in, in order, before the first TICK (the records enter the ingress log)
        const genesis = config.genesis ?? (await defaultGenesis());
        for (let at = 0; at + RECORD_BYTES <= genesis.length; at += RECORD_BYTES)
            host.ingest(genesis.subarray(at, at + RECORD_BYTES));
        module.audioDrain(1024); // genesis predators are not new sounds

        const rig = openingRig();
        world.resource(CameraView).rig = rig;
        host.camera = atmosphere(world, rig.advance(0, 0, eyeGround((x, y) => module.groundZ(x, y), 64 * CONSTS.W)));
        const sets = instanceSets(world, config.slotCount);
        const flowers = park(world, module);
        surround(world);
        registerPatches(world);

        const upload = world.resource(UploadState);
        upload.slotCount = config.slotCount;
        upload.slots = world.gpu.root
            .createBuffer(d.arrayOf(d.u32, (2 * config.slotCount * SLOT_BYTES) / 4))
            .$usage("storage");
        upload.gpuBuffer = world.gpu.root.unwrap(upload.slots);
        upload.material = { update: (values) => (sets.update(values), flowers.update(values)) };
        writeBoth(world, module.table());
    },
    dispose(world) {
        world.resource(ZooHost).module?.destroy?.();
    },
};
