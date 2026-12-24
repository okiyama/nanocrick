import { describe, expect, test } from "bun:test";
import {
    BAND_DEFAULT,
    bandFromQuery,
    BANDS,
    capacityFromQuery,
    DEFAULT_CAPACITY,
    fitCapacity,
    FUTURES_DEFAULT,
    FUTURES_MAX,
    FUTURES_MIN,
    futuresFromQuery,
    resolveCapacity,
    SLOTS_MAX,
    SLOTS_MIN,
} from "../src/plugin/capacity";
import { CONSTS } from "../src/sim/consts";

/** `STATIC_SLOTS + boids + bugs + 1`: the slots a load needs (the `+ 1` is the harrier). */
const needed = (c: { boids: number; bugs: number }) => CONSTS.STATIC_SLOTS + c.boids + c.bugs + 1;

describe("the load defaults (zoo-design.md §8.3)", () => {
    // @spec NC-ZOO-VIEW-014
    test("with no query the page loads 4,096 boids and 512 bugs into 8,192 slots", () => {
        expect(DEFAULT_CAPACITY).toEqual({ slots: 8192, boids: 4096, bugs: 512 });
        expect(capacityFromQuery("")).toEqual({ slots: 8192, boids: 4096, bugs: 512 });
        expect(capacityFromQuery("?")).toEqual({ slots: 8192, boids: 4096, bugs: 512 });
        expect(capacityFromQuery("?theme=dark&x=1")).toEqual({ slots: 8192, boids: 4096, bugs: 512 }); // other parameters are not ours
    });

    // @spec NC-ZOO-VIEW-014
    test("slots are clamped to 128..65536", () => {
        expect([SLOTS_MIN, SLOTS_MAX]).toEqual([128, 65536]);
        expect(capacityFromQuery("?slots=127&boids=0&bugs=0").slots).toBe(128);
        expect(capacityFromQuery("?slots=128&boids=0&bugs=0").slots).toBe(128);
        expect(capacityFromQuery("?slots=0&boids=0&bugs=0").slots).toBe(128);
        expect(capacityFromQuery("?slots=-40&boids=0&bugs=0").slots).toBe(128);
        expect(capacityFromQuery("?slots=65536").slots).toBe(65536);
        expect(capacityFromQuery("?slots=65537").slots).toBe(65536);
        expect(capacityFromQuery("?slots=99999999999").slots).toBe(65536);
    });

    // @spec NC-ZOO-VIEW-014
    test("the parameters may come in any order, with or without the leading question mark, and the first of a repeated one counts", () => {
        const want = { slots: 1024, boids: 300, bugs: 40 };
        expect(capacityFromQuery("?slots=1024&boids=300&bugs=40")).toEqual(want);
        expect(capacityFromQuery("bugs=40&slots=1024&boids=300")).toEqual(want);
        expect(capacityFromQuery("?boids=300&boids=999&bugs=40&slots=1024")).toEqual(want);
    });

    // @spec NC-ZOO-VIEW-014
    test("a value that is not a number leaves that parameter at its default; zero is a number", () => {
        expect(capacityFromQuery("?boids=lots")).toEqual(DEFAULT_CAPACITY);
        expect(capacityFromQuery("?boids=&bugs=&slots=")).toEqual(DEFAULT_CAPACITY);
        expect(capacityFromQuery("?slots=NaN&bugs=1e999x")).toEqual(DEFAULT_CAPACITY);
        expect(capacityFromQuery("?bugs=0")).toEqual({ slots: 8192, boids: 4096, bugs: 0 });
        expect(capacityFromQuery("?boids=0&bugs=0")).toEqual({ slots: 8192, boids: 0, bugs: 0 });
        expect(capacityFromQuery("?boids=-5")).toEqual({ slots: 8192, boids: 0, bugs: 512 }); // a negative count is none
        expect(capacityFromQuery("?boids=100.9")).toEqual({ slots: 8192, boids: 100, bugs: 512 }); // whole entities
    });
});

