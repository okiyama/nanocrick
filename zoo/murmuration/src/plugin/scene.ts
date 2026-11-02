import {
    Camera,
    CameraBackground,
    ColorGrading,
    DirectionalLight,
    Exposure,
    GlobalAmbientLight,
    lookAtRotation,
    Materials,
    MeshInstance,
    Meshes,
    MeshMaterial,
    StandardMaterial,
    StandardRenderer,
    SunDisk,
    Tonemapping,
    TonemappingMethod,
    Transform,
    type World,
} from "@dylanebert/shallot";
import { Listener } from "@dylanebert/shallot/audio";
import { Bloom, Fog, Sky, skyBackgroundHandle } from "@dylanebert/shallot/extras";
import { DirectionalLightShadowMap, type MaterialAssets, type MaterialHandle } from "@dylanebert/shallot/standard/rendering";
import * as d from "typegpu/data";
import { CONSTS } from "../sim/consts";
import type { ZooModule } from "../sim/module";
import { applyLook, LookView } from "./look-system";
import { LookState } from "./look";
import { BirdMaterial, FlowerMaterial, MarkerMaterial, SET_DEFAULTS, type SetParameters, TreeMaterial } from "./material";
import { addMesh, birdMesh, cylinderMesh, flowerMesh, pillarMesh, type RawMesh, sequence, treeMesh } from "./mesh";
import { APRON_COLOR, blanketMesh, buildHill, placeFlowers } from "./park";
import type { FrameValues, MaterialParams } from "./upload";

interface Place {
    translation?: [number, number, number];
    rotation?: [number, number, number, number];
    scale?: [number, number, number];
}

/** Static flower instances (zoo-design.md §8.8). */
export const FLOWER_COUNT = 12_000;
const UM = 1e-6;
/** Pixels per side of one sun-shadow cascade tile. */
const SHADOW_TILE = 1024;

/** Sun: summer afternoon, elevation 55°, azimuth a little to the right of straight behind the viewer's start view. */
const SUN_ELEVATION = (55 * Math.PI) / 180;
const SUN_AZIMUTH = (25 * Math.PI) / 180;

/** Sky, sun, ambient light, fog and the camera with its post effects. Returns the camera entity. */
export function atmosphere(world: World, look: LookState): number {
    const toSun = [
        Math.cos(SUN_ELEVATION) * Math.sin(SUN_AZIMUTH),
        Math.sin(SUN_ELEVATION),
        Math.cos(SUN_ELEVATION) * Math.cos(SUN_AZIMUTH),
    ] as const;

    const ambient = world.resource(GlobalAmbientLight);
    ambient.color = 0xcfe2ff;
    ambient.brightness = 280;

    // the shadows cover 60 m around the viewer in three cascades: 1024-pixel tiles resolve the nearest to under 2 cm
    world.resource(DirectionalLightShadowMap).size = SHADOW_TILE;

    const sun = world.create();
    world.add(sun, Transform, { rotation: lookAtRotation(0, 0, 0, -toSun[0], -toSun[1], -toSun[2]) });
    world.add(sun, DirectionalLight, {
        color: 0xfff0d8,
        illuminance: 3000,
        shadowMapsEnabled: 1,
        maximumDistance: 60,
        numCascades: 3,
        firstCascadeFarBound: 8,
    });
    world.add(sun, SunDisk, { angularSize: 0.05, glow: 0.9 });

    const sky = world.create();
    world.add(sky, Sky, {
        zenith: 0x3f84d8,
        horizon: 0xbfd9f2,
        hazeColor: 0xd5e6f5,
        hazeDensity: 0.01,
        cloudCoverage: 0.35,
        cloudDensity: 0.55,
    });

    const fog = world.create();
    world.add(fog, Fog, {
        density: 0.012,
        color: 0xd2e3f5,
        heightBase: 0,
        heightFalloff: 0.12,
        maxDistance: 400,
        scatteringAsymmetry: 0.4,
    });


    const camera = world.create();
    const [x, y, z] = look.position;
    world.add(camera, Transform, { translation: [x, y, z] });
    world.add(camera, Camera, { fov: look.fov, near: 0.1, far: 700, clearColor: 0x9cc4ea });
    world.add(camera, CameraBackground, { background: skyBackgroundHandle(world) });
    world.add(camera, StandardRenderer);
    world.add(camera, Exposure, { ev100: 9.7 });
    world.add(camera, Bloom, { intensity: 0.2, lowFrequencyBoost: 0.7, threshold: 1.1, thresholdSoftness: 0.5 });
    world.add(camera, Tonemapping, { method: TonemappingMethod.AcesFitted });
    world.add(camera, ColorGrading, { postSaturation: 1.08 });
    world.add(camera, Listener);
    applyLook(world, camera, look);
    return camera;
}

/** A set of contiguous instance entities at the origin, sharing one material row and one mesh. */
function instanceSet(world: World, mesh: number, material: MaterialHandle, count: number): number {
    const radius = 2 * CONSTS.W * UM * 1.25; // culling reads the authored Transform, so the sphere covers the whole world
    let first = -1;
    for (let i = 0; i < count; i++) {
        const e = world.create();
        if (first < 0) first = e;
        else if (e !== first + i) throw new Error("entity ids are not contiguous");
        world.add(e, Transform, { translation: [0, 0, 0] });
        world.add(e, MeshInstance, { mesh, cullBounds: [0, 0, 0, radius] });
        world.add(e, MeshMaterial, material);
    }
    return first;
}

/**
 * The three instance sets drawn from the slot buffer (zoo-design.md §8.2): `slotCount` birds, 64 trees, 64 markers.
 * Returns the per-frame updater of their material rows and the flowers' row.
 */
