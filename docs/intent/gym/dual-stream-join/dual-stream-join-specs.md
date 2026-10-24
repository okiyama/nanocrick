# dual-stream-join — EARS Specs (`NC-GYM-JOIN`)

Design: `dual-stream-join-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

- [D] **NC-GYM-JOIN-001** — Where `gym/dual-stream-join/` is enabled (`NC_LAYOUT_CLEARING_AUTH` / `NC_LAYOUT_CLEARING_SETTLE`), the reconciler shall deterministically match `AUTH` and `SETTLE` records within the configured sequence window and emit break alerts on window expiry.
