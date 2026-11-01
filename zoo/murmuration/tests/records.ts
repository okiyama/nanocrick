// Read-only decoding of 128-byte WireRecords for assertions (offsets from NCWIRE.cpy / WR-*, WRE-*).
export const REC = 128;

export interface Rec {
    sequenceId: bigint;
    timestampNs: bigint;
    domainId: number;
    category: number;
    status: number;
    layoutId: number;
    posX: number;
    posY: number;
    velX: number;
    velY: number;
    posZ: number;
    velZ: number;
    targetTick: bigint;
    playerId: number;
    targetEntity: number;
    amount: number;
    entityType: number;
    animState: number;
}

export function decode(bytes: Uint8Array, index: number): Rec {
    const v = new DataView(bytes.buffer, bytes.byteOffset + index * REC, REC);
    return {
        sequenceId: v.getBigUint64(0, true),
        timestampNs: v.getBigUint64(8, true),
        domainId: v.getUint32(16, true),
        category: v.getUint16(20, true),
        status: v.getUint8(22),
        layoutId: v.getUint8(23),
        posX: v.getInt32(24, true),
        posY: v.getInt32(28, true),
        velX: v.getInt32(32, true),
        velY: v.getInt32(36, true),
        posZ: v.getInt32(88, true), // WRE-POS-Z-UM at payload 24 (payload starts at 64): NC-ZOO-ABI-008
        velZ: v.getInt32(92, true), // WRE-VEL-Z-MM-S at payload 28
        targetTick: v.getBigUint64(64, true),
        playerId: v.getUint32(72, true),
        targetEntity: v.getUint32(76, true),
        amount: v.getInt32(80, true),
        entityType: v.getUint16(84, true),
        animState: v.getUint16(86, true),
    };
}

export function decodeAll(bytes: Uint8Array, from = 0): Rec[] {
    const out: Rec[] = [];
    for (let i = from; i < bytes.length / REC; i++) out.push(decode(bytes, i));
    return out;
}

/** SavepointHeader fields of a committed image (NCSVPT.cpy): epoch_id @32, ingress_record_offset @40. */
export function imageHeader(image: Uint8Array) {
    const v = new DataView(image.buffer, image.byteOffset, image.byteLength);
    return { epochId: v.getBigUint64(32, true), ingressRecordOffset: Number(v.getBigUint64(40, true)) };
}

export const W = 16_777_216;
