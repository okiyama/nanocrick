import type { Exhibit } from "./exhibit";

export interface TableWrite {
    buffer: GPUBuffer;
    offset: number;
    bytes: Uint8Array;
}

/** Record every queue.writeBuffer whose payload is exactly one table (`slot_count * 64` bytes). */
export function spyTableWrites(x: Exhibit): TableWrite[] {
    const queue = (x.world as unknown as { gpu: { device: GPUDevice } }).gpu.device.queue;
    const tableBytes = x.module().slotCount * 64;
    const writes: TableWrite[] = [];
    const original = queue.writeBuffer.bind(queue);
    queue.writeBuffer = ((buffer: GPUBuffer, offset: number, data: BufferSource, dataOffset?: number, size?: number) => {
        const view = ArrayBuffer.isView(data) ? data : new Uint8Array(data);
        const unit = (view as { BYTES_PER_ELEMENT?: number }).BYTES_PER_ELEMENT ?? 1; // dataOffset and size count elements
        const start = view.byteOffset + (dataOffset ?? 0) * unit;
        const length = size === undefined ? view.byteLength - (dataOffset ?? 0) * unit : size * unit;
        if (length === tableBytes) writes.push({ buffer, offset, bytes: new Uint8Array(view.buffer, start, length).slice() });
        return original(buffer, offset, data, dataOffset, size);
    }) as typeof queue.writeBuffer;
    return writes;
}
