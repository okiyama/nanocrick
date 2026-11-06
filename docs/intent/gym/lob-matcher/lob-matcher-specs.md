# lob-matcher — EARS Specs (`NC-GYM-LOB`)

Design: `lob-matcher-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

- [D] **NC-GYM-LOB-001** — Where `gym/lob-matcher/` is enabled (`NC_LAYOUT_LOB_ORDER`), the matcher shall execute price-time (FIFO) priority matching in fixed-point integer ticks with zero steady-state heap allocations under both uniform and Zipf symbol distributions. (Deferred: needs Operator ABI v2 record emission, `NC-CORE-ABI-057`, and the order-slab profile.)
