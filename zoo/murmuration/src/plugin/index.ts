import {
    Camera,
    DirectionalLight,
    GlobalAmbientLight,
    lookAtRotation,
    Materials,
    MeshInstance,
    MeshMaterial,
    type Plugin,
    type Resource,
    StandardMaterial,
    StandardRenderer,
    Transform,
    type World,
} from "@dylanebert/shallot";
import { Listener } from "@dylanebert/shallot/audio";
import { Bloom, BloomPlugin, Orbit, OrbitPlugin } from "@dylanebert/shallot/extras";
import { MaterialPlugin } from "@dylanebert/shallot/standard/rendering";
import { StandardAudioPlugin } from "@dylanebert/shallot/standard/audio";
import * as d from "typegpu/data";
import { RECORD_BYTES, SLOT_BYTES, ZooModule } from "../sim/module";
import { AudioSystem, registerPatches } from "./audio";
import { MurmurationClockPlugin } from "./clock";
import { commandsSystem } from "./commands";
import { ZooHost } from "./host";
import { HudSystem } from "./hud";
import { ExhibitMaterial } from "./material";
import { addBoidMesh } from "./mesh";
import { UploadState, UploadSystem, writeBoth } from "./upload";

export { hud } from "./hud";

/** Default entity capacity (zoo-design.md §3.2). */
export const DEFAULT_SLOT_COUNT = 8192;
/** Culling sphere radius (m): covers the whole `[-W, W]` world, since culling reads the authored Transform. */
const CULL_RADIUS = 40;
const SUN_SHADOWS = false;
/** The orbit camera's start pose (the `Orbit` component below holds the same values). */
const ORBIT = { yaw: 0.55, pitch: 0.6, distance: 36 };
/** The world half-extent in meters (`W = 2^24 µm`). */
const HALF_WORLD = 16.777216;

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

