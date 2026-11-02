import type { System, World } from "@dylanebert/shallot";
import { Devices } from "@dylanebert/shallot/input";
import { viewportToWorld } from "@dylanebert/shallot/rendering";
import type { ActionKind } from "../host/protocol";
import { CONSTS } from "../sim/consts";
import { type AirPoint, airPoint } from "./airpoint";
import { FileIo } from "./files";
import { ZooHost, type ZooHostValue } from "./host";
import { HUD_KEYS, HudView, setHudVisible } from "./hud";

/** The keys that issue commands at the air point (zoo-design.md §8.3); the sim server turns each into its commands. */
const ACTIONS: ReadonlyMap<string, ActionKind> = new Map([
    ["Space", "spawnBoids"],
    ["KeyP", "spawnPredator"],
    ["KeyE", "pulse"],
    ["KeyX", "despawnPredators"],
    ["KeyV", "poison"],
]);

/**
 * The pointer's air point (zoo-design.md §8.3): the camera ray through the pointer, taken to the plane `z = Z_AIR`
 * when it climbs and to 30 m otherwise, clamped into the world above the ground the page module gives. Without a ray (no
 * camera yet) the previous point stands.
 */
function air(world: World, host: ZooHostValue, previous: AirPoint): AirPoint {
    const page = host.pageModule;
    const pointer = world.resource(Devices).pointer;
    const ray = host.camera >= 0 ? viewportToWorld(world, host.camera, pointer.x, pointer.y) : null;
    if (!ray || !page) return previous;
    return airPoint({ origin: ray.origin, dir: ray.dir }, (x, y) => page.groundZ(x, y), CONSTS);
}

/**
 * `Murmuration/Commands` (setup group): keys to requests (zoo-design.md §8.3); `KeyH` toggles the HUD and any other key of the
 * table shows it, and the server is told whether it is shown. A key action goes to the sim server with the pointer's air
 * point, which the page computes from its camera and the page module; the server issues the commands (every one targeting
 * `current_tick`, player `1`, bytes from the module's encoder). The page writes no record and reads no slot.
 * @spec NC-ZOO-VIEW-008, NC-ZOO-VIEW-010, NC-ZOO-VIEW-011, NC-ZOO-VIEW-012, NC-ZOO-VIEW-013
 */
export function commandsSystem(): System {
    let last: AirPoint = { x: 0, y: 0, z: 0 };
    return {
        name: "Murmuration/Commands",
        group: "setup",
        update(world) {
            const pressed = world.resource(Devices).keys.pressed;
            if (pressed.size === 0) return;
            const host = world.resource(ZooHost);
            if (!host.channel || host.fatal !== undefined) return;
            for (const key of pressed) {
                if (HUD_KEYS.has(key)) setHudVisible(world, true); // an action is never invisible
                const action = ACTIONS.get(key);
                if (action) {
                    last = air(world, host, last);
                    host.send({ type: "action", kind: action, airPoint: last });
                    continue;
                }
                switch (key) {
                    case "KeyH":
                        setHudVisible(world, !world.resource(HudView).visible);
                        break;
                    case "KeyT":
                        if (!host.scrub.active) {
                            host.scrub.active = true; // the clock stops at once; the server confirms with the first frame
                            host.scrub.tick = host.status?.tick ?? 0n;
                            host.send({ type: "scrub", op: "enter" });
                        }
                        break;
                    case "ArrowLeft":
                        if (host.scrub.active) host.send({ type: "scrub", op: "left" });
                        break;
                    case "ArrowRight":
                        if (host.scrub.active) host.send({ type: "scrub", op: "right" });
                        break;
                    case "Escape":
                        if (host.scrub.active) {
                            host.scrub.active = false;
                            host.send({ type: "scrub", op: "exit" });
                        }
                        break;
                    case "Enter":
                        if (host.scrub.active) {
                            last = air(world, host, last);
                            host.send({ type: "scrub", op: "late", airPoint: last });
                        }
                        break;
                    case "KeyS":
                        host.send({ type: "exportImage" });
                        break;
                    case "KeyI":
                        host.send({ type: "exportIngress" });
                        break;
                    case "KeyL":
                        void world
                            .resource(FileIo)
                            .pick()
                            .then((bytes) => {
                                if (bytes) host.send({ type: "import", bytes: bytes.slice().buffer });
                            });
                        break;
                    case "KeyK":
                        host.send({ type: "drill" });
                        break;
                }
            }
        },
    };
}
