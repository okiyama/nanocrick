import { RECORD_BYTES } from "../sim/module";

/** Download name of the ingress log (NC-ZOO-VIEW-003). */
export const INGRESS_FILENAME = "murmuration-ingress.bin";

/**
 * In-page ingress log: every ingested 128-byte record in ingress order (zoo-design.md §8.3).
 * Records live in one growing buffer, so a long session costs one copy per doubling.
 * @spec NC-ZOO-VIEW-003, NC-ZOO-VIEW-012
 */
export class IngressLog {
    private buffer = new Uint8Array(RECORD_BYTES * 1024);
    private records = 0;

    /** Number of records held. */
    get length(): number {
        return this.records;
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
    bytes(): Uint8Array {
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
    clear(): void {
        this.records = 0;
    }
    /** The downloadable blob (`INGRESS_FILENAME`). */
    toBlob(): Blob {
        return new Blob([this.bytes() as BlobPart], { type: "application/octet-stream" });
    }
}

export { RECORD_BYTES };

/**
 * After a successful import: truncate `log` to the image's `ingress_record_offset` when the log is
 * at least that long, otherwise clear it (NC-ZOO-VIEW-012).
 * @spec NC-ZOO-VIEW-012
 */
export function reconcileToImage(log: IngressLog, ingressRecordOffset: number): "truncated" | "cleared" {
    if (log.length >= ingressRecordOffset) {
        log.truncateTo(ingressRecordOffset);
        return "truncated";
    }
    log.clear();
    return "cleared";
}
