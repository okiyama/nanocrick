# E6, for the inspector

Look first at what could be wrong without a test going red.

1. **The route and the answer share one scratch byte.** `card.network` writes 1 agrees, 2 differs, 3 network approves,
   4 network declines to `op_scratch[1]`; `card.issuer` reads it. `src/ops/network.rs`, `src/ops/issuer.rs`.
2. **Legs that no generator sends.** A leg not addressed to an AUTH slot, or with a request number above 65,535, changes no byte
   of the network and is never approved. `card.edge` rejects both afterwards. This was my choice; no line states the second.
3. **Response 6 below version 6** is settled as a decline, as any code other than 1 always was (`confirms` takes the version).
4. **`LegPayload::reserved_is_zero_at(kind, version)`** is new. `src/proof/check.rs` and `src/world/check.rs` still call the
   form without a version: at version 6 they would call an answer time a byte that must be zero. C6 and G6 have to move.
5. **`Rules::V6` does not exist.** RUN-228 and RUN-232 cannot be held, and RUN-233 and RUN-234 are held on the version test
   alone (`src/run/constants_tests.rs`), not through a manifest that names 6.
6. **The world's readers** count an ADVICE as "other" (`src/world/check.rs`, `manifest.rs`, `mutate/targets.rs`). G6 replaces that.
7. **Three checks that a test is not empty were set by me after a first run**: 1,000 approvals of 100,000 in
   `tests/ops/stand_in.rs` (it has 1,799; I had guessed 2,000), and more than 50 steps for version 6 in
   `over_wild_streams…` (versions 1 to 5 keep 60). They bound how much a test sees, not what it compares.
8. `only_version_5_has_the_fields_of_the_request_limit` keeps its name though version 6 has the fields too.
9. The examples are read from `stand-in-examples.md` at run time, with the number of values per example typed into the test. S66 is a matter of the manifest and is listed apart.

Changes outside my files: literals of `RunParams` in `src/world`, `src/proof` tests, `src/proof/compare/payments.rs`, and one in
`tests/alloc.rs` now end in `..RunParams::slice(tag)`; without it nothing compiles once the four fields exist.

One run of `settle` (one test, 5 s) was started outside a slot by mistake, at 23:2x on 1 January.