export function instanceSets(world: World, slotCount: number): MaterialParams {
    type Assets = MaterialAssets<typeof SetParameters>;
    const trunk = (CONSTS.T_TRUNK + CONSTS.R_CANOPY) * UM;
    const sets: { assets: Assets; mesh: RawMesh; name: string; count: number; cull: "none" | "back" }[] = [
        { assets: world.resource(BirdMaterial), mesh: birdMesh(), name: "murmuration-bird", count: slotCount, cull: "none" },
        { assets: world.resource(TreeMaterial), mesh: treeMesh(trunk, CONSTS.R_CANOPY * UM), name: "murmuration-tree", count: CONSTS.STATIC_SLOTS, cull: "back" },
        { assets: world.resource(MarkerMaterial), mesh: pillarMesh(), name: "murmuration-marker", count: CONSTS.STATIC_SLOTS, cull: "back" },
    ];
    const rows = sets.map((set) => {
        const handle = set.assets.add({ ...SET_DEFAULTS, slotCount }, { cullMode: set.cull });
        const first = instanceSet(world, addMesh(world, set.name, set.mesh), handle, set.count);
        set.assets.update(handle, { firstEid: first });
        return { assets: set.assets, handle };
    });
    const vec = (c: readonly [number, number, number]) => d.vec4f(c[0], c[1], c[2], 1);
    return {
        update(values: FrameValues) {
            const [c0, c1, c2, c3] = values.palette.colors;
            for (const row of rows)
                row.assets.update(row.handle, {
                    currHalf: values.currHalf,
                    alpha: values.alpha,
                    time: values.time,
                    c0: vec(c0),
                    c1: vec(c1),
                    c2: vec(c2),
                    c3: vec(c3),
                    dark: vec(values.palette.dark),
                    bright: vec(values.palette.bright),
                });
        },
    };
}

/**
 * The park (zoo-design.md §8.8): the hill and its far apron, the flowers, the picnic. Everything is a static
 * entity; the flowers' material row takes the presentation time. Returns the flowers' updater.
 */
export function park(world: World, module: ZooModule): MaterialParams {
    const groundZ = (x: number, y: number) => module.groundZ(x, y);
    const materials = world.resource(Materials);
    const prop = (mesh: number | undefined, material: MaterialHandle, place: Place) => {
        const e = world.create();
        world.add(e, Transform, place);
        world.add(e, MeshInstance, mesh === undefined ? {} : { mesh });
        world.add(e, MeshMaterial, material);
        return e;
    };

    // hill: flat-shaded 96 x 96 grid sampled from the module's ground, coloured by its vertex colours
    const hill = buildHill(groundZ, CONSTS.W);
    const grass = materials.add(StandardMaterial({ baseColor: [1, 1, 1, 1], perceptualRoughness: 0.95 }));
    prop(
        world.resource(Meshes).add({ name: "murmuration-hill", vertices: hill.vertices, indices: hill.indices, color: hill.colors }),
        grass,
        {},
    );
    // the far apron: the world's edge is not the horizon
    const apron = materials.add(StandardMaterial({ baseColor: [...APRON_COLOR, 1], perceptualRoughness: 1 }));
    prop(undefined, apron, { translation: [0, -0.23, 0], scale: [1400, 0.4, 1400] });

    // flowers
    const flowers = world.resource(FlowerMaterial);
    const swaying = flowers.add({ time: 0 }, { cullMode: "none" });
    const flower = addMesh(world, "murmuration-flower", flowerMesh());
    const places = placeFlowers(groundZ, CONSTS, FLOWER_COUNT);
    const rand = sequence(0xbee5);
    for (let n = 0; n < FLOWER_COUNT; n++) {
        const turn = rand() * Math.PI;
        const height = 0.8 + 0.5 * rand();
        prop(flower, swaying, {
            translation: [places[3 * n]!, places[3 * n + 1]!, places[3 * n + 2]!],
            rotation: [0, Math.sin(turn), 0, Math.cos(turn)],
            scale: [height, height, height],
        });
    }

    // picnic under the eye
    const summit = groundZ(0, 0) * UM;
    const blanket = materials.add(StandardMaterial({ baseColor: [1, 1, 1, 1], perceptualRoughness: 0.9 }));
    const blanketData = blanketMesh(groundZ);
    prop(
        world.resource(Meshes).add({ name: "murmuration-blanket", vertices: blanketData.vertices, indices: blanketData.indices, color: blanketData.color }),
        blanket,
        { translation: [0, summit, 0] },
    );
    const wicker = materials.add(StandardMaterial({ baseColor: [0.36, 0.2, 0.07, 1], perceptualRoughness: 0.9 }));
    const lid = materials.add(StandardMaterial({ baseColor: [0.5, 0.3, 0.1, 1], perceptualRoughness: 0.9 }));
    prop(undefined, wicker, { translation: [0.45, summit + 0.12, -0.3], scale: [0.34, 0.22, 0.24], rotation: [0, 0.2, 0, 0.98] });
    prop(undefined, lid, { translation: [0.45, summit + 0.245, -0.3], scale: [0.36, 0.03, 0.26], rotation: [0, 0.2, 0, 0.98] });
    const cup = addMesh(world, "murmuration-cup", cylinderMesh(0.04, 0.09));
    const enamel = materials.add(StandardMaterial({ baseColor: [0.9, 0.9, 0.88, 1], perceptualRoughness: 0.4 }));
    prop(cup, enamel, { translation: [0.1, summit + 0.015, -0.45] });
    prop(cup, enamel, { translation: [0.22, summit + 0.015, -0.55] });

    return {
        update(values: FrameValues) {
            flowers.update(swaying, { time: values.time });
        },
    };
}

export { LookView };
