import { RECORD_BYTES, Status } from "../sim/module";

/** `WR-SEQUENCE-ID` and `WR-STATUS-FLAG` of a wire record (NCWIRE.cpy): all that reconciliation reads of a logged record. */
const SEQUENCE_ID_OFFSET = 0;
const STATUS_FLAG_OFFSET = 22;

/** Download name of a log that holds the whole stream (NC-ZOO-VIEW-003). */
export const INGRESS_FILENAME = "murmuration-ingress.bin";
/** A barrier trims the log when it holds more than this many records (NC-ZOO-VIEW-022). */
export const LOG_CAP = 2 ** 20;

/** Download name of a log whose first entry is stream record `base`: the plain name for base 0, else `murmuration-ingress-from-B.bin`. */
export function ingressFilename(base: number): string {
    return base > 0 ? `murmuration-ingress-from-${base}.bin` : INGRESS_FILENAME;
}

/**
 * In-page ingress log: the ingested 128-byte records in ingress order (zoo-design.md §8.3).
 * Records live in one growing buffer, so a long session costs one copy per doubling. The log is bounded: its
 * {@link base} is the stream index of its first entry (0 at start), raised by {@link onBarrier}; stream record `k`
 * is entry `k - base`.
 * @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-012, NC-ZOO-VIEW-022
 */
export class IngressLog {
    private buffer = new Uint8Array(RECORD_BYTES * 1024);
    private records = 0;
    private baseIndex = 0;

    /** The record count above which a barrier trims the log; {@link LOG_CAP} unless a test injects a smaller one. */
    cap: number;

    constructor(cap: number = LOG_CAP) {
        this.cap = cap;
    }

    /** Number of records held. */
    get length(): number {
        return this.records;
    }
    /** Stream index of the first record held. */
    get base(): number {
        return this.baseIndex;
    }
    /** Stream index one past the last record held: the number of records ingested while the log was whole. */
    get end(): number {
        return this.baseIndex + this.records;
    }
    /** The download name for the log as it stands. */
    filename(): string {
        return ingressFilename(this.baseIndex);
    }
    /**
     * A barrier committed an image whose `ingress_record_offset` is `offset`: when the log holds more than {@link cap}
     * records, drop those before `offset` and raise the base to it. An offset not above the base trims nothing.
     * @spec NC-ZOO-VIEW-022
     */
    onBarrier(offset: number): void {
        if (this.records <= this.cap || offset <= this.baseIndex) return;
        const drop = Math.min(offset - this.baseIndex, this.records);
        this.buffer.copyWithin(0, drop * RECORD_BYTES, this.records * RECORD_BYTES);
        this.records -= drop;
        this.baseIndex += drop;
    }
    /** The records from stream index `k` onward, concatenated (a copy); records before the base are not held. */
    fromStream(k: number): Uint8Array {
        return this.slice(Math.max(0, k - this.baseIndex));
    }
    /** Stream record `k` as a view into the log, or `undefined` when the log does not hold it (before the base or past the end). */
    recordAt(k: number): Uint8Array | undefined {
        if (k < this.baseIndex || k >= this.end) return undefined;
        const at = (k - this.baseIndex) * RECORD_BYTES;
        return this.buffer.subarray(at, at + RECORD_BYTES);
    }
    /** Copies the 128 bytes of `record` (the staging record is reused by the module). */
    append(record: Uint8Array): void {
        const end = (this.records + 1) * RECORD_BYTES;
        if (end > this.buffer.length) {
            const grown = new Uint8Array(Math.max(end, this.buffer.length * 2));
            grown.set(this.buffer.subarray(0, this.records * RECORD_BYTES));
            this.buffer = grown;
        }
        this.buffer.set(record.subarray(0, RECORD_BYTES), this.records * RECORD_BYTES);
        this.records += 1;
    }
    /** All records concatenated, `length * RECORD_BYTES` bytes (a copy). */
    bytes(): Uint8Array<ArrayBuffer> {
        return this.buffer.slice(0, this.records * RECORD_BYTES);
    }
    /** The records from index `from` onward, concatenated (a copy). */
    slice(from: number): Uint8Array {
        return this.buffer.slice(Math.min(from, this.records) * RECORD_BYTES, this.records * RECORD_BYTES);
    }
    /** Keep the first `records` records; no effect when the log is not longer. */
    truncateTo(records: number): void {
        this.records = Math.min(this.records, Math.max(0, records));
    }
    /** Empty the log and reset its base to 0 (a fresh instance). */
    clear(): void {
        this.clearTo(0);
    }
    /** Empty the log and set its base to `base`: the stream continues there (an import whose image the log did not produce). */
    clearTo(base: number): void {
        this.records = 0;
        this.baseIndex = base;
    }
    /** The downloadable blob (named by {@link filename}). */
    toBlob(): Blob {
        return new Blob([this.bytes() as BlobPart], { type: "application/octet-stream" });
    }
}

export { RECORD_BYTES };

/**
 * After a successful import: when stream record `ingress_record_offset − 1` is held by the log and is the `CHECKPOINT`
 * that committed the image (status `0xFF` with `sequence_id` equal to the image's `epoch_id`), the log is the image's
 * own stream and is truncated to end with that record; otherwise (an image from another session, or from before the
 * log's base) the log is emptied and its base set to `ingress_record_offset`, where the restored module continues the
 * stream, so stream record `k` stays log entry `k − base` and a later restore drill replays exactly the records since.
 * @spec NC-ZOO-VIEW-012, NC-ZOO-VIEW-022
 */
export function reconcileToImage(log: IngressLog, ingressRecordOffset: number, epochId: bigint): "truncated" | "cleared" {
    const last = log.recordAt(ingressRecordOffset - 1);
    if (last !== undefined && isCheckpointOf(last, epochId)) {
        log.truncateTo(ingressRecordOffset - log.base);
        return "truncated";
    }
    log.clearTo(ingressRecordOffset);
    return "cleared";
}

/** Whether a 128-byte record is the `CHECKPOINT` whose `sequence_id` is `epochId`. */
export function isCheckpointOf(record: Uint8Array, epochId: bigint): boolean {
    if (record[STATUS_FLAG_OFFSET] !== Status.Checkpoint) return false;
    return new DataView(record.buffer, record.byteOffset, record.byteLength).getBigUint64(SEQUENCE_ID_OFFSET, true) === epochId;
}
