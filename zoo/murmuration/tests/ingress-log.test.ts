import { describe, expect, test } from "bun:test";
import { INGRESS_FILENAME, IngressLog, ingressFilename, LOG_CAP, reconcileToImage } from "../src/plugin/ingress-log";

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

describe("bounded log with a base (NC-ZOO-VIEW-022)", () => {
    /** a log of records filled 0, 1, 2, ... n-1 with a small injected cap */
    const counted = (n: number, cap: number) => {
        const log = new IngressLog(cap);
        for (let i = 0; i < n; i++) log.append(record(i));
        return log;
    };
    const range = (from: number, to: number) => Array.from({ length: to - from }, (_, i) => from + i);

    // @spec NC-ZOO-VIEW-022
    test("the cap is 2^20 records, the base is 0 at start and a full-stream log is named murmuration-ingress.bin", () => {
        expect(LOG_CAP).toBe(2 ** 20);
        const log = new IngressLog();
        expect(log.base).toBe(0);
        expect(log.end).toBe(0);
        expect(ingressFilename(0)).toBe("murmuration-ingress.bin");
        expect(INGRESS_FILENAME).toBe("murmuration-ingress.bin");
    });

    // @spec NC-ZOO-VIEW-022
    test("a barrier while the log holds more than the cap drops the records before ingress_record_offset and raises the base to it", () => {
        const log = counted(6, 5); // 6 > 5
        log.onBarrier(4);
        expect(log.base).toBe(4);
        expect(log.length).toBe(2);
        expect(log.end).toBe(6);
        expect(log.bytes()).toEqual(concat([4, 5]));
        log.append(record(6));
        expect(log.end).toBe(7);
        expect(log.bytes()).toEqual(concat([4, 5, 6]));
    });

    // @spec NC-ZOO-VIEW-022
    test("a barrier at or below the cap leaves the log whole with base 0", () => {
        const log = counted(5, 5); // not more than the cap
        log.onBarrier(3);
        expect(log.base).toBe(0);
        expect(log.bytes()).toEqual(concat(range(0, 5)));
    });

    // @spec NC-ZOO-VIEW-022
    test("a second trim addresses offsets through the base; an offset not above the base trims nothing", () => {
        const log = counted(6, 3);
        log.onBarrier(4);
        expect([log.base, log.length]).toEqual([4, 2]);
        for (let i = 6; i < 9; i++) log.append(record(i)); // stream 4..8, five held > 3
        log.onBarrier(4); // not above the base
        expect([log.base, log.length]).toEqual([4, 5]);
        log.onBarrier(7);
        expect([log.base, log.length, log.end]).toEqual([7, 2, 9]);
        expect(log.bytes()).toEqual(concat([7, 8]));
    });

    // @spec NC-ZOO-VIEW-022
    test("stream record k is log entry k - base: fromStream(k) returns the records from stream index k onward", () => {
        const log = counted(8, 3);
        log.onBarrier(5);
        expect(log.fromStream(5)).toEqual(concat([5, 6, 7]));
        expect(log.fromStream(6)).toEqual(concat([6, 7]));
        expect(log.fromStream(8)).toEqual(concat([]));
        expect(log.fromStream(99)).toEqual(concat([]));
        expect(log.fromStream(2)).toEqual(concat([5, 6, 7])); // before the base: all that is held
    });

    // @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-022
    test("a log with base B > 0 downloads as murmuration-ingress-from-B.bin", () => {
        expect(ingressFilename(7)).toBe("murmuration-ingress-from-7.bin");
        expect(ingressFilename(1_048_576)).toBe("murmuration-ingress-from-1048576.bin");
        const log = counted(6, 3);
        expect(log.filename()).toBe("murmuration-ingress.bin");
        log.onBarrier(4);
        expect(log.filename()).toBe("murmuration-ingress-from-4.bin");
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-022
    test("import: the truncation to ingress_record_offset is addressed through the base; an offset before the base clears the log", () => {
        const log = counted(8, 3);
        log.onBarrier(5); // base 5, holds stream 5..7
        expect(reconcileToImage(log, 7)).toBe("truncated");
        expect([log.base, log.end]).toEqual([5, 7]);
        expect(log.bytes()).toEqual(concat([5, 6]));
        expect(reconcileToImage(log, 7)).toBe("truncated"); // exactly as long as the stream
        expect(reconcileToImage(log, 9)).toBe("cleared"); // the stream is shorter than the offset
        expect([log.base, log.length]).toEqual([0, 0]);

        const trimmed = counted(8, 3);
        trimmed.onBarrier(5);
        expect(reconcileToImage(trimmed, 3)).toBe("cleared"); // the records before the base are gone
        expect([trimmed.base, trimmed.length]).toEqual([0, 0]);
    });
});
