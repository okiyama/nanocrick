import {
    Camera,
    CameraBackground,
    ColorGrading,
    DirectionalLight,
    Exposure,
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
import type { PureModule } from "../sim/module";
import type { CameraPose } from "./camera";
import { placeCamera } from "./camera-system";
import {
    buildTerrain,
    forestTrees,
    GRASS_COUNT,
    LAKE_CENTRE,
    LAKE_Y,
    lakeMesh,
    OUTER_FLOWER_COUNT,
    placeGrass,
    placeOuterFlowers,
    woodTrees,
} from "./landscape";
import { BirdMaterial, BugMaterial, FlowerMaterial, SET_DEFAULTS, type SetParameters, TreeMaterial } from "./material";
import { addMesh, birdMesh, bugMesh, cylinderMesh, flowerMesh, grassMesh, type RawMesh, sequence, treeMesh } from "./mesh";
import { blanketMesh, buildHill, placeFlowers } from "./park";
import { applySky, FOG_HEIGHT_FALLOFF, MOON_COLOR, SkyEntities } from "./sky";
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

/** Camera far plane, metres: the terrain, forest and fog reach the horizon (zoo-design.md §8.9). */
export const CAMERA_FAR_M = 1500;
/** Fog endpoint, metres: the fog's maximum distance, inside the far plane. */
export const FOG_REACH_M = 1200;

/**
 * Sky, the sun and the moon (two directional lights with disks, each able to cast shadows), ambient light, height fog and
 * the camera with its post effects, placed at `pose`; their values are the sky clock's at time 0 and the `Murmuration/Sky`
 * system keeps them. Returns the camera entity.
 * @spec NC-ZOO-VIEW-019, NC-ZOO-VIEW-023, NC-ZOO-VIEW-024
 */
export function atmosphere(world: World, pose: CameraPose): number {
    // the shadows cover 60 m around the viewer in three cascades: 1024-pixel tiles resolve the nearest to under 2 cm
    world.resource(DirectionalLightShadowMap).size = SHADOW_TILE;

    const rig = world.resource(SkyEntities);
    const light = (color: number, glow: number) => {
        const e = world.create();
        world.add(e, Transform, {});
        world.add(e, DirectionalLight, { color, shadowMapsEnabled: 0, maximumDistance: 60, numCascades: 3, firstCascadeFarBound: 8 });
        world.add(e, SunDisk, { glow });
        return e;
    };
    rig.sun = light(0xfff0d8, 0.9);
    rig.moon = light(MOON_COLOR, 0.25);

    rig.sky = world.create();
    world.add(rig.sky, Sky, { cloudDensity: 0.55 });

    rig.fog = world.create();
    world.add(rig.fog, Fog, {
        heightBase: 0,
        heightFalloff: FOG_HEIGHT_FALLOFF,
        maxDistance: FOG_REACH_M,
        scatteringAsymmetry: 0.4,
    });

    const camera = world.create();
    rig.camera = camera;
    world.add(camera, Transform, { translation: pose.eye });
    world.add(camera, Camera, { fov: pose.fov, near: 0.1, far: CAMERA_FAR_M, clearColor: 0x9cc4ea });
    world.add(camera, CameraBackground, { background: skyBackgroundHandle(world) });
    world.add(camera, StandardRenderer);
    world.add(camera, Exposure, {});
    world.add(camera, Bloom, { lowFrequencyBoost: 0.7, threshold: 1.1, thresholdSoftness: 0.5 });
    world.add(camera, Tonemapping, { method: TonemappingMethod.AcesFitted });
    world.add(camera, ColorGrading, { postSaturation: 1.08 });
    world.add(camera, Listener);
    placeCamera(world, camera, pose);
    applySky(world, 0); // the values of the opening frame; the sky system moves them from then on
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
 * The three instance sets drawn from the slot buffer (zoo-design.md §8.2): `slotCount` birds, `slotCount` bugs and 64 trees.
 * Returns the per-frame updater of their material rows and the flowers' row.
 * @spec NC-ZOO-VIEW-007
 */
export function instanceSets(world: World, slotCount: number): MaterialParams {
    type Assets = MaterialAssets<typeof SetParameters>;
    const trunk = (CONSTS.T_TRUNK + CONSTS.R_CANOPY) * UM;
    const sets: { assets: Assets; mesh: RawMesh; name: string; count: number; cull: "none" | "back" }[] = [
        { assets: world.resource(BirdMaterial), mesh: birdMesh(), name: "murmuration-bird", count: slotCount, cull: "none" },
        { assets: world.resource(BugMaterial), mesh: bugMesh(), name: "murmuration-bug", count: slotCount, cull: "none" },
        { assets: world.resource(TreeMaterial), mesh: treeMesh(trunk, CONSTS.R_CANOPY * UM), name: "murmuration-tree", count: CONSTS.STATIC_SLOTS, cull: "back" },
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
                    beat: values.beat,
                    night: values.night,
                    c0: vec(c0),
                    c1: vec(c1),
                    c2: vec(c2),
                    c3: vec(c3),
                    dark: vec(values.palette.dark),
                });
        },
    };
}

