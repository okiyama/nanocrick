// The sky clock (zoo-design.md §8.9): a presentation day of 720 s whose sun, moon, sky, fog, ambient light, exposure and
// bloom are functions of the presentation time alone. The maths is pure (no engine state); `SkySystem` applies it.
// @spec NC-ZOO-VIEW-024
import {
    DirectionalLight,
    Exposure,
    GlobalAmbientLight,
    lookAtRotation,
    type Resource,
    SunDisk,
    type System,
    Transform,
    type World,
} from "@dylanebert/shallot";
import { Bloom, Fog, Sky } from "@dylanebert/shallot/extras";

export type Rgb = readonly [number, number, number];
export type Vec3 = [number, number, number];

/** A presentation day, seconds (twelve minutes). */
export const DAY_S = 720;
/** The exhibit opens mid-morning (`10:48`, the sun `51°` high): the clock starts `0.2` of a day, `144 s`, after dawn. */
export const T0_S = 0.2 * DAY_S;
/** The tilt of the sun's path: it stands this many degrees over render `+z` at noon. */
export const SUN_TILT_DEG = 55;

const DEG = Math.PI / 180;
const SIN_TILT = Math.sin(SUN_TILT_DEG * DEG);
const COS_TILT = Math.cos(SUN_TILT_DEG * DEG);
const clamp01 = (v: number) => Math.max(0, Math.min(1, v));
const smoothstep01 = (t: number) => t * t * (3 - 2 * t);

/** `θ = 2π × (time + 144 s) / 720 s`: `0` at dawn (the sun rises at render `+x`), `π / 2` at noon, `π` at sunset. */
export function sunAngle(time: number): number {
    return (2 * Math.PI * (time + T0_S)) / DAY_S;
}

/** The unit direction toward the sun in render coordinates (metres, `y` up): `(cos θ, sin θ × sin 55°, sin θ × cos 55°)`. */
export function sunDirection(time: number): Vec3 {
    const theta = sunAngle(time);
    return [Math.cos(theta), Math.sin(theta) * SIN_TILT, Math.sin(theta) * COS_TILT];
}

/** The direction toward the moon, at the sun's antipode. */
export function moonDirection(time: number): Vec3 {
    const [x, y, z] = sunDirection(time);
    return [-x, -y, -z];
}

/** The sun's elevation in degrees, `asin(sin θ × sin 55°)`: between `−55°` and `55°`. */
export function sunElevation(time: number): number {
    return Math.asin(Math.sin(sunAngle(time)) * SIN_TILT) / DEG;
}

/** `smoothstep(−1°, −10°, e)`: the Hermite ramp from `0` at `−1°` and above to `1` at `−10°` and below. */
export function nightAtElevation(elevation: number): number {
    return smoothstep01(clamp01((elevation + 1) / -9));
}

/** The night level of a presentation time: it scales the birds' emissive glow and the fireflies' pulse. */
export function nightLevel(time: number): number {
    return nightAtElevation(sunElevation(time));
}

/** The time of day as `hh:mm`, dawn at `06:00`: `hour = (6 + 24 × θ / 2π) mod 24`, truncated to the minute. */
export function timeOfDay(time: number): string {
    const day = 24 * 60;
    const minutes = 6 * 60 + (day * (time + T0_S)) / DAY_S; // one presentation second is two sky minutes
    const whole = Math.floor((((minutes % day) + day) % day) + 1e-9) % day;
    return `${String(Math.floor(whole / 60)).padStart(2, "0")}:${String(whole % 60).padStart(2, "0")}`;
}

/** Cloud coverage drifts around `0.3`: `0.3 + 0.18 × sin(2π time / 1100 s) + 0.08 × sin(2π time / 330 s)`. */
export function cloudCoverage(time: number): number {
    return 0.3 + 0.18 * Math.sin((2 * Math.PI * time) / 1100) + 0.08 * Math.sin((2 * Math.PI * time) / 330);
}

const toLinear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const toSrgb = (c: number) => (c <= 0.0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - 0.055);

/** A hexadecimal sRGB colour `0xRRGGBB` as linear RGB. */
export function hexToLinear(hex: number): Rgb {
    return [toLinear(((hex >> 16) & 255) / 255), toLinear(((hex >> 8) & 255) / 255), toLinear((hex & 255) / 255)];
}

/** Linear RGB (channels clamped to `[0, 1]`) as a hexadecimal sRGB colour, the form the engine's components take. */
export function linearToHex(c: Rgb): number {
    const byte = (v: number) => Math.round(255 * toSrgb(clamp01(v)));
    return (byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2]);
}

