import type { Plugin } from "@dylanebert/shallot";
import { Status, TICK_NS } from "../sim/module";
import { ZooHost } from "./host";

/** A `CHECKPOINT` precedes the `TICK` whose sequence_id is a positive multiple of this (zoo-design.md §8.1). */
export const CHECKPOINT_EVERY = 40n;
/** One sim tick per this many shallot fixed ticks (60 Hz fixed, 20 Hz sim). */
export const FIXED_PER_TICK = 3;

/**
 * `Murmuration/Clock` (fixed group): a `TICK` on every third fixed tick, a `CHECKPOINT` for the next
 * epoch immediately before each `TICK` whose sequence_id is a positive multiple of 40; paused while
 * the scrub is active. It ingests nothing else.
 * @spec NC-ZOO-VIEW-001, NC-ZOO-VIEW-003
 */
export const MurmurationClockPlugin: Plugin = {
    name: "MurmurationClock",
    recovery: "stateless",
    systems: [
        {
            name: "Murmuration/Clock",
            group: "fixed",
            update(world) {
                if (world.time.fixedTick % FIXED_PER_TICK !== 0) return;
                const host = world.resource(ZooHost);
                const module = host.module;
                if (!module || host.scrub.active) return;
                const tick = module.currentTick();
                if (tick > 0n && tick % CHECKPOINT_EVERY === 0n)
                    host.control(Status.Checkpoint, module.epoch() + 1n, tick * TICK_NS);
                host.control(Status.Tick, tick, tick * TICK_NS);
                host.tablePending = true;
            },
        },
    ],
};
