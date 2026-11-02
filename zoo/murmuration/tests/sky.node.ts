import { expect, setDefaultTimeout, test } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { Camera, DirectionalLight, Exposure, GlobalAmbientLight, SunDisk, Transform, type World } from "@dylanebert/shallot";
import { Bloom, Fog, Sky } from "@dylanebert/shallot/extras";
import { TIMEOUT } from "@dylanebert/shallot/testing";
import { CameraView } from "../src/plugin/camera-system";
import { hudState } from "../src/plugin/hud";
import { dominant, scheduleAt } from "../src/plugin/palette";
import { FOG_HEIGHT_FALLOFF, lightsAt, linearToHex, moonDirection, sunDirection, sunElevation } from "../src/plugin/sky";
import { type FrameValues, UploadState } from "../src/plugin/upload";
import { type Exhibit, withExhibit } from "./exhibit";
import { jumpTo, meanLuminance, showTables, StillRig } from "./frames";
import { need3D } from "./helpers";
import { opaquePng, stats } from "./png";

setDefaultTimeout(TIMEOUT.node);

const OUT = `${import.meta.dir}/out`;

/** The direction a directional light travels: its entity's local −Z rotated by its quaternion. */
function travel(world: World, eid: number): [number, number, number] {
    const [x, y, z, w] = Array.from(world.get(eid, Transform)!.rotation);
    return [-2 * (x! * z! + w! * y!), -2 * (y! * z! - w! * x!), -1 + 2 * (x! * x! + y! * y!)];
}

/** The two lights: the sun is the first directional light with a disk, the moon the second. */
function lights(world: World): { sun: number; moon: number } {
    const found = [...world.query([DirectionalLight, SunDisk])].sort((a, b) => a - b);
    expect(found.length).toBe(2);
    return { sun: found[0]!, moon: found[1]! };
}

/** Everything the sky system writes, against `lightsAt(time)`. */
function expectSkyAt(world: World, camera: number, time: number): void {
    const want = lightsAt(time);
    const { sun, moon } = lights(world);
    const light = world.storage(DirectionalLight);
    const disk = world.storage(SunDisk);

    const sunTravel = travel(world, sun);
    const moonTravel = travel(world, moon);
    const toSun = sunDirection(time);
    const toMoon = moonDirection(time);
    for (let k = 0; k < 3; k++) {
        expect(sunTravel[k]!, `sun travel ${k}`).toBeCloseTo(-toSun[k]!, 5);
        expect(moonTravel[k]!, `moon travel ${k}`).toBeCloseTo(-toMoon[k]!, 5);
    }
    expect(light.illuminance.get(sun)).toBeCloseTo(want.look.sunIlluminance, 2);
    expect(light.illuminance.get(moon)).toBeCloseTo(want.look.moonIlluminance, 2);
    expect(light.color.get(sun)).toBe(linearToHex(want.look.sunColor));
    const moonColour = light.color.get(moon);
    expect(moonColour & 0xff, "the moonlight is bluish: blue at least red").toBeGreaterThanOrEqual((moonColour >> 16) & 0xff);
    // shadows from whichever light is the brighter, from one light only
    expect(light.shadowMapsEnabled.get(sun)).toBe(want.shadowCaster === "sun" ? 1 : 0);
    expect(light.shadowMapsEnabled.get(moon)).toBe(want.shadowCaster === "moon" ? 1 : 0);
    expect(light.numCascades.get(moon)).toBe(light.numCascades.get(sun));
    expect(disk.intensity.get(sun)).toBeCloseTo(want.sunDisk.intensity, 5);
    expect(disk.glow.get(sun)).toBeCloseTo(want.sunDisk.glow, 5);
    expect(disk.angularSize.get(sun)).toBeCloseTo(want.sunDisk.angularSize, 5);
    expect(disk.intensity.get(moon)).toBeCloseTo(want.moonDisk.intensity, 5);
    expect(disk.glow.get(moon)).toBeCloseTo(want.moonDisk.glow, 5);
    expect(disk.angularSize.get(moon)).toBeCloseTo(want.moonDisk.angularSize, 5);

    const [skyEntity] = [...world.query([Sky])];
    const sky = world.storage(Sky);
    expect(sky.zenith.get(skyEntity!)).toBe(linearToHex(want.look.zenith));
    expect(sky.horizon.get(skyEntity!)).toBe(linearToHex(want.look.horizon));
    expect(sky.hazeColor.get(skyEntity!)).toBe(linearToHex(want.look.haze));
    expect(sky.hazeDensity.get(skyEntity!)).toBeCloseTo(want.look.hazeDensity, 6);
    expect(sky.cloudColor.get(skyEntity!)).toBe(linearToHex(want.look.cloud));
    expect(sky.cloudCoverage.get(skyEntity!)).toBeCloseTo(want.cloudCoverage, 5);
    expect(sky.starIntensity.get(skyEntity!)).toBeCloseTo(want.look.stars, 5);

    const [fogEntity] = [...world.query([Fog])];
    const fog = world.storage(Fog);
    expect(fog.density.get(fogEntity!), "the fog never thins below 0.005 per metre").toBeGreaterThanOrEqual(0.005);
    expect(fog.color.get(fogEntity!)).toBe(linearToHex(want.look.fogColor));
    expect(fog.color.get(fogEntity!), "the fog takes the sky's horizon colour").toBe(sky.horizon.get(skyEntity!));
    expect(fog.density.get(fogEntity!)).toBeCloseTo(want.look.fogDensity, 6);

    const ambient = world.resource(GlobalAmbientLight);
    expect(ambient.color).toBe(linearToHex(want.look.ambientColor));
    expect(ambient.brightness).toBeCloseTo(want.look.ambientBrightness, 3);

    expect(world.storage(Exposure).ev100.get(camera)).toBeCloseTo(want.look.ev100, 5);
    expect(world.storage(Bloom).intensity.get(camera)).toBeCloseTo(want.look.bloom, 5);
}