/** What the sky clock fixes at one sun elevation: colours in linear RGB, the rest in the units the components take. */
export interface SkyLook {
    /** the sky overhead, at the horizon, and the haze the horizon fades toward */
    zenith: Rgb;
    horizon: Rgb;
    haze: Rgb;
    hazeDensity: number;
    cloud: Rgb;
    /** star brightness, `0 … 1` */
    stars: number;
    /** the fog takes the sky's horizon colour, so the terrain fades into the sky where the two meet */
    fogColor: Rgb;
    fogDensity: number;
    ambientColor: Rgb;
    /** cd/m² */
    ambientBrightness: number;
    sunColor: Rgb;
    /** lux; `0` below `−2°` */
    sunIlluminance: number;
    /** lux; `0` above `−2°` */
    moonIlluminance: number;
    ev100: number;
    bloom: number;
}

interface LookRow {
    zenith: number;
    horizon: number;
    haze: number;
    hazeDensity: number;
    cloud: number;
    stars: number;
    fogDensity: number;
    ambient: number;
    ambientBrightness: number;
    sun: number;
    sunIlluminance: number;
    moonIlluminance: number;
    ev100: number;
    bloom: number;
}

/** A keyframe's colours are written in hexadecimal sRGB and held in linear RGB; the fog's colour is its horizon's. */
function keyframe(elevation: number, row: LookRow): { elevation: number; look: SkyLook } {
    return {
        elevation,
        look: {
            zenith: hexToLinear(row.zenith),
            horizon: hexToLinear(row.horizon),
            haze: hexToLinear(row.haze),
            hazeDensity: row.hazeDensity,
            cloud: hexToLinear(row.cloud),
            stars: row.stars,
            fogColor: hexToLinear(row.horizon),
            fogDensity: row.fogDensity,
            ambientColor: hexToLinear(row.ambient),
            ambientBrightness: row.ambientBrightness,
            sunColor: hexToLinear(row.sun),
            sunIlluminance: row.sunIlluminance,
            moonIlluminance: row.moonIlluminance,
            ev100: row.ev100,
            bloom: row.bloom,
        },
    };
}

/** The fog's density never falls below this (per metre): the terrain's edge, 600 m or more away, is then at least 95 % fogged. */
export const FOG_DENSITY_FLOOR = 0.005;
/**
 * The height fog's exponential falloff per metre of altitude: the fog thins with height, so the keyframes' densities
 * (all at least `0.012`) leave a ray from an eye up to `25 m` high to the terrain's edge `600 m` away at least `95 %` fogged.
 */
export const FOG_HEIGHT_FALLOFF = 0.08;

/**
 * The sky's light values by sun elevation, interpolated linearly in linear RGB and held at the ends. The `35°` and `55°`
 * rows are the exhibit's morning-to-afternoon look; a deep blue night with stars and a dim bluish moon lies at `−20°`;
 * dawn and dusk (`−2°` and `4°`) have an orange horizon and thicker fog; the exposure rises (a lower EV100) as the light
 * falls. Every row's `fogDensity` stays at or above {@link FOG_DENSITY_FLOOR}.
 */
export const KEYFRAMES: readonly { elevation: number; look: SkyLook }[] = [
    keyframe(-20, {
        zenith: 0x040a1c, horizon: 0x101c3e, haze: 0x16244e, hazeDensity: 0.01, cloud: 0x1c2644, stars: 0.7,
        fogDensity: 0.012, ambient: 0x3c4f96, ambientBrightness: 16, sun: 0xff6a40, sunIlluminance: 0, moonIlluminance: 90,
        ev100: 7.4, bloom: 0.25,
    }),
    keyframe(-8, {
        zenith: 0x0b1744, horizon: 0x453f7c, haze: 0x56508c, hazeDensity: 0.02, cloud: 0x3a3560, stars: 0.5,
        fogDensity: 0.016, ambient: 0x5362a6, ambientBrightness: 26, sun: 0xff6a40, sunIlluminance: 0, moonIlluminance: 60,
        ev100: 8.0, bloom: 0.28,
    }),
    keyframe(-2, {
        zenith: 0x1d2d66, horizon: 0xd9774e, haze: 0xe08c6a, hazeDensity: 0.03, cloud: 0xe58a72, stars: 0.08,
        fogDensity: 0.026, ambient: 0xa07f9c, ambientBrightness: 85, sun: 0xff7a3c, sunIlluminance: 0, moonIlluminance: 0,
        ev100: 8.9, bloom: 0.3,
    }),
    keyframe(4, {
        zenith: 0x3a5a9e, horizon: 0xf0a468, haze: 0xf2b886, hazeDensity: 0.025, cloud: 0xffc89a, stars: 0,
        fogDensity: 0.022, ambient: 0xe8b49c, ambientBrightness: 165, sun: 0xffa860, sunIlluminance: 800, moonIlluminance: 0,
        ev100: 9.4, bloom: 0.26,
    }),
    keyframe(15, {
        zenith: 0x3f78c8, horizon: 0xd8d0c8, haze: 0xe0dcd6, hazeDensity: 0.015, cloud: 0xfff0e0, stars: 0,
        fogDensity: 0.016, ambient: 0xdce0f0, ambientBrightness: 215, sun: 0xffdcaa, sunIlluminance: 2200, moonIlluminance: 0,
        ev100: 9.7, bloom: 0.2,
    }),
    keyframe(35, {
        zenith: 0x3f84d8, horizon: 0xbfd9f2, haze: 0xd5e6f5, hazeDensity: 0.01, cloud: 0xffffff, stars: 0,
        fogDensity: 0.012, ambient: 0xcfe2ff, ambientBrightness: 280, sun: 0xfff0d8, sunIlluminance: 3000, moonIlluminance: 0,
        ev100: 9.7, bloom: 0.2,
    }),
    keyframe(55, {
        zenith: 0x3f84d8, horizon: 0xbfd9f2, haze: 0xd5e6f5, hazeDensity: 0.01, cloud: 0xffffff, stars: 0,
        fogDensity: 0.012, ambient: 0xcfe2ff, ambientBrightness: 280, sun: 0xfff0d8, sunIlluminance: 3000, moonIlluminance: 0,
        ev100: 9.7, bloom: 0.2,
    }),
];

