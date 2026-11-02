import { describe, expect, test } from "bun:test";
import { INGRESS_FILENAME, IngressLog, ingressFilename, LOG_CAP, reconcileToImage } from "../src/host/ingress-log";

const REC = 128;
const record = (fill: number) => new Uint8Array(REC).fill(fill);
const concat = (fills: number[]) => Uint8Array.from(fills.flatMap((f) => Array(REC).fill(f)));
const filled = (fills: number[]) => {
    const log = new IngressLog();
    for (const f of fills) log.append(record(f));
    return log;
};
/** The CHECKPOINT record that committed `epoch`: status 0xFF at byte 22, `sequence_id` = epoch at bytes 0..8 (NCWIRE.cpy). */
const checkpoint = (epoch: number) => {
    const r = record(0xcc);
    r[22] = 0xff;
    new DataView(r.buffer).setBigUint64(0, BigInt(epoch), true);
    return r;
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
    /** a log of `before` filler records, then the CHECKPOINT of `epoch`, then `after` fillers */
    const stream = (before: number, epoch: number, after: number) => {
        const log = new IngressLog();
        for (let i = 0; i < before; i++) log.append(record(i));
        log.append(checkpoint(epoch));
        for (let i = 0; i < after; i++) log.append(record(0x80 + i));
        return log;
    };

    // @spec NC-ZOO-VIEW-012
    test("the image's own stream: record offset − 1 is the CHECKPOINT of the image's epoch, so the log is truncated to end with it", () => {
        const longer = stream(2, 1, 3); // offset 3: records 0 and 1, the CHECKPOINT of epoch 1, then three more
        expect(reconcileToImage(longer, 3, 1n)).toBe("truncated");
        expect([longer.base, longer.length]).toEqual([0, 3]);
        expect(longer.recordAt(2)![22]).toBe(0xff);
        const equal = stream(2, 1, 0);
        expect(reconcileToImage(equal, 3, 1n)).toBe("truncated");
        expect([equal.base, equal.length]).toEqual([0, 3]);
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-022
    test("another stream's image empties the log and sets its base to the image's offset: record offset − 1 a filler, a CHECKPOINT of another epoch, not held, or before record 0", () => {
        const filler = stream(2, 1, 3);
        expect(reconcileToImage(filler, 2, 1n)).toBe("cleared"); // record 1 is a filler, not a CHECKPOINT
        expect([filler.base, filler.length]).toEqual([2, 0]);
        const other = stream(2, 1, 3);
        expect(reconcileToImage(other, 3, 2n)).toBe("cleared"); // the CHECKPOINT at 2 committed epoch 1, not 2
        expect([other.base, other.length]).toEqual([3, 0]);
        const shorter = stream(2, 1, 0);
        expect(reconcileToImage(shorter, 9, 1n)).toBe("cleared"); // record 8 is not held
        expect([shorter.base, shorter.length]).toEqual([9, 0]);
        const atStart = stream(0, 1, 2);
        expect(reconcileToImage(atStart, 0, 1n)).toBe("cleared"); // there is no record −1
        expect([atStart.base, atStart.length]).toEqual([0, 0]);
    });

    // @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-022
    test("after a clear the stream continues at the new base: the records appended next are stream records base, base + 1, …", () => {
        const log = stream(2, 1, 3);
        reconcileToImage(log, 2, 1n);
        log.append(record(7));
        log.append(record(8));
        expect(log.end).toBe(4);
        expect(log.fromStream(2)).toEqual(concat([7, 8]));
        expect(log.fromStream(3)).toEqual(concat([8]));
        expect(log.recordAt(1)).toBeUndefined();
        expect(log.filename()).toBe("murmuration-ingress-from-2.bin");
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
    test("import: the truncation to ingress_record_offset is addressed through the base; an image from before the base clears the log to its offset", () => {
        const log = new IngressLog(3);
        for (let i = 0; i < 8; i++) log.append(i === 6 ? checkpoint(1) : record(i));
        log.onBarrier(5); // base 5, holds stream 5..7
        expect(reconcileToImage(log, 7, 1n)).toBe("truncated"); // stream record 6 is the CHECKPOINT of epoch 1
        expect([log.base, log.end]).toEqual([5, 7]);
        expect(log.recordAt(6)![22]).toBe(0xff);
        expect(reconcileToImage(log, 7, 1n)).toBe("truncated"); // exactly as long as the stream
        expect(reconcileToImage(log, 9, 1n)).toBe("cleared"); // record 8 is not held
        expect([log.base, log.length]).toEqual([9, 0]);

        const trimmed = new IngressLog(3);
        for (let i = 0; i < 8; i++) trimmed.append(i === 2 ? checkpoint(1) : record(i));
        trimmed.onBarrier(5);
        expect(reconcileToImage(trimmed, 3, 1n)).toBe("cleared"); // record 2 was dropped at the barrier
        expect([trimmed.base, trimmed.length]).toEqual([3, 0]);
    });
});
