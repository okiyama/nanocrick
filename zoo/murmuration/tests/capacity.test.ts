import { describe, expect, test } from "bun:test";
import { capacityFromQuery, DEFAULT_CAPACITY, fitCapacity, resolveCapacity, SLOTS_MAX, SLOTS_MIN } from "../src/plugin/capacity";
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