// @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-019
test("the sky system sets the sun, the moon, the sky, the fog, the ambient light, the exposure and the bloom from the sky clock, at time 0 and at 396 s", async () => {
    await withExhibit((x) => {
        const { world, camera } = x;
        world.step(0);
        expect(world.time.elapsed).toBe(0);
        expectSkyAt(world, camera, 0);
        expect(world.storage(DirectionalLight).shadowMapsEnabled.get(lights(world).sun)).toBe(1); // the sun is the brighter by day
        expect(world.storage(DirectionalLight).illuminance.get(lights(world).moon)).toBe(0);

        jumpTo(x, 396);
        world.step(0);
        expect(world.time.elapsed).toBeCloseTo(396, 6);
        expectSkyAt(world, camera, world.time.elapsed);
        expect(world.storage(DirectionalLight).shadowMapsEnabled.get(lights(world).moon)).toBe(1); // the moon is the brighter by night
        expect(world.storage(DirectionalLight).illuminance.get(lights(world).sun)).toBe(0);

        jumpTo(x, 578); // sunrise (576 s): the sun just above the horizon, between the −2° and 4° keyframes
        world.step(0);
        expect(sunElevation(world.time.elapsed)).toBeGreaterThan(0);
        expect(sunElevation(world.time.elapsed)).toBeLessThan(4);
        expectSkyAt(world, camera, world.time.elapsed);
    });
});

// @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-004
test("the sky clock takes its time from the presentation time the upload system publishes to the materials: freeze that time and the sky and the HUD's clock freeze with it", async () => {
    await withExhibit((x) => {
        const { world, camera } = x;
        const state = world.resource(UploadState);
        const real = state.material!;
        const seen: FrameValues[] = [];
        // a published time held at 396 s (night) while the engine's own clock stays at 0
        state.material = {
            update(values) {
                values.time = 396;
                seen.push({ ...values });
                real.update(values);
            },
        };
        world.step(0);
        expect(world.time.elapsed).toBe(0);
        expect(seen[0]!.time).toBe(396);
        expectSkyAt(world, camera, 396);
        expect(world.storage(DirectionalLight).shadowMapsEnabled.get(lights(world).moon)).toBe(1);
        expect(hudState(world).timeOfDay).toBe("00:00");
        expect(hudState(world).palette).toBe(dominant(scheduleAt(396)).name);
        world.step(0.01); // time moves on in the engine; the published time does not
        expectSkyAt(world, camera, 396);
        expect(hudState(world).timeOfDay).toBe("00:00");
    });
});

