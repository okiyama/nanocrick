import { describe, expect, test } from "bun:test";
import { sequence } from "../src/plugin/mesh";
import {
    cloudCoverage,
    DAY_S,
    FOG_DENSITY_FLOOR,
    FOG_HEIGHT_FALLOFF,
    hexToLinear,
    KEYFRAMES,
    lightsAt,
    linearToHex,
    lookAt,
    moonDirection,
    nightAtElevation,
    nightLevel,
    SUN_TILT_DEG,
    type SkyLook,
    sunAngle,
    sunDirection,
    sunElevation,
    T0_S,
    timeOfDay,
} from "../src/plugin/sky";

const DEG = Math.PI / 180;
const TILT = 55 * DEG;
/** Presentation times (seconds) of the sky clock's landmarks: θ = 0 (sunrise, 06:00), π/2 (noon), π (sunset, 18:00), 3π/2 (midnight). */
const SUNRISE = 576;
const NOON = 36;
const SUNSET = 216;
const MIDNIGHT = 396;

const COLOURS = ["zenith", "horizon", "haze", "cloud", "fogColor", "ambientColor", "sunColor"] as const;
const NUMBERS = ["hazeDensity", "stars", "fogDensity", "ambientBrightness", "sunIlluminance", "moonIlluminance", "ev100", "bloom"] as const;

