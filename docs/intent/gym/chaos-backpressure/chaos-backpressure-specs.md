# chaos-backpressure — EARS Specs (`NC-GYM-CHAOS`)

Design: `chaos-backpressure-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

- [D] **NC-GYM-CHAOS-001** — Where `gym/chaos-backpressure/` is enabled, injecting a poison-pill flood alongside periodic terminal-stage sink stalls shall maintain peak RSS within `Characteristic C3` and produce byte-identical final `egress`, `dlq`, and `savepoint export` outputs to an unstalled run.
