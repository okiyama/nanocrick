// The look-around camera state at the hill summit (zoo-design.md §8.8). Phase 5 stub.
// @spec NC-ZOO-VIEW-020

/**
 * Yaw, pitch and vertical field of view (all degrees) of the viewer, whose eye sits at the summit
 * `1.2 m` above the hill and never moves. Yaw is unbounded; pitch lies in `[-35, 85]`, the field of
 * view in `[35, 90]`.
 */
export class LookState {
    yaw = 0;
    pitch = 0;
    fov = 0;
    /** The eye in render coordinates (metres): `(0, H_HILL + 1.2 m, 0)`. */
    readonly position: readonly [number, number, number] = [0, 0, 0];

    /** `hHillUm` is `H_HILL` in micrometres (from `nz_consts_json`). */
    constructor(_hHillUm: number) {
        throw new Error("not implemented: LookState (NC-ZOO-VIEW-020)");
    }
    /** Turn the view by a pointer drag of `(dx, dy)` pixels. */
    drag(_dx: number, _dy: number): void {
        throw new Error("not implemented: LookState.drag (NC-ZOO-VIEW-020)");
    }
    /** Zoom by a wheel movement (positive scrolls down/away, as `Devices.pointer.scroll`). */
    zoom(_delta: number): void {
        throw new Error("not implemented: LookState.zoom (NC-ZOO-VIEW-020)");
    }
    /** The unit view direction in render coordinates (`y` up). */
    forward(): [number, number, number] {
        throw new Error("not implemented: LookState.forward (NC-ZOO-VIEW-020)");
    }
}