describe("the sky clock", () => {
    // @spec NC-ZOO-VIEW-024
    test("a day lasts 720 s and the exhibit opens mid-morning: θ = 2π × (time + 144 s) / 720 s, so θ = 0.4 π at time 0", () => {
        expect(DAY_S).toBe(720);
        expect(T0_S).toBe(144);
        expect(sunAngle(0)).toBeCloseTo(0.4 * Math.PI, 12);
        expect(sunAngle(SUNSET)).toBeCloseTo(Math.PI, 12);
        expect(sunAngle(720)).toBeCloseTo(sunAngle(0) + 2 * Math.PI, 12);
        expect(sunAngle(SUNRISE)).toBeCloseTo(2 * Math.PI, 12);
    });

    // @spec NC-ZOO-VIEW-024
    test("the sun's direction is (cos θ, sin θ × sin 55°, sin θ × cos 55°) in render coordinates and the moon's is its negation", () => {
        expect(SUN_TILT_DEG).toBe(55);
        for (const time of [0, 1, 17.5, 144, 300, 396, 500, 684, 719.9, 1234.5]) {
            const theta = (2 * Math.PI * (time + 144)) / 720;
            const sun = sunDirection(time);
            expect(sun[0]).toBeCloseTo(Math.cos(theta), 12);
            expect(sun[1]).toBeCloseTo(Math.sin(theta) * Math.sin(TILT), 12);
            expect(sun[2]).toBeCloseTo(Math.sin(theta) * Math.cos(TILT), 12);
            expect(Math.hypot(...sun)).toBeCloseTo(1, 12);
            const moon = moonDirection(time);
            for (let k = 0; k < 3; k++) expect(moon[k]!).toBeCloseTo(-sun[k]!, 12);
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("it rises at render +x, stands 55° over render +z (world −y) at noon, sets at −x, and passes under the horizon at night", () => {
        const at = (time: number) => sunDirection(time);
        expect(at(SUNRISE)[0]).toBeCloseTo(1, 12);
        expect(at(SUNRISE)[1]).toBeCloseTo(0, 12);
        expect(at(NOON)[0]).toBeCloseTo(0, 12);
        expect(at(NOON)[1]).toBeCloseTo(Math.sin(TILT), 12);
        expect(at(NOON)[2]).toBeCloseTo(Math.cos(TILT), 12);
        expect(at(SUNSET)[0]).toBeCloseTo(-1, 12);
        expect(at(MIDNIGHT)[1]).toBeCloseTo(-Math.sin(TILT), 12);
        expect(at(MIDNIGHT)[2]).toBeCloseTo(-Math.cos(TILT), 12);
    });

    // @spec NC-ZOO-VIEW-024
    test("the sun's elevation e = asin(sin θ × sin 55°): about 51° at time 0, 55° at noon, 0° at sunrise and sunset, −55° at midnight", () => {
        expect(sunElevation(0)).toBeCloseTo(51.17, 1);
        expect(sunElevation(0)).toBeGreaterThanOrEqual(50); // NC-ZOO-CONF-008's day premise
        expect(sunElevation(NOON)).toBeCloseTo(55, 9);
        expect(sunElevation(SUNRISE)).toBeCloseTo(0, 9);
        expect(sunElevation(SUNSET)).toBeCloseTo(0, 9);
        expect(sunElevation(MIDNIGHT)).toBeCloseTo(-55, 9);
        expect(sunElevation(MIDNIGHT)).toBeLessThanOrEqual(-50); // NC-ZOO-CONF-008's night premise
        for (const time of [0, 33, 200, 400, 650]) expect(sunElevation(time + 720)).toBeCloseTo(sunElevation(time), 9);
        const rand = sequence(0x5b1);
        for (let k = 0; k < 200; k++) {
            const time = rand() * 1440;
            expect(sunElevation(time)).toBeCloseTo(Math.asin(sunDirection(time)[1]) / DEG, 9);
            expect(Math.abs(sunElevation(time))).toBeLessThanOrEqual(55 + 1e-9);
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("night = smoothstep(−1°, −10°, e): 0 from −1° up, 1 from −10° down, 0.5 halfway, falling with the elevation", () => {
        expect(nightAtElevation(55)).toBe(0);
        expect(nightAtElevation(0)).toBe(0);
        expect(nightAtElevation(-1)).toBe(0);
        expect(nightAtElevation(-10)).toBe(1);
        expect(nightAtElevation(-55)).toBe(1);
        expect(nightAtElevation(-5.5)).toBeCloseTo(0.5, 12);
        for (const e of [-1.5, -3, -4.4, -7, -9.5]) {
            const t = (e - -1) / (-10 - -1);
            expect(nightAtElevation(e)).toBeCloseTo(t * t * (3 - 2 * t), 12);
        }
        let previous = -1;
        for (let e = 5; e >= -20; e -= 0.1) {
            const night = nightAtElevation(e);
            expect(night).toBeGreaterThanOrEqual(previous);
            previous = night;
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("the night level of a presentation time is 0 at time 0 and 1 at time 396 s", () => {
        expect(nightLevel(0)).toBe(0);
        expect(nightLevel(MIDNIGHT)).toBe(1);
        expect(nightLevel(NOON)).toBe(0);
        expect(nightLevel(SUNSET)).toBe(0);
        for (const time of [10, 150, 200, 260, 330, 470, 520]) expect(nightLevel(time)).toBeCloseTo(nightAtElevation(sunElevation(time)), 12);
    });

    // @spec NC-ZOO-VIEW-024
    test("the time of day is hh:mm with dawn at 06:00: 10:48 at time 0, 06:00 at sunrise, 12:00 at noon, 18:00 at sunset, 00:00 at midnight", () => {
        expect(timeOfDay(0)).toBe("10:48");
        expect(timeOfDay(SUNRISE)).toBe("06:00");
        expect(timeOfDay(NOON)).toBe("12:00");
        expect(timeOfDay(SUNSET)).toBe("18:00");
        expect(timeOfDay(MIDNIGHT)).toBe("00:00");
        expect(timeOfDay(720)).toBe("10:48"); // the day repeats
        expect(timeOfDay(0.4)).toBe("10:48");
        expect(timeOfDay(0.5)).toBe("10:49"); // one presentation second is two sky minutes
        expect(timeOfDay(315)).toBe("21:18");
        expect(timeOfDay(395.9)).toBe("23:59");
    });

    // @spec NC-ZOO-VIEW-024
    test("the time of day is (6 + 24 × θ / 2π) mod 24 hours, truncated to the minute", () => {
        const rand = sequence(0x70d);
        for (let k = 0; k < 300; k++) {
            const time = rand() * 3000;
            const hour = (((6 + (24 * sunAngle(time)) / (2 * Math.PI)) % 24) + 24) % 24;
            const minutes = Math.floor(hour * 60 + 1e-6);
            const want = `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
            expect(timeOfDay(time), `time ${time}`).toBe(want);
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("cloud coverage drifts as 0.3 + 0.18 × sin(2π time / 1100) + 0.08 × sin(2π time / 330)", () => {
        expect(cloudCoverage(0)).toBeCloseTo(0.3, 12);
        for (const time of [1, 55, 275, 330, 412.5, 999, 1100, 5000]) {
            const want = 0.3 + 0.18 * Math.sin((2 * Math.PI * time) / 1100) + 0.08 * Math.sin((2 * Math.PI * time) / 330);
            expect(cloudCoverage(time)).toBeCloseTo(want, 12);
        }
        for (let time = 0; time < 5000; time += 7) {
            expect(cloudCoverage(time)).toBeGreaterThanOrEqual(0.04 - 1e-12);
            expect(cloudCoverage(time)).toBeLessThanOrEqual(0.56 + 1e-12);
        }
    });
});

describe("the keyframes by sun elevation", () => {
    const frames = KEYFRAMES;

    // @spec NC-ZOO-VIEW-024
    test("sit at −20°, −8°, −2°, 4°, 15°, 35° and 55°, and each carries every field", () => {
        expect(frames.map((f) => f.elevation)).toEqual([-20, -8, -2, 4, 15, 35, 55]);
        for (const frame of frames) {
            for (const name of COLOURS) {
                expect(frame.look[name].length).toBe(3);
                for (const c of frame.look[name]) {
                    expect(c).toBeGreaterThanOrEqual(0);
                    expect(c).toBeLessThanOrEqual(1);
                }
            }
            for (const name of NUMBERS) expect(Number.isFinite(frame.look[name]), `${frame.elevation}° ${name}`).toBe(true);
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("a look at a keyframe's elevation is that keyframe, and the ends hold: below −20° and above 55° nothing changes", () => {
        for (const frame of frames) expect(lookAt(frame.elevation)).toEqual(frame.look);
        expect(lookAt(-20.5)).toEqual(frames[0]!.look);
        expect(lookAt(-90)).toEqual(frames[0]!.look);
        expect(lookAt(55.5)).toEqual(frames[6]!.look);
        expect(lookAt(90)).toEqual(frames[6]!.look);
    });

    // @spec NC-ZOO-VIEW-024
    test("between two keyframes every field is linear in the elevation, colours in linear RGB", () => {
        expect(frames.length).toBe(7);
        for (let i = 0; i + 1 < frames.length; i++) {
            const [a, b] = [frames[i]!, frames[i + 1]!];
            for (const t of [0.1, 0.25, 0.5, 0.9]) {
                const look = lookAt(a.elevation + t * (b.elevation - a.elevation));
                for (const name of COLOURS)
                    for (let ch = 0; ch < 3; ch++)
                        expect(look[name][ch]!, `${a.elevation}°→${b.elevation}° ${name}[${ch}] at ${t}`).toBeCloseTo(a.look[name][ch]! + (b.look[name][ch]! - a.look[name][ch]!) * t, 12);
                for (const name of NUMBERS)
                    expect(look[name], `${a.elevation}°→${b.elevation}° ${name} at ${t}`).toBeCloseTo(a.look[name] + (b.look[name] - a.look[name]) * t, 9);
            }
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("the colours are authored as hex sRGB and interpolated after conversion to linear: the midpoint of black and white is 0.5 linear, 0xbc in sRGB", () => {
        expect(linearToHex([0.5, 0.5, 0.5])).toBe(0xbcbcbc);
        expect(hexToLinear(0xffffff)).toEqual([1, 1, 1]);
        expect(hexToLinear(0x000000)).toEqual([0, 0, 0]);
        for (const hex of [0x000000, 0x3f84d8, 0xbfd9f2, 0xfff0d8, 0x0a1330, 0x020409, 0xffffff, 0x7f7f7f, 0x010101])
            expect(linearToHex(hexToLinear(hex)), hex.toString(16)).toBe(hex);
        const rand = sequence(0xc01);
        for (let k = 0; k < 500; k++) {
            const hex = Math.floor(rand() * 0x1000000);
            expect(linearToHex(hexToLinear(hex))).toBe(hex);
        }
        expect(linearToHex([-0.5, 2, 0.5])).toBe(0x00ffbc); // out-of-range channels clamp
    });

    // @spec NC-ZOO-VIEW-024
    test("the sun's illuminance is 0 below −2° and positive above it; the moon's is 0 above −2° and positive below it", () => {
        for (let e = -90; e <= -2; e += 0.25) expect(lookAt(e).sunIlluminance, `${e}°`).toBe(0);
        for (let e = -1.999; e <= 55; e += 0.5) expect(lookAt(e).sunIlluminance, `${e}°`).toBeGreaterThan(0);
        for (let e = -2; e <= 90; e += 0.25) expect(lookAt(e).moonIlluminance, `${e}°`).toBe(0);
        for (let e = -90; e < -2.001; e += 0.5) expect(lookAt(e).moonIlluminance, `${e}°`).toBeGreaterThan(0);
        // in the deep night the moon lights the land more weakly than the sun does by day
        expect(lookAt(-20).moonIlluminance).toBeLessThan(lookAt(55).sunIlluminance / 10);
    });

    // @spec NC-ZOO-VIEW-024
    test("the star intensity is 0 at 55° and positive at −20°, and the stars come out as the sun sinks", () => {
        expect(lookAt(55).stars).toBe(0);
        expect(lookAt(-20).stars).toBeGreaterThan(0);
        let previous = Infinity;
        for (let e = -30; e <= 60; e += 0.5) {
            expect(lookAt(e).stars).toBeLessThanOrEqual(previous + 1e-12);
            previous = lookAt(e).stars;
        }
    });

    // @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-023
    test("the fog is coloured by the sky's horizon colour at every elevation", () => {
        expect(frames.length).toBe(7);
        expect(frames[6]!.look.horizon.every((c) => c > 0)).toBe(true); // a lit horizon, not black
        for (const frame of frames) expect(frame.look.fogColor).toEqual(frame.look.horizon);
        for (let e = -30; e <= 60; e += 0.37) expect(lookAt(e).fogColor).toEqual(lookAt(e).horizon);
    });

    // @spec NC-ZOO-VIEW-023
    test("the fog's density is at least 0.005 per metre at every keyframe and so at every elevation, thicker at dawn and dusk than at noon", () => {
        expect(FOG_DENSITY_FLOOR).toBe(0.005);
        for (const frame of frames) expect(frame.look.fogDensity, `${frame.elevation}°`).toBeGreaterThanOrEqual(0.005);
        for (let e = -90; e <= 90; e += 0.1) expect(lookAt(e).fogDensity, `${e}°`).toBeGreaterThanOrEqual(0.005);
        for (let time = 0; time < 720; time += 0.5) expect(lightsAt(time).look.fogDensity, `time ${time}`).toBeGreaterThanOrEqual(0.005);
        // a ray of 600 m through fog of the floor's density loses at least 95 % of its light: e^(−0.005 × 600) = 0.0498
        expect(Math.exp(-0.005 * 600)).toBeLessThan(0.05);
        expect(lookAt(-2).fogDensity).toBeGreaterThan(lookAt(55).fogDensity);
        expect(lookAt(4).fogDensity).toBeGreaterThan(lookAt(55).fogDensity);
    });

    // @spec NC-ZOO-VIEW-023
    test("the height fog thins with altitude, yet a ray from an eye up to 25 m high to the terrain's edge 600 m away still loses at least 95 % of its light at the thinnest keyframe", () => {
        // the fog's density at height h is ρ × e^(−k h): along a ray falling from h0 to the ground over 600 m the optical depth is ρ × 600 × (1 − e^(−k h0)) / (k h0)
        const thinnest = Math.min(...frames.map((f) => f.look.fogDensity));
        expect(thinnest).toBeGreaterThanOrEqual(0.012);
        for (const eye of [1, 5, 10, 15, 20, 25]) {
            const depth = (thinnest * 600 * (1 - Math.exp(-FOG_HEIGHT_FALLOFF * eye))) / (FOG_HEIGHT_FALLOFF * eye);
            expect(Math.exp(-depth), `eye ${eye} m`).toBeLessThanOrEqual(0.05);
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("the afternoon look holds from 35° to 55°; the dawn and dusk keyframes are warmer and foggier than noon; the night is darker and bluer", () => {
        expect(lookAt(35)).toEqual(lookAt(55));
        const day = lookAt(55);
        const dusk = lookAt(-2);
        const night = lookAt(-20);
        expect(dusk.fogDensity).toBeGreaterThan(day.fogDensity);
        expect(dusk.horizon[0]).toBeGreaterThan(2 * dusk.horizon[2]); // an orange horizon: red well above blue
        expect(dusk.horizon[0]).toBeGreaterThan(dusk.horizon[1]);
        const luma = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
        expect(luma(night.zenith)).toBeLessThan(0.02 * luma(day.zenith));
        expect(night.zenith[2]).toBeGreaterThan(night.zenith[0]); // deep blue
        expect(night.ambientBrightness).toBeLessThan(day.ambientBrightness / 5);
        // the exposure rises (a lower EV100) as the light falls, so a moonlit scene is not black
        expect(night.ev100).toBeLessThan(day.ev100);
    });
});

describe("lightsAt(time)", () => {
    // @spec NC-ZOO-VIEW-024
    test("gives the elevation, the night level, both directions, the interpolated look and the cloud coverage of the time", () => {
        for (const time of [0, 100, 144, 250, 324, 420, 504, 600, 684]) {
            const lights = lightsAt(time);
            expect(lights.elevation).toBeCloseTo(sunElevation(time), 12);
            expect(lights.night).toBe(nightLevel(time));
            expect(lights.sunDirection).toEqual(sunDirection(time));
            expect(lights.moonDirection).toEqual(moonDirection(time));
            expect(lights.look).toEqual(lookAt(lights.elevation));
            expect(lights.cloudCoverage).toBe(cloudCoverage(time));
            expect(lights.timeOfDay).toBe(timeOfDay(time));
        }
    });

    // @spec NC-ZOO-VIEW-024
    test("shadows are cast by whichever light is the brighter: the sun by day, the moon by night, the sun on a tie", () => {
        expect(lightsAt(0).shadowCaster).toBe("sun");
        expect(lightsAt(NOON).shadowCaster).toBe("sun");
        expect(lightsAt(MIDNIGHT).shadowCaster).toBe("moon");
        const rand = sequence(0x5ad);
        let suns = 0;
        let moons = 0;
        for (let k = 0; k < 400; k++) {
            const lights = lightsAt(rand() * 720);
            const { sunIlluminance, moonIlluminance } = lights.look;
            expect(lights.shadowCaster).toBe(sunIlluminance >= moonIlluminance ? "sun" : "moon");
            if (lights.shadowCaster === "sun") suns++;
            else moons++;
        }
        expect(suns).toBeGreaterThan(100);
        expect(moons).toBeGreaterThan(50);
    });

    // @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-019
    test("the sun and the moon each carry a disk: the sun's is visible while the sun stands above the horizon, the moon's while the sun is below it", () => {
        const day = lightsAt(0);
        expect(day.sunDisk.intensity).toBeGreaterThan(0);
        expect(day.moonDisk.intensity).toBe(0);
        const night = lightsAt(MIDNIGHT);
        expect(night.sunDisk.intensity).toBe(0);
        expect(night.moonDisk.intensity).toBeGreaterThan(0);
        // the moon's disk is smaller and paler than the sun's
        expect(night.moonDisk.angularSize).toBeLessThan(day.sunDisk.angularSize);
    });

    // @spec NC-ZOO-VIEW-024
    test("at time 0 the look is the exhibit's mid-morning sky: blue zenith, pale horizon, warm sun at 3,000 lux, no moon, no stars", () => {
        expect(timeOfDay(0)).toBe("10:48");
        expect(lightsAt(0).elevation).toBeCloseTo(51.17, 1);
        const { look } = lightsAt(0);
        expect(linearToHex(look.zenith)).toBe(0x3f84d8);
        expect(linearToHex(look.horizon)).toBe(0xbfd9f2);
        expect(linearToHex(look.sunColor)).toBe(0xfff0d8);
        expect(look.sunIlluminance).toBe(3000);
        expect(look.moonIlluminance).toBe(0);
        expect(look.stars).toBe(0);
        expect(look.ev100).toBeCloseTo(9.7, 9);
    });
});

// a typed reference so a renamed field fails the type check rather than a run
const _fields: (keyof SkyLook)[] = [...COLOURS, ...NUMBERS];
void _fields;
