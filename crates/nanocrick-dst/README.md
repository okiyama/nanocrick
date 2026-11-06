# nanocrick-dst

Deterministic simulation testing for [nanocrick](https://github.com/okiyama/nanocrick): the
real pipeline runs in process over a storage layer, a source and sinks that the harness
controls, every fault is a value in a plan drawn from one seed, and every result is compared
with an uninterrupted run and with a 30-line `HashMap` model of the reference fraud chain.

- `SimWorld`: the files, sink records, operation log, fault plan, crashed flag and ingress clock
  of one case.
- `SimStorage`: the `nc_core::savepoint::Storage` seam over in-memory files. Every call is logged
  as `(index, method, path, offset, length)`; a `Crash` applies its operation and then refuses
  every call, a `TornWrite { at_byte }` applies only the first bytes of a write. Faults are
  triggered by operation index (`Op(n)`) or by the crash harness's named points
  (`tmp_written`, `tmp_synced`, `renamed`, `dir_synced`, `payload_partial`, `header_written`,
  `synced`) within the commit of an epoch.
- `SimSource` and `SimSink`: `Source` and `Sink` over the case's records; a `SlowSink` fault holds
  a push until the ingress clock has moved `K` records, the source is exhausted or the pipeline is
  saturated.
- `oracle`: the reference chain re-implemented from its rules, reusing only host validation.
- `case`, `suite`: the `proptest` case strategy seeded from `NC_SIM_SEED`, the property cases, the
  torn-header and bit-flip scenarios and the slow-sink cases; failed cases are shrunk and printed
  with a one-line reproduction.

The library takes the operator chain as a function, so it is not tied to any operator
implementation; its tests run the native reference chain of the repository's `nc-cli`.

```sh
cargo test -p nanocrick-dst                                   # the short suite (64 cases)
NC_SIM_SEED=0x2a NC_SIM_CASES=1000 cargo test -p nanocrick-dst --release --test sim
NC_SIM_CASES=1000 NC_SIM_RESULTS=1 cargo test -p nanocrick-dst --release --test sim property_suite
cargo +nightly miri test -p nanocrick-dst --test ub          # where the miri component is installed
```

`NC_SIM_SEED` is a `u64` in decimal or `0x` hexadecimal (default 42); `NC_SIM_CASES` a positive
count (default 64). `NC_SIM_RESULTS=1` appends the suite's summary line to `RESULTS.md`.

The library name of this package is `nc_dst`. Design: `docs/intent/dst/sim/sim-design.md`.

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