/**
 * The park (zoo-design.md §8.8): the hill, the flowers (12,000 over the park and 4,000 over the meadow beyond it), the
 * grass tufts and the picnic. Everything is a static entity; the sway material's two rows take the presentation time.
 * Returns their updater.
 * @spec NC-ZOO-VIEW-019
 */
export function park(world: World, module: Pick<PureModule, "groundZ">): MaterialParams {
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
    // flowers: 12,000 over the park and 4,000 over the meadow beyond the world box, all on the swaying row
    const flowers = world.resource(FlowerMaterial);
    const swaying = flowers.add({ time: 0, grass: 0 }, { cullMode: "none" });
    const flower = addMesh(world, "murmuration-flower", flowerMesh());
    const places = placeFlowers(groundZ, CONSTS, FLOWER_COUNT);
    const outer = placeOuterFlowers(OUTER_FLOWER_COUNT);
    const rand = sequence(0xbee5);
    const plant = (mesh: number, row: MaterialHandle, at: Float32Array, n: number, low: number, high: number) => {
        const turn = rand() * Math.PI;
        const size = low + (high - low) * rand();
        prop(mesh, row, {
            translation: [at[3 * n]!, at[3 * n + 1]!, at[3 * n + 2]!],
            rotation: [0, Math.sin(turn), 0, Math.cos(turn)],
            scale: [size, size, size],
        });
    };
    for (let n = 0; n < FLOWER_COUNT; n++) plant(flower, swaying, places, n, 0.8, 1.3);
    for (let n = 0; n < OUTER_FLOWER_COUNT; n++) plant(flower, swaying, outer, n, 0.8, 1.3);

    // grass tufts over the park and the meadow out to 48 m: the same sway material on its grass row
    const swayingGrass = flowers.add({ time: 0, grass: 1 }, { cullMode: "none" });
    const tuft = addMesh(world, "murmuration-grass", grassMesh());
    const blades = placeGrass(groundZ, CONSTS, GRASS_COUNT);
    for (let n = 0; n < GRASS_COUNT; n++) plant(tuft, swayingGrass, blades, n, 0.7, 1.4);

    // the picnic on the summit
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
            flowers.update(swayingGrass, { time: values.time });
        },
    };
}

/** Linear RGB of the four tree species' canopies and of bark (the slot-reading trees' colours, `material.ts`). */
const CANOPY_GREENS: readonly (readonly [number, number, number])[] = [
    [0.07, 0.34, 0.14],
    [0.14, 0.58, 0.18],
    [0.5, 0.72, 0.1],
    [0.08, 0.5, 0.42],
];
const BARK: readonly [number, number, number] = [0.2, 0.11, 0.05];

/**
 * The landscape of zoo-design.md §8.9 around the park: the terrain, the lake and the forest, all static entities with
 * standard materials. The terrain is one flat-shaded mesh in vertex colours; the lake a smooth disc of blue-grey water at
 * `−1 m`; the forest props of the tree mesh (four meshes, one per species' vertex colours), the first `1,800` in the hills
 * and mountains and the next `240` as a wood around the park.
 * @spec NC-ZOO-VIEW-023
 */
export function surround(world: World): void {
    const materials = world.resource(Materials);
    const meshes = world.resource(Meshes);
    const prop = (mesh: number, material: MaterialHandle, place: Place) => {
        const e = world.create();
        world.add(e, Transform, place);
        world.add(e, MeshInstance, { mesh });
        world.add(e, MeshMaterial, material);
        return e;
    };

    const terrain = buildTerrain();
    const ground = materials.add(StandardMaterial({ baseColor: [1, 1, 1, 1], perceptualRoughness: 1 }));
    prop(meshes.add({ name: "murmuration-terrain", vertices: terrain.vertices, indices: terrain.indices, color: terrain.colors }), ground, {});

    // the lake: a smooth, low-roughness surface in a blue-grey; as a mirror of that tint it returns the ambient light's colour,
    // which is the sky's, and the sun's and the moon's glints
    const disc = lakeMesh();
    const water = materials.add(StandardMaterial({ baseColor: [0.5, 0.64, 0.78, 1], metallic: 0.9, perceptualRoughness: 0.05 }));
    prop(meshes.add({ name: "murmuration-lake", vertices: disc.vertices, indices: disc.indices }), water, {
        translation: [LAKE_CENTRE[0], LAKE_Y, LAKE_CENTRE[1]],
    });

    // the forest: the tree mesh (trunk reaching T_TRUNK + R_CANOPY below the canopy centre) once per species, with vertex colours
    const trunk = (CONSTS.T_TRUNK + CONSTS.R_CANOPY) * UM;
    const species = CANOPY_GREENS.map((canopy, i) =>
        addMesh(world, `murmuration-forest-${i}`, treeMesh(trunk, CONSTS.R_CANOPY * UM, { trunk: BARK, canopy })),
    );
    const bark = materials.add(StandardMaterial({ baseColor: [1, 1, 1, 1], perceptualRoughness: 0.9 }));
    for (const tree of [...forestTrees(), ...woodTrees()])
        prop(species[tree.species]!, bark, {
            translation: [tree.x, tree.ground + trunk * tree.scale, tree.z],
            rotation: [0, Math.sin(tree.turn / 2), 0, Math.cos(tree.turn / 2)],
            scale: [tree.scale, tree.scale, tree.scale],
        });
}

