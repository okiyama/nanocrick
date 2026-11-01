import type { Resource } from "@dylanebert/shallot";

export interface FileIoValue {
    /** Offer `bytes` to the viewer as a download named `name`. */
    save(name: string, bytes: Uint8Array): void;
    /** Let the viewer choose an image file; resolves to its bytes, or `undefined` when cancelled. */
    pick(): Promise<Uint8Array | undefined>;
}

function save(name: string, bytes: Uint8Array): void {
    const url = URL.createObjectURL(new Blob([bytes as BlobPart], { type: "application/octet-stream" }));
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = name;
    anchor.style.display = "none";
    document.body.append(anchor);
    anchor.click();
    anchor.remove();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

function pick(): Promise<Uint8Array | undefined> {
    return new Promise((resolve) => {
        const input = document.createElement("input");
        input.type = "file";
        input.style.display = "none";
        input.addEventListener("change", async () => {
            const file = input.files?.[0];
            input.remove();
            resolve(file ? new Uint8Array(await file.arrayBuffer()) : undefined);
        });
        input.addEventListener("cancel", () => {
            input.remove();
            resolve(undefined);
        });
        document.body.append(input);
        input.click();
    });
}

/**
 * Per-world file seam (download and picker): an anchor with a Blob URL and an `<input type=file>`.
 * Tests replace `save` and `pick` on the resource.
 * @spec NC-ZOO-VIEW-012
 */
export const FileIo: Resource<FileIoValue> = {
    create() {
        return { save, pick };
    },
};
