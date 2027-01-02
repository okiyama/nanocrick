# Lane E6: state

Branch `cc/v6-pipe` in `~/projects/nanocrick-v6-pipe`, head `dac17ef4`. Start head `a3964d8f`.

**W6 is not yet verified.** Its content is `8b244276` with `d96301fd` (names in `a9810f22`, 99 for an unknown version in
`18bb9469`): kind 7, codes 6 and 7, `answer_ms`, the AUTH slot, the four parameters with ranges and order of refusal.

- Written, not yet run: operators (`6eb8db99`), settlement and addressed slots (`c1ed7955`), all their tests. Everything compiles.
- Blocked on G6's `Rules::V6`: RUN-228, RUN-232, and the manifest side of RUN-233 and RUN-234.
- Runs in the slot queue: `target/e6/w6.log` (green and red binaries), `red-wire.log`, and the plants.
- Digests of versions 1 to 5: running with the machine alone, `target/e6/digests-1.log`.
- Plants: `plants.py` here (build, then `run.sh` in a slot, then `--report`). None has run.
- Decision: `LegPayload::reserved_is_zero_at(kind, version)` is new; `src/proof/check.rs` and `src/world/check.rs` still call
  the form without a version and must move to it (C6, G6).
- Files touched beyond my own: minimal arms in `src/world/{check,manifest}.rs`, `src/world/mutate/targets.rs`; `RunParams`
  literals in `src/world`, `src/proof` tests, `src/proof/compare/payments.rs` and one in `tests/alloc.rs`.
- Next: read `target/e6/w6.log`; if green, send the coordinator the W6 line.