describe("fitting the load into the slots (zoo-design.md §8.3)", () => {
    // @spec NC-ZOO-VIEW-014
    test("a load that fits is left alone, the last fitting one included", () => {
        expect(fitCapacity({ slots: 8192, boids: 4096, bugs: 512 })).toEqual({ slots: 8192, boids: 4096, bugs: 512 });
        expect(fitCapacity({ slots: 4673, boids: 4096, bugs: 512 })).toEqual({ slots: 4673, boids: 4096, bugs: 512 }); // 64 + 4096 + 512 + 1
        expect(fitCapacity({ slots: 128, boids: 63, bugs: 0 })).toEqual({ slots: 128, boids: 63, bugs: 0 });
    });

    // @spec NC-ZOO-VIEW-014
    test("bugs are reduced first, and only as far as the fit needs", () => {
        expect(fitCapacity({ slots: 4672, boids: 4096, bugs: 512 })).toEqual({ slots: 4672, boids: 4096, bugs: 511 });
        expect(fitCapacity({ slots: 4200, boids: 4096, bugs: 512 })).toEqual({ slots: 4200, boids: 4096, bugs: 39 });
        expect(fitCapacity({ slots: 4161, boids: 4096, bugs: 512 })).toEqual({ slots: 4161, boids: 4096, bugs: 0 }); // 64 + 4096 + 1: no room left
    });

    // @spec NC-ZOO-VIEW-014
    test("boids are reduced only once no bug is left, down to the slots that remain", () => {
        expect(fitCapacity({ slots: 4160, boids: 4096, bugs: 512 })).toEqual({ slots: 4160, boids: 4095, bugs: 0 });
        expect(fitCapacity({ slots: 1000, boids: 4096, bugs: 512 })).toEqual({ slots: 1000, boids: 935, bugs: 0 });
        expect(fitCapacity({ slots: 128, boids: 4096, bugs: 512 })).toEqual({ slots: 128, boids: 63, bugs: 0 });
    });

    // @spec NC-ZOO-VIEW-014
    test("the largest load 65,536 slots allow keeps its bugs; asking for more boids than that costs the bugs first", () => {
        expect(fitCapacity({ slots: 65536, boids: 64959, bugs: 512 })).toEqual({ slots: 65536, boids: 64959, bugs: 512 });
        expect(capacityFromQuery("?boids=64959&bugs=512&slots=65536")).toEqual({ slots: 65536, boids: 64959, bugs: 512 });
        expect(capacityFromQuery("?boids=65000&bugs=512&slots=65536")).toEqual({ slots: 65536, boids: 65000, bugs: 471 });
        expect(capacityFromQuery("?boids=70000&bugs=512&slots=65536")).toEqual({ slots: 65536, boids: 65471, bugs: 0 });
    });

    // @spec NC-ZOO-VIEW-014
    test("for any request the result fits (64 + boids + bugs + 1 ≤ slots), asks for no more than was asked, and takes away no more than the fit needs", () => {
        let seed = 12345;
        const random = (max: number) => {
            seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
            return Math.floor((seed / 4294967296) * (max + 1));
        };
        for (let i = 0; i < 2000; i++) {
            const request = { slots: SLOTS_MIN + random(SLOTS_MAX - SLOTS_MIN), boids: random(80000), bugs: random(3000) };
            const got = fitCapacity(request);
            expect(got.slots).toBe(request.slots);
            expect(needed(got), JSON.stringify(request)).toBeLessThanOrEqual(request.slots);
            expect(got.boids).toBeLessThanOrEqual(request.boids);
            expect(got.bugs).toBeLessThanOrEqual(request.bugs);
            if (needed(request) <= request.slots) expect(got).toEqual(request);
            else expect(needed(got), JSON.stringify(request)).toBe(request.slots); // reduced to exactly the room, no further
            if (got.boids < request.boids) expect(got.bugs).toBe(0); // boids give way only once the bugs are gone
        }
    });
});

describe("the URL query (zoo-design.md §8.3)", () => {
    // @spec NC-ZOO-VIEW-014
    test("the query is clamped, then fitted: the three numbers an operator types always make a loadable exhibit", () => {
        for (const query of ["?slots=1&boids=9&bugs=9", "?slots=65536&boids=70000&bugs=512", "?slots=129&boids=4096", "?slots=300&bugs=300", "?boids=99999"]) {
            const c = capacityFromQuery(query);
            expect(c.slots, query).toBeGreaterThanOrEqual(SLOTS_MIN);
            expect(c.slots, query).toBeLessThanOrEqual(SLOTS_MAX);
            expect(needed(c), query).toBeLessThanOrEqual(c.slots);
        }
        expect(capacityFromQuery("?slots=1&boids=9&bugs=9")).toEqual({ slots: 128, boids: 9, bugs: 9 });
        expect(capacityFromQuery("?slots=300&bugs=300")).toEqual({ slots: 300, boids: 235, bugs: 0 });
    });
});

describe("configuration over the query (headless tests)", () => {
    // @spec NC-ZOO-VIEW-014
    test("an explicit count wins over the query and the defaults; the rest come from the query, then the defaults", () => {
        expect(resolveCapacity({}, "")).toEqual(DEFAULT_CAPACITY);
        expect(resolveCapacity({ boids: 100 }, "?slots=1024&bugs=7&boids=999")).toEqual({ slots: 1024, boids: 100, bugs: 7 });
        expect(resolveCapacity({ slots: 512, bugs: 0 }, "?slots=2048&boids=200")).toEqual({ slots: 512, boids: 200, bugs: 0 });
    });

    // @spec NC-ZOO-VIEW-014
    test("the load is fitted into an explicit slot count too, and an explicit slot count is not clamped: nz_create is the one to refuse it", () => {
        expect(resolveCapacity({ slots: 300 }, "?boids=4096")).toEqual({ slots: 300, boids: 235, bugs: 0 });
        expect(resolveCapacity({ slots: 0 }, "")).toEqual({ slots: 0, boids: 0, bugs: 0 });
        expect(resolveCapacity({ slots: 70000 }, "")).toEqual({ slots: 70000, boids: 4096, bugs: 512 });
    });
});

