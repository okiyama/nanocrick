import type { Plugin } from "@dylanebert/shallot";
import { ZooHost } from "./host";

/** One sim tick per this many shallot fixed ticks (60 Hz fixed, 20 Hz sim). */
export const FIXED_PER_TICK = 3;
/** At most this many tick requests await their `table`; further fixed ticks are skipped and counted (zoo-design.md §8.1). */
export const IN_FLIGHT_MAX = 2;

/**
 * `Murmuration/Clock` (fixed group): on every third fixed tick, unless the scrub is active, a `tick` request when fewer than
 * `IN_FLIGHT_MAX` of them await their `table`, otherwise a skipped tick (the server is behind: sim time dilates rather
 * than queueing work without bound). The server turns a request into the `CHECKPOINT` and `TICK` records; the clock
 * ingests nothing itself.
 * @spec NC-ZOO-VIEW-001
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
                if (!host.channel || host.fatal !== undefined || host.scrub.active) return;
                if (host.inFlight < IN_FLIGHT_MAX) host.send({ type: "tick" });
                else host.skippedTicks += 1;
            },
        },
    ],
};
