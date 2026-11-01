import type { System, World } from "@dylanebert/shallot";
import { Devices } from "@dylanebert/shallot/input";
import { viewportToWorld } from "@dylanebert/shallot/rendering";
import { Cmd, type ZooModule } from "../sim/module";
import { FileIo } from "./files";
import { ZooHost, type ZooHostValue } from "./host";

/** World half-extent in micrometers (zoo-design.md §3.1: `W = 2^24`). */
const W = 16_777_216;
const PLAYER = 1;
const SPAWN_BOIDS = 64;
const SPAWN_RADIUS_UM = 1_000_000;
const SPAWN_SPEED_MM_S = 1500;
const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));

const clamp = (v: number) => Math.max(-W, Math.min(W, v));

interface Ground {
    x: number;
    y: number;
}

/** The pointer's ground position in micrometers: the `viewportToWorld` ray meets `y = 0`, clamped to `[-W, W]`. */
function ground(world: World, host: ZooHostValue, previous: Ground): Ground {
    const pointer = world.resource(Devices).pointer;
    const ray = host.camera >= 0 ? viewportToWorld(world, host.camera, pointer.x, pointer.y) : null;
    if (!ray || ray.dir[1] >= -1e-6) return previous; // the pointer is above the horizon: keep the last ground point
    const t = -ray.origin[1] / ray.dir[1];
    return {
        x: clamp(Math.round((ray.origin[0] + t * ray.dir[0]) * 1e6)),
        y: clamp(Math.round((ray.origin[2] + t * ray.dir[2]) * 1e6)),
    };
}

/** `Space`: 64 boids in a 1 m disc around `g`, velocities spread over the circle, into the lowest dead slots. */
function spawnBoids(host: ZooHostValue, m: ZooModule, g: Ground): void {
    const tick = m.currentTick();
    let from = 0;
    for (let i = 0; i < SPAWN_BOIDS; i++) {
        const slot = m.lowestDeadSlot(from);
        if (slot < 0) return;
        from = slot + 1;
        const radius = SPAWN_RADIUS_UM * Math.sqrt((i + 0.5) / SPAWN_BOIDS);
        const place = i * GOLDEN_ANGLE;
        const heading = (i / SPAWN_BOIDS) * 2 * Math.PI;
        host.command(
            Cmd.Spawn,
            slot,
            slot,
            PLAYER,
            tick,
            clamp(Math.round(g.x + radius * Math.cos(place))),
            clamp(Math.round(g.y + radius * Math.sin(place))),
            0,
            Math.round(SPAWN_SPEED_MM_S * Math.cos(heading)),
            Math.round(SPAWN_SPEED_MM_S * Math.sin(heading)),
            0,
            3,
            0,
            0,
        );
    }
}

/** `KeyP` / `KeyB`: one predator (entity type 1) or beacon (type 2) at `g`, `health = 1`. */
function spawnOne(host: ZooHostValue, m: ZooModule, g: Ground, entityType: 1 | 2): void {
    const slot = m.lowestDeadSlot(0);
    if (slot < 0) return;
    const vx = entityType === 1 ? 1200 : 0;
    host.command(Cmd.Spawn, slot, slot, PLAYER, m.currentTick(), g.x, g.y, 0, vx, 0, 0, 1, entityType, 0);
}

/** `KeyX`: `DESPAWN` every alive predator and beacon (slots from `nz_slots_of_type`). */
function despawnAll(host: ZooHostValue, m: ZooModule): void {
    const slots = [...m.slotsOfType(1), ...m.slotsOfType(2)];
    const tick = m.currentTick();
    for (const slot of slots) host.command(Cmd.Despawn, slot, slot, PLAYER, tick, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

function scrubTo(host: ZooHostValue, m: ZooModule, tick: bigint): void {
    const low = m.windowLow();
    const high = m.currentTick();
    const next = tick < low ? low : tick > high ? high : tick;
    if (next === host.scrub.tick) return;
    host.scrub.tick = next;
    host.scrubDirty = true;
}

/**
 * `Murmuration/Commands` (setup group): keys to commands (zoo-design.md §8.3). Every command targets
 * `current_tick` (the scrub `Enter` excepted) and `player_id = 1`; bytes come from the module's encoder.
 * @spec NC-ZOO-VIEW-008, NC-ZOO-VIEW-011, NC-ZOO-VIEW-012, NC-ZOO-VIEW-013
 */
export function commandsSystem(): System {
    let last: Ground = { x: 0, y: 0 };
    return {
        name: "Murmuration/Commands",
        group: "setup",
        update(world) {
            const pressed = world.resource(Devices).keys.pressed;
            if (pressed.size === 0) return;
            const host = world.resource(ZooHost);
            const m = host.module as ZooModule | undefined;
            if (!m) return;
            for (const key of pressed) {
                switch (key) {
                    case "Space":
                        last = ground(world, host, last);
                        spawnBoids(host, m, last);
                        break;
                    case "KeyP":
                        last = ground(world, host, last);
                        spawnOne(host, m, last, 1);
                        break;
                    case "KeyB":
                        last = ground(world, host, last);
                        spawnOne(host, m, last, 2);
                        break;
                    case "KeyE": {
                        last = ground(world, host, last);
                        const near = m.entityNear(last.x, last.y, 0);
                        if (near >= 0)
                            host.command(Cmd.Ability, near, near, PLAYER, m.currentTick(), 0, 0, 0, 0, 0, 0, 0, 0, 0);
                        break;
                    }
                    case "KeyX":
                        despawnAll(host, m);
                        break;
                    case "KeyV":
                        host.poison();
                        break;
                    case "KeyT":
                        if (!host.scrub.active) {
                            host.scrub.active = true;
                            host.scrub.tick = m.currentTick();
                            host.scrubDirty = true;
                        }
                        break;
                    case "ArrowLeft":
                        if (host.scrub.active) scrubTo(host, m, host.scrub.tick - 1n);
                        break;
                    case "ArrowRight":
                        if (host.scrub.active) scrubTo(host, m, host.scrub.tick + 1n);
                        break;
                    case "Escape":
                        if (host.scrub.active) {
                            host.scrub.active = false;
                            host.tablePending = true;
                        }
                        break;
                    case "Enter":
                        if (host.scrub.active && host.scrub.tick < m.currentTick()) {
                            last = ground(world, host, last);
                            const near = m.entityNear(last.x, last.y, 0);
                            if (near >= 0)
                                host.command(Cmd.SetVelocity, near, near, PLAYER, host.scrub.tick, 0, 0, 0, 1500, 0, 0, 0, 0, 0);
                        }
                        break;
                    case "KeyS":
                        host.exportImage();
                        break;
                    case "KeyI":
                        host.exportIngress();
                        break;
                    case "KeyL":
                        void world
                            .resource(FileIo)
                            .pick()
                            .then((bytes) => {
                                if (bytes) host.importImage(bytes);
                            });
                        break;
                    case "KeyK":
                        host.restoreDrill();
                        break;
                }
            }
        },
    };
}