const mixNumber = (a: number, b: number, t: number) => a * (1 - t) + b * t;
const mixColour = (a: Rgb, b: Rgb, t: number): Rgb => [mixNumber(a[0], b[0], t), mixNumber(a[1], b[1], t), mixNumber(a[2], b[2], t)];

/**
 * The look at a sun elevation (degrees): linear in the elevation between the two keyframes around it, held beyond the ends
 * (where it is the end keyframe's own look: callers read it and never write it).
 */
export function lookAt(elevation: number): SkyLook {
    const first = KEYFRAMES[0]!;
    const last = KEYFRAMES[KEYFRAMES.length - 1]!;
    if (elevation <= first.elevation) return first.look;
    if (elevation >= last.elevation) return last.look;
    let i = 1;
    while (KEYFRAMES[i]!.elevation < elevation) i++;
    const [a, b] = [KEYFRAMES[i - 1]!, KEYFRAMES[i]!];
    const t = (elevation - a.elevation) / (b.elevation - a.elevation);
    const [p, q] = [a.look, b.look];
    return {
        zenith: mixColour(p.zenith, q.zenith, t),
        horizon: mixColour(p.horizon, q.horizon, t),
        haze: mixColour(p.haze, q.haze, t),
        hazeDensity: mixNumber(p.hazeDensity, q.hazeDensity, t),
        cloud: mixColour(p.cloud, q.cloud, t),
        stars: mixNumber(p.stars, q.stars, t),
        fogColor: mixColour(p.fogColor, q.fogColor, t),
        fogDensity: mixNumber(p.fogDensity, q.fogDensity, t),
        ambientColor: mixColour(p.ambientColor, q.ambientColor, t),
        ambientBrightness: mixNumber(p.ambientBrightness, q.ambientBrightness, t),
        sunColor: mixColour(p.sunColor, q.sunColor, t),
        sunIlluminance: mixNumber(p.sunIlluminance, q.sunIlluminance, t),
        moonIlluminance: mixNumber(p.moonIlluminance, q.moonIlluminance, t),
        ev100: mixNumber(p.ev100, q.ev100, t),
        bloom: mixNumber(p.bloom, q.bloom, t),
    };
}

/** The visible disk of a light: its apparent size (radians), its brightness and its glow. */
export interface DiskLook {
    angularSize: number;
    intensity: number;
    glow: number;
}

/** The sun's disk when the sun stands high, in radians (the exhibit's stylised sun). */
export const SUN_ANGULAR_SIZE = 0.05;
/** The moon's disk is smaller: radians. */
export const MOON_ANGULAR_SIZE = 0.035;
/** The moon's light is pale and bluish (hexadecimal sRGB). */
export const MOON_COLOR = 0xcfdcff;

/** A disk fades in over the six degrees around the horizon: fully there at `3°` and above, gone at `−3°` and below. */
const diskFade = (elevation: number) => smoothstep01(clamp01((elevation + 3) / 6));

/** Everything the sky clock fixes at one presentation time. */
export interface SkyLights {
    time: number;
    /** the sun's elevation, degrees */
    elevation: number;
    night: number;
    /** unit directions toward the sun and the moon, render coordinates */
    sunDirection: Vec3;
    moonDirection: Vec3;
    look: SkyLook;
    cloudCoverage: number;
    timeOfDay: string;
    /** the light whose shadow map is enabled: whichever is the brighter, the sun on a tie */
    shadowCaster: "sun" | "moon";
    sunDisk: DiskLook;
    moonDisk: DiskLook;
}