describe("the fan's query parameters `futures` and `band` (zoo-design.md §8.10)", () => {
    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-025, NC-ZOO-VIEW-035
    test("the constants: futures defaults to 64 within 2..49, band to 60 among 144, 60 and 20", () => {
        expect([FUTURES_DEFAULT, FUTURES_MIN, FUTURES_MAX]).toEqual([64, 2, 49]);
        expect(BAND_DEFAULT).toBe(60);
        expect([...BANDS]).toEqual([144, 60, 20]);
    });

    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-025
    test("futures: with no value, or none that is a number, the default 64 is taken and the clamp makes it 49", () => {
        for (const query of ["", "?", "?boids=10", "?futures=", "?futures=lots", "?futures=NaN", "?futures=1e999x", "?futures=Infinity"])
            expect(futuresFromQuery(query), query).toBe(49);
    });

    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-025
    test("futures is clamped to 2..49", () => {
        const cases: [string, number][] = [
            ["?futures=2", 2], ["?futures=3", 3], ["?futures=8", 8], ["?futures=48", 48], ["?futures=49", 49],
            ["?futures=50", 49], ["?futures=51", 49], ["?futures=64", 49], ["?futures=99999999999", 49],
            ["?futures=1", 2], ["?futures=0", 2], ["?futures=-5", 2], ["?futures=-0.5", 2],
        ];
        for (const [query, want] of cases) expect(futuresFromQuery(query), query).toBe(want);
    });

    // @spec NC-ZOO-VIEW-014
    test("futures follows the parse rule of the other parameters: a fraction is truncated, the first of a repeated one counts, order and the question mark do not matter", () => {
        expect(futuresFromQuery("?futures=7.9")).toBe(7);
        expect(futuresFromQuery("?futures=2.9")).toBe(2);
        expect(futuresFromQuery("?futures=1.9")).toBe(2); // truncated to 1, then clamped
        expect(futuresFromQuery("?futures=1e1")).toBe(10);
        expect(futuresFromQuery("?futures=12&futures=40")).toBe(12);
        expect(futuresFromQuery("boids=10&futures=9&slots=500")).toBe(9);
        expect(futuresFromQuery("?futures=%2012%20")).toBe(12); // surrounding spaces
    });

    // @spec NC-ZOO-VIEW-014, NC-ZOO-VIEW-035
    test("band is 144, 60 or 20, and the default 60 for anything else", () => {
        expect(bandFromQuery("?band=144")).toBe(144);
        expect(bandFromQuery("?band=60")).toBe(60);
        expect(bandFromQuery("?band=20")).toBe(20);
        for (const query of ["", "?", "?band=", "?band=fast", "?band=NaN", "?band=0", "?band=-60", "?band=59", "?band=61", "?band=19", "?band=21", "?band=143", "?band=145", "?band=1e3", "?band=14", "?band=2"])
            expect(bandFromQuery(query), query).toBe(60);
    });

    // @spec NC-ZOO-VIEW-014
    test("band follows the parse rule too: a fraction is truncated before the three are compared, the first of a repeated one counts", () => {
        expect(bandFromQuery("?band=144.9")).toBe(144);
        expect(bandFromQuery("?band=60.5")).toBe(60);
        expect(bandFromQuery("?band=20.99")).toBe(20);
        expect(bandFromQuery("?band=19.99")).toBe(60); // truncated to 19
        expect(bandFromQuery("?band=20&band=144")).toBe(20);
        expect(bandFromQuery("?band=bogus&band=144")).toBe(60); // the first counts, and it is not a number
        expect(bandFromQuery("futures=3&band=144&slots=500")).toBe(144);
    });

    // @spec NC-ZOO-VIEW-014
    test("neither parameter touches the load, and the load's parameters touch neither", () => {
        expect(capacityFromQuery("?futures=3&band=20")).toEqual(DEFAULT_CAPACITY);
        expect(capacityFromQuery("?boids=100&bugs=7&slots=1024&futures=5&band=144")).toEqual({ slots: 1024, boids: 100, bugs: 7 });
        const load = "?boids=100&bugs=7&slots=1024";
        expect(futuresFromQuery(load)).toBe(49);
        expect(bandFromQuery(load)).toBe(60);
    });
});