function scene(world: World, slotCount: number): number {
    const ambient = world.resource(GlobalAmbientLight);
    ambient.color = 0x5a78c8;
    ambient.brightness = 90;

    const sun = world.create();
    world.add(sun, Transform, { rotation: lookAtRotation(0, 0, 0, 0.35, -0.9, -0.25) });
    world.add(sun, DirectionalLight, { color: 0xb8d0ff, illuminance: 3500, maximumDistance: 90 });
    // The engine adds one cascade camera entity per shadow cascade on its first frame, which would change
    // the entity count after initialization (entities.node.ts); the exhibit's own look needs no sun shadow map.
    world.storage(DirectionalLight).shadowMapsEnabled.set(sun, SUN_SHADOWS ? 1 : 0);

    const camera = world.create();
    // authored at the orbit pose (the orbit system keeps its angles as f32) so the pointer ray is right,
    // and unchanged by the orbit system's first frame
    const [yaw, pitch, distance] = [Math.fround(ORBIT.yaw), Math.fround(ORBIT.pitch), Math.fround(ORBIT.distance)];
    const eye = [
        distance * Math.cos(pitch) * Math.sin(yaw),
        distance * Math.sin(pitch),
        distance * Math.cos(pitch) * Math.cos(yaw),
    ] as const;
    world.add(camera, Transform, {
        translation: [...eye],
        rotation: lookAtRotation(eye[0], eye[1], eye[2], 0, 0, 0),
    });
    world.add(camera, Camera, { clearColor: 0x04060c, far: 600 });
    world.add(camera, StandardRenderer);
    world.add(camera, Orbit, {
        ...ORBIT,
        minDistance: 4,
        maxDistance: 140,
        keyRate: 0, // the arrow keys belong to the time scrub
    });
    world.add(camera, Bloom, { intensity: 0.3, lowFrequencyBoost: 0.8 });
    world.add(camera, Listener);

    // dark ground slab and a faint grid; the world is the square [-W, W]
    const materials = world.resource(Materials);
    const ground = materials.add(StandardMaterial({ baseColor: [0.02, 0.03, 0.05, 1], perceptualRoughness: 0.85 }));
    const slab = world.create();
    world.add(slab, Transform, { translation: [0, -0.1, 0], scale: [HALF_WORLD * 2.3, 0.2, HALF_WORLD * 2.3] });
    world.add(slab, MeshInstance);
    world.add(slab, MeshMaterial, ground);
    const line = materials.add(StandardMaterial({ baseColor: [0.02, 0.04, 0.08, 1], emissive: [0.05, 0.12, 0.3] }));
    const edge = materials.add(StandardMaterial({ baseColor: [0.02, 0.04, 0.08, 1], emissive: [0.25, 0.5, 1.2] }));
    const strip = (x: number, z: number, sx: number, sz: number, material: typeof line) => {
        const e = world.create();
        world.add(e, Transform, { translation: [x, 0.01, z], scale: [sx, 0.02, sz] });
        world.add(e, MeshInstance);
        world.add(e, MeshMaterial, material);
    };
    const span = HALF_WORLD * 2;
    for (let k = 1; k < 8; k++) {
        const p = -HALF_WORLD + (span * k) / 8;
        strip(p, 0, 0.03, span, line);
        strip(0, p, span, 0.03, line);
    }
    for (const s of [-1, 1]) {
        strip(s * HALF_WORLD, 0, 0.08, span, edge);
        strip(0, s * HALF_WORLD, span, 0.08, edge);
    }

    // the boid instances: slot_count contiguous entities, each at the origin, never written again
    const mesh = addBoidMesh(world);
    const exhibit = world.resource(ExhibitMaterial).add({
        firstEid: 0,
        currHalf: 0,
        alpha: 0,
        slotCount,
        time: 0,
    });
    let first = -1;
    for (let i = 0; i < slotCount; i++) {
        const e = world.create();
        if (first < 0) first = e;
        else if (e !== first + i) throw new Error("entity ids are not contiguous");
        world.add(e, Transform, { translation: [0, 0, 0] });
        world.add(e, MeshInstance, { mesh, cullBounds: [0, 0, 0, CULL_RADIUS] });
        world.add(e, MeshMaterial, exhibit);
    }
    const assets = world.resource(ExhibitMaterial);
    assets.update(exhibit, { firstEid: first });
    world.resource(UploadState).material = {
        update: (params) => assets.update(exhibit, params),
    };
    return camera;
}

/**
 * The murmuration exhibit (zoo-design.md §8): the wasm simulation, its ingress log, the slot buffer
 * upload, the material, the input, audio and HUD systems.
 * @spec NC-ZOO-VIEW-007, NC-ZOO-VIEW-014
 */
export const MurmurationPlugin: Plugin = {
    name: "Murmuration",
    recovery: "stateless",
    dependencies: [
        MaterialPlugin(ExhibitMaterial),
        OrbitPlugin,
        BloomPlugin,
        StandardAudioPlugin,
        MurmurationClockPlugin,
    ],
    systems: [commandsSystem(), UploadSystem, AudioSystem, HudSystem],
    async initialize(world) {
        const config = world.resource(MurmurationConfig);
        const host = world.resource(ZooHost);
        const module = await ZooModule.create(config.slotCount);
        host.module = module;

        // the genesis stream goes in, in order, before the first TICK (the records enter the ingress log)
        const genesis = config.genesis ?? (await defaultGenesis());
        for (let at = 0; at + RECORD_BYTES <= genesis.length; at += RECORD_BYTES)
            host.ingest(genesis.subarray(at, at + RECORD_BYTES));
        module.audioDrain(1024); // genesis predators and beacons are not new sounds

        host.camera = scene(world, config.slotCount);
        registerPatches(world);

        const upload = world.resource(UploadState);
        upload.slotCount = config.slotCount;
        upload.slots = world.gpu.root
            .createBuffer(d.arrayOf(d.u32, (2 * config.slotCount * SLOT_BYTES) / 4))
            .$usage("storage");
        upload.gpuBuffer = world.gpu.root.unwrap(upload.slots);
        writeBoth(world, module.table());
    },
    dispose(world) {
        world.resource(ZooHost).module?.destroy?.();
    },
};
