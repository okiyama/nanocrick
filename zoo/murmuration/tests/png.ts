import { deflateSync } from "node:zlib";

export function png(rgba: Uint8ClampedArray | Uint8Array, width: number, height: number): Uint8Array {
    const table = new Uint32Array(256).map((_, n) => {
        let c = n;
        for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
        return c;
    });
    const crc = (bytes: Uint8Array) => {
        let c = 0xffffffff;
        for (const b of bytes) c = table[(c ^ b) & 0xff] ^ (c >>> 8);
        return (c ^ 0xffffffff) >>> 0;
    };
    const chunk = (type: string, data: Uint8Array) => {
        const bytes = new Uint8Array(12 + data.length);
        const view = new DataView(bytes.buffer);
        view.setUint32(0, data.length);
        bytes.set(new TextEncoder().encode(type), 4);
        bytes.set(data, 8);
        view.setUint32(8 + data.length, crc(bytes.subarray(4, 8 + data.length)));
        return bytes;
    };
    const header = new Uint8Array(13);
    const view = new DataView(header.buffer);
    view.setUint32(0, width);
    view.setUint32(4, height);
    header.set([8, 6, 0, 0, 0], 8);
    const raw = new Uint8Array((width * 4 + 1) * height);
    for (let y = 0; y < height; y++)
        raw.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), y * (width * 4 + 1) + 1);
    const parts = [
        new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]),
        chunk("IHDR", header),
        chunk("IDAT", deflateSync(raw)),
        chunk("IEND", new Uint8Array()),
    ];
    return Buffer.concat(parts);
}

/** Force alpha 255, then PNG-encode. */
export function opaquePng(rgba: Uint8ClampedArray, width: number, height: number): Uint8Array {
    const copy = new Uint8ClampedArray(rgba);
    for (let i = 3; i < copy.length; i += 4) copy[i] = 255;
    return png(copy, width, height);
}

export function stats(rgba: Uint8ClampedArray) {
    const colors = new Set<number>();
    let sum = 0;
    for (let i = 0; i < rgba.length; i += 4) {
        colors.add((rgba[i]! << 16) | (rgba[i + 1]! << 8) | rgba[i + 2]!);
        sum += (rgba[i]! + rgba[i + 1]! + rgba[i + 2]!) / 3;
    }
    return { distinctColors: colors.size, meanBrightness: sum / (rgba.length / 4) };
}