/** The sky clock at `time`: directions, the interpolated look, the night level, the cloud coverage and the shadow caster. */
export function lightsAt(time: number): SkyLights {
    const elevation = sunElevation(time);
    const look = lookAt(elevation);
    const sunFade = diskFade(elevation);
    const moonFade = diskFade(-elevation);
    return {
        time,
        elevation,
        night: nightAtElevation(elevation),
        sunDirection: sunDirection(time),
        moonDirection: moonDirection(time),
        look,
        cloudCoverage: cloudCoverage(time),
        timeOfDay: timeOfDay(time),
        shadowCaster: look.sunIlluminance >= look.moonIlluminance ? "sun" : "moon",
        sunDisk: { angularSize: SUN_ANGULAR_SIZE, intensity: sunFade, glow: 0.9 * sunFade },
        moonDisk: { angularSize: MOON_ANGULAR_SIZE, intensity: 0.8 * moonFade, glow: 0.25 * moonFade },
    };
}

/** The entities the sky clock drives (`-1` until the scene creates them). */
export interface SkyEntitiesValue {
    sun: number;
    moon: number;
    sky: number;
    fog: number;
    /** the camera carrying the exposure and the bloom */
    camera: number;
}

export const SkyEntities: Resource<SkyEntitiesValue> = {
    create: () => ({ sun: -1, moon: -1, sky: -1, fog: -1, camera: -1 }),
};

/**
 * Write the sky clock's values for `time` into the sun and the moon (rotation, colour, illuminance, shadow flag, disk),
 * the sky, the fog, the global ambient light and the camera's exposure and bloom.
 * @spec NC-ZOO-VIEW-024
 */
export function applySky(world: World, time: number): void {
    const rig = world.resource(SkyEntities);
    const lights = lightsAt(time);
    const { look } = lights;
    const hex = linearToHex;

    const transform = world.storage(Transform);
    const light = world.storage(DirectionalLight);
    const disk = world.storage(SunDisk);
    const aim = (eid: number, toward: Vec3) => {
        // a directional light travels along its entity's local −Z: away from the body it stands for
        const [x, y, z, w] = lookAtRotation(0, 0, 0, -toward[0], -toward[1], -toward[2]);
        transform.rotation.set(eid, x, y, z, w);
    };
    if (rig.sun >= 0) {
        aim(rig.sun, lights.sunDirection);
        light.color.set(rig.sun, hex(look.sunColor));
        light.illuminance.set(rig.sun, look.sunIlluminance);
        light.shadowMapsEnabled.set(rig.sun, lights.shadowCaster === "sun" ? 1 : 0);
        disk.angularSize.set(rig.sun, lights.sunDisk.angularSize);
        disk.intensity.set(rig.sun, lights.sunDisk.intensity);
        disk.glow.set(rig.sun, lights.sunDisk.glow);
    }
    if (rig.moon >= 0) {
        aim(rig.moon, lights.moonDirection);
        light.illuminance.set(rig.moon, look.moonIlluminance);
        light.shadowMapsEnabled.set(rig.moon, lights.shadowCaster === "moon" ? 1 : 0);
        disk.angularSize.set(rig.moon, lights.moonDisk.angularSize);
        disk.intensity.set(rig.moon, lights.moonDisk.intensity);
        disk.glow.set(rig.moon, lights.moonDisk.glow);
    }
    if (rig.sky >= 0) {
        const sky = world.storage(Sky);
        sky.zenith.set(rig.sky, hex(look.zenith));
        sky.horizon.set(rig.sky, hex(look.horizon));
        sky.hazeColor.set(rig.sky, hex(look.haze));
        sky.hazeDensity.set(rig.sky, look.hazeDensity);
        sky.cloudColor.set(rig.sky, hex(look.cloud));
        sky.cloudCoverage.set(rig.sky, lights.cloudCoverage);
        sky.starIntensity.set(rig.sky, look.stars);
    }
    if (rig.fog >= 0) {
        const fog = world.storage(Fog);
        fog.color.set(rig.fog, hex(look.fogColor));
        fog.density.set(rig.fog, look.fogDensity);
    }
    const ambient = world.resource(GlobalAmbientLight);
    ambient.color = hex(look.ambientColor);
    ambient.brightness = look.ambientBrightness;
    if (rig.camera >= 0) {
        world.storage(Exposure).ev100.set(rig.camera, look.ev100);
        world.storage(Bloom).intensity.set(rig.camera, look.bloom);
    }
}

/**
 * `Murmuration/Sky` (simulation group): sets the sun, the moon, the sky, the fog, the ambient light, the exposure and the
 * bloom from the sky clock at the presentation time (zoo-design.md §8.9). Shadows come from the brighter light only.
 * @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-019
 */
export const SkySystem: System = {
    name: "Murmuration/Sky",
    group: "simulation",
    update(world) {
        applySky(world, world.time.elapsed);
    },
};
