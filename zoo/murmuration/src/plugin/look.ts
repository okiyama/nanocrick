// The look-around camera state at the hill summit (zoo-design.md §8.8).
// @spec NC-ZOO-VIEW-020

const DEG = Math.PI / 180;
/** Height of the eye above the hill's summit, metres. */
export const EYE_HEIGHT_M = 1.2;
export const PITCH_RANGE = [-35, 85] as const;
export const FOV_RANGE = [35, 90] as const;
/** Degrees of turn per pixel of pointer drag. */
export const DRAG_DEGREES_PER_PIXEL = 0.2;
/** Degrees of vertical field of view per unit of wheel movement. */
export const ZOOM_DEGREES_PER_UNIT = 0.05;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/**
 * Yaw, pitch and vertical field of view (all degrees) of the viewer, whose eye sits at the summit
 * `1.2 m` above the hill and never moves. Yaw is unbounded; pitch lies in `[-35, 85]`, the field of
 * view in `[35, 90]`. Yaw `0` looks toward world `+y` (render `-z`); a positive yaw turns toward render `+x`.
 */
export class LookState {
    yaw = 0;
    pitch = 30;
    fov = 60;
    /** The eye in render coordinates (metres): `(0, H_HILL + 1.2 m, 0)`. */
    readonly position: readonly [number, number, number];

    /** `hHillUm` is `H_HILL` in micrometres (from `nz_consts_json`). */
    constructor(hHillUm: number) {
        this.position = [0, hHillUm * 1e-6 + EYE_HEIGHT_M, 0];
    }
    /** Turn the view by a pointer drag of `(dx, dy)` pixels: the world follows the pointer. */
    drag(dx: number, dy: number): void {
        this.yaw -= dx * DRAG_DEGREES_PER_PIXEL;
        this.pitch = clamp(this.pitch + dy * DRAG_DEGREES_PER_PIXEL, PITCH_RANGE[0], PITCH_RANGE[1]);
    }
    /** Zoom by a wheel movement (positive scrolls down/away, as `Devices.pointer.scroll`, and widens the view). */
    zoom(delta: number): void {
        this.fov = clamp(this.fov + delta * ZOOM_DEGREES_PER_UNIT, FOV_RANGE[0], FOV_RANGE[1]);
    }
    /** The unit view direction in render coordinates (`y` up). */
    forward(): [number, number, number] {
        const yaw = this.yaw * DEG;
        const pitch = this.pitch * DEG;
        return [Math.cos(pitch) * Math.sin(yaw), Math.sin(pitch), -Math.cos(pitch) * Math.cos(yaw)];
    }
}