// @spec NC-ZOO-VIEW-023
test("the camera's far plane is 1,500 m and the fog reaches 1,200 m, in the colour of the sky's horizon", async () => {
    await withExhibit((x) => {
        const { world, camera } = x;
        world.step(0);
        expect(world.storage(Camera).far.get(camera)).toBe(1500);
        const [fog] = [...world.query([Fog])];
        expect(world.storage(Fog).maxDistance.get(fog!)).toBe(1200);
        expect(world.storage(Fog).heightFalloff.get(fog!)).toBeCloseTo(FOG_HEIGHT_FALLOFF, 6);
        const [sky] = [...world.query([Sky])];
        expect(world.storage(Fog).color.get(fog!)).toBe(world.storage(Sky).horizon.get(sky!));
        jumpTo(x, 100);
        world.step(0);
        expect(world.storage(Camera).far.get(camera)).toBe(1500);
        expect(world.storage(Fog).maxDistance.get(fog!)).toBe(1200);
        expect(world.storage(Fog).color.get(fog!)).toBe(world.storage(Sky).horizon.get(sky!));
    });
});

// @spec NC-ZOO-VIEW-024
test("every frame the upload system hands the night level to the material updater, and the HUD shows the time of day", async () => {
    await withExhibit((x) => {
        const { world } = x;
        const state = world.resource(UploadState);
        const real = state.material!;
        const seen: FrameValues[] = [];
        state.material = {
            update(values) {
                seen.push({ ...values });
                real.update(values);
            },
        };
        world.step(0);
        expect(seen.length).toBe(1);
        expect(seen[0]!.night).toBe(0);
        expect(hudState(world).timeOfDay).toBe("10:48");

        jumpTo(x, 396);
        world.step(0);
        const last = seen[seen.length - 1]!;
        expect(last.time).toBeCloseTo(396, 6);
        expect(last.night).toBe(1);
        expect(hudState(world).timeOfDay).toBe("00:00");

        jumpTo(x, 562); // 14 s before sunrise, the sun about 6° under the horizon: the night level is partial
        world.step(0);
        const dawn = seen[seen.length - 1]!;
        expect(dawn.night).toBeGreaterThan(0);
        expect(dawn.night).toBeLessThan(1);
        expect(dawn.night).toBeCloseTo(lightsAt(dawn.time).night, 6);
        expect(sunElevation(dawn.time)).toBeLessThan(-1);
    });
});

// @spec NC-ZOO-CONF-008
test("the same table at presentation time 0 (sun elevation at least 50°) and at 396 s (at most −50°): the night frame's mean luminance is below half the day frame's, and neither frame is a single colour", async () => {
    await need3D();
    await withExhibit(async (x: Exhibit) => {
        const { world } = x;
        // hold the camera where the opening rig puts it, so that the sky clock is the only difference between the captures
        const rig = world.resource(CameraView).rig!;
        world.resource(CameraView).rig = new StillRig(rig.advance(0, 0, () => 0));

        x.ticks(9); // three sim ticks: the flock is in the air
        world.step(0);
        expect(world.time.elapsed).toBe(0);
        expect(sunElevation(world.time.elapsed)).toBeGreaterThanOrEqual(50);
        const table = new Uint8Array(x.module().table()); // the table both captures show
        const day = await showTables(x, table, table);

        jumpTo(x, 396);
        expect(world.time.elapsed).toBeCloseTo(396, 6);
        expect(sunElevation(world.time.elapsed)).toBeLessThanOrEqual(-50);
        const night = await showTables(x, table, table);

        mkdirSync(OUT, { recursive: true });
        writeFileSync(`${OUT}/sky-day.png`, opaquePng(day.rgba, day.width, day.height));
        writeFileSync(`${OUT}/sky-night.png`, opaquePng(night.rgba, night.width, night.height));

        expect(stats(day.rgba).distinctColors).toBeGreaterThan(1);
        expect(stats(night.rgba).distinctColors).toBeGreaterThan(1);
        const [dayLuma, nightLuma] = [meanLuminance(day), meanLuminance(night)];
        expect(dayLuma).toBeGreaterThan(20); // a lit day, not an empty frame
        expect(nightLuma).toBeLessThan(0.5 * dayLuma);
    });
});
