import type { System, World } from "@dylanebert/shallot";
import { Devices } from "@dylanebert/shallot/input";
import { viewportToWorld } from "@dylanebert/shallot/rendering";
import { CONSTS } from "../sim/consts";
import { Cmd, type ZooModule } from "../sim/module";
import { type AirPoint, airPoint } from "./airpoint";
import { FileIo } from "./files";
import { ZooHost, type ZooHostValue } from "./host";

const PLAYER = 1;
const SPAWN_BOIDS = 64;
const SPAWN_RADIUS_UM = 1_000_000;
const SPAWN_SPEED_MM_S = 1500;
const SPAWN_CLIMB_MM_S = 1000;
const LATE_VELOCITY_MM_S = 1500;
const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));

type Module = ZooModule;

/**
 * The pointer's air point (zoo-design.md §8.3): the camera ray through the pointer, taken to the plane `z = Z_AIR`
 * when it climbs and to 30 m otherwise, clamped into the world above the module's own ground. Without a ray (no
 * camera yet) the previous point stands.
 */
function air(world: World, host: ZooHostValue, m: Module, previous: AirPoint): AirPoint {
    const pointer = world.resource(Devices).pointer;
    const ray = host.camera >= 0 ? viewportToWorld(world, host.camera, pointer.x, pointer.y) : null;
    if (!ray) return previous;
    return airPoint({ origin: ray.origin, dir: ray.dir }, (x, y) => m.groundZ(x, y), CONSTS);
}

/** `Space`: 64 boids in a 1 m disc around `g`, climbing away, velocities spread over the circle, into the lowest dead mobile slots. */
function spawnBoids(host: ZooHostValue, m: Module, g: AirPoint): void {
    const tick = m.currentTick();
    for (let i = 0; i < SPAWN_BOIDS; i++) {
        const slot = m.lowestDeadSlot(CONSTS.STATIC_SLOTS);
        if (slot < 0) return;
        const radius = SPAWN_RADIUS_UM * Math.sqrt((i + 0.5) / SPAWN_BOIDS);
        const place = i * GOLDEN_ANGLE;
        const heading = (i / SPAWN_BOIDS) * 2 * Math.PI;
        host.command(
            Cmd.Spawn,
            slot,
            slot,
            PLAYER,
            tick,
            Math.round(g.x + radius * Math.cos(place)),
            Math.round(g.y + radius * Math.sin(place)),
            g.z,
            Math.round(SPAWN_SPEED_MM_S * Math.cos(heading)),
            Math.round(SPAWN_SPEED_MM_S * Math.sin(heading)),
            SPAWN_CLIMB_MM_S,
            3,
            0,
            0,
        );
    }
}

/** `KeyP`: one predator at `g`, at rest, `health = 1`, into the lowest dead mobile slot. */
function spawnPredator(host: ZooHostValue, m: Module, g: AirPoint): void {
    const slot = m.lowestDeadSlot(CONSTS.STATIC_SLOTS);
    if (slot < 0) return;
    host.command(Cmd.Spawn, slot, slot, PLAYER, m.currentTick(), g.x, g.y, g.z, 0, 0, 0, 1, 1, 0);
}

/** `KeyB`: one beacon on the ground below `g`, `health = 1`, into the lowest dead static slot (nothing when the region is full). */
function spawnBeacon(host: ZooHostValue, m: Module, g: AirPoint): void {
    const slot = m.lowestDeadSlot(0);
    if (slot < 0 || slot >= CONSTS.STATIC_SLOTS) return;
    host.command(Cmd.Spawn, slot, slot, PLAYER, m.currentTick(), g.x, g.y, m.groundZ(g.x, g.y), 0, 0, 0, 1, 2, 0);
}

/** `KeyX`: `DESPAWN` every alive predator and beacon (slots from `nz_slots_of_type`). */
function despawnAll(host: ZooHostValue, m: Module): void {
    const slots = [...m.slotsOfType(1), ...m.slotsOfType(2)];
    const tick = m.currentTick();
    for (const slot of slots) host.command(Cmd.Despawn, slot, slot, PLAYER, tick, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

/**
 * `Enter` while scrubbing: a deliberately late `SET_VELOCITY` of `(1500, 0, 0)` on `subject` at the scrub tick. The
 * module rolls back and replays; the verify line then names the tick, the window that admitted it and the replayed root.
 */
function lateVelocity(host: ZooHostValue, m: Module, subject: number, tick: bigint): void {
    const code = host.command(Cmd.SetVelocity, subject, subject, PLAYER, tick, 0, 0, 0, LATE_VELOCITY_MM_S, 0, 0, 0, 0, 0);
    const outcome = code === 1 ? "rolled back and replayed" : code === 0 ? "applied" : "dead-lettered";
    host.verifyLine =
        `late SET_VELOCITY at tick ${tick} ${outcome}, window [${m.windowLow()}, ${m.currentTick()}], ` +
        `replayed state_root ${host.stateRootHex().slice(0, 16)}…`;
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
    let last: AirPoint = { x: 0, y: 0, z: 0 };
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
                        last = air(world, host, m, last);
                        spawnBoids(host, m, last);
                        break;
                    case "KeyP":
                        last = air(world, host, m, last);
                        spawnPredator(host, m, last);
                        break;
                    case "KeyB":
                        last = air(world, host, m, last);
                        spawnBeacon(host, m, last);
                        break;
                    case "KeyE": {
                        last = air(world, host, m, last);
                        const near = m.entityNear(last.x, last.y, last.z);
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
                            last = air(world, host, m, last);
                            const near = m.entityNear(last.x, last.y, last.z);
                            if (near >= 0) lateVelocity(host, m, near, host.scrub.tick);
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
