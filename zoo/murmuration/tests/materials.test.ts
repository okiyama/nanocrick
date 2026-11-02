import { describe, expect, test } from "bun:test";
import { BirdMaterial, BugMaterial, SET_DEFAULTS, TreeMaterial } from "../src/plugin/material";

describe("the slot-reading materials (zoo-design.md §8.2)", () => {
    // @spec NC-ZOO-VIEW-018
    test("birds and trees have a shadow pass that follows their overridden positions; bugs have none", () => {
        expect(BirdMaterial.depthPass).toEqual({ shadows: true });
        expect(TreeMaterial.depthPass).toEqual({ shadows: true });
        expect(BugMaterial.depthPass).toEqual({ shadows: false });
    });

    // @spec NC-ZOO-VIEW-007
    test("each of the three sets is a material type of its own with its own name", () => {
        const names = [BirdMaterial, BugMaterial, TreeMaterial].map((m) => m.name);
        expect(names).toEqual(["MurmurationBirds", "MurmurationBugs", "MurmurationTrees"]);
        expect(new Set(names).size).toBe(3);
    });

    // @spec NC-ZOO-VIEW-004, NC-ZOO-VIEW-017
    test("the sets share one parameter row: the first entity, the half, alpha, the slot count, the time, the beat, the night level and the palette", () => {
        const wanted = ["firstEid", "currHalf", "alpha", "slotCount", "time", "beat", "night", "c0", "c1", "c2", "c3", "dark"];
        for (const material of [BirdMaterial, BugMaterial, TreeMaterial]) {
            expect(Object.keys(material.parameters.propTypes), material.name).toEqual(wanted);
            expect(Object.keys(material.defaults ?? {}), material.name).toEqual(wanted);
        }
        expect(Object.keys(SET_DEFAULTS)).toEqual(wanted);
        expect(SET_DEFAULTS.beat).toBe(0);
        expect(SET_DEFAULTS.night).toBe(0);
    });
});
