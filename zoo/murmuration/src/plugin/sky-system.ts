import type { System } from "@dylanebert/shallot";
import { applySky } from "./sky";
import { presentationTime, UploadSystem } from "./upload";

/**
 * `Murmuration/Sky` (simulation group, after the upload system that publishes the frame's presentation time): sets the sun,
 * the moon, the sky, the fog, the ambient light, the exposure and the bloom from the sky clock at that time, the one the
 * materials use (zoo-design.md §8.9). Shadows come from the brighter light only.
 * @spec NC-ZOO-VIEW-024, NC-ZOO-VIEW-019
 */
export const SkySystem: System = {
    name: "Murmuration/Sky",
    group: "simulation",
    after: [UploadSystem],
    update(world) {
        applySky(world, presentationTime(world));
    },
};
