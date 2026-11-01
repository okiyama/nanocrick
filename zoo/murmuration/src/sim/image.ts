// Read-only access to two SavepointHeader fields of a committed image (NCSVPT.cpy): the page needs the
// epoch for the download name and `ingress_record_offset` to reconcile its ingress log (zoo-design.md §8.7).
// @spec NC-ZOO-VIEW-012

const EPOCH_ID_OFFSET = 32;
const INGRESS_RECORD_OFFSET = 40;

export interface ImageHeader {
    epochId: bigint;
    ingressRecordOffset: number;
}

/** The epoch and ingress offset of an image; call only on bytes `nz_restore` accepted or the module produced. */
export function imageHeader(image: Uint8Array): ImageHeader {
    const view = new DataView(image.buffer, image.byteOffset, image.byteLength);
    return {
        epochId: view.getBigUint64(EPOCH_ID_OFFSET, true),
        ingressRecordOffset: Number(view.getBigUint64(INGRESS_RECORD_OFFSET, true)),
    };
}
