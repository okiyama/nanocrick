import { describe, expect, test } from "bun:test";
import { INGRESS_FILENAME, IngressLog, reconcileToImage } from "../src/plugin/ingress-log";

const REC = 128;
const record = (fill: number) => new Uint8Array(REC).fill(fill);
const concat = (fills: number[]) => Uint8Array.from(fills.flatMap((f) => Array(REC).fill(f)));
const filled = (fills: number[]) => {
    const log = new IngressLog();
    for (const f of fills) log.append(record(f));
    return log;
};

describe("IngressLog", () => {
    // @spec NC-ZOO-VIEW-003
    test("starts empty", () => {
        const log = new IngressLog();
        expect(log.length).toBe(0);
        expect(log.bytes().length).toBe(0);
    });

    // @spec NC-ZOO-VIEW-003
    test("append keeps records in ingress order and bytes() is their concatenation", () => {
        const log = filled([1, 2, 3, 4]);
        expect(log.length).toBe(4);
        expect(log.bytes()).toEqual(concat([1, 2, 3, 4]));
    });

    // @spec NC-ZOO-VIEW-003
    test("append copies: later changes to the staging record do not alter the log", () => {
        const staging = record(7);
        const log = new IngressLog();
        log.append(staging);
        staging.fill(9);
        log.append(staging);
        expect(log.bytes()).toEqual(concat([7, 9]));
    });

    // @spec NC-ZOO-VIEW-003
    test("the downloaded blob equals the concatenation and is named murmuration-ingress.bin", async () => {
        const log = filled([5, 6, 7]);
        const blob = log.toBlob();
        expect(new Uint8Array(await blob.arrayBuffer())).toEqual(concat([5, 6, 7]));
        expect(INGRESS_FILENAME).toBe("murmuration-ingress.bin");
    });

    // @spec NC-ZOO-VIEW-012
    test("truncateTo keeps the first n records and ignores an n at or beyond the length", () => {
        const log = filled([1, 2, 3, 4]);
        log.truncateTo(2);
        expect(log.length).toBe(2);
        expect(log.bytes()).toEqual(concat([1, 2]));
        log.truncateTo(2);
        log.truncateTo(10);
        expect(log.bytes()).toEqual(concat([1, 2]));
        log.append(record(8));
        expect(log.bytes()).toEqual(concat([1, 2, 8]));
    });

    // @spec NC-ZOO-VIEW-012
    test("clear empties the log, which keeps accepting records", () => {
        const log = filled([1, 2]);
        log.clear();
        expect(log.length).toBe(0);
        log.append(record(3));
        expect(log.bytes()).toEqual(concat([3]));
    });
});

describe("reconcileToImage (restore by import)", () => {
    // @spec NC-ZOO-VIEW-012
    test("truncates to ingress_record_offset when the log is at least that long", () => {
        const longer = filled([1, 2, 3, 4]);
        expect(reconcileToImage(longer, 2)).toBe("truncated");
        expect(longer.bytes()).toEqual(concat([1, 2]));
        const equal = filled([1, 2]);
        expect(reconcileToImage(equal, 2)).toBe("truncated");
        expect(equal.bytes()).toEqual(concat([1, 2]));
    });

    // @spec NC-ZOO-VIEW-012
    test("clears the log when it is shorter than ingress_record_offset", () => {
        const shorter = filled([1, 2]);
        expect(reconcileToImage(shorter, 3)).toBe("cleared");
        expect(shorter.length).toBe(0);
    });
});
