# E6, for the inspector

Look first at what could be wrong without a test going red.

1. **The route and the answer share one scratch byte.** `card.network` writes 1 agrees, 2 differs, 3 network approves,
   4 network declines to `op_scratch[1]`; `card.issuer` reads it. `src/ops/network.rs`, `src/ops/issuer.rs`.
2. **Legs that no generator sends.** A leg not addressed to an AUTH slot, or with a request number above 65,535, changes no byte
   of the network and is never approved. `card.edge` rejects both afterwards. This was my choice; no line states the second.
3. **Response 6 below version 6** is settled as a decline, as any code other than 1 always was (`confirms` takes the version).
4. **`LegPayload::reserved_is_zero_at(kind, version)`** is new. `src/proof/check.rs` and `src/world/check.rs` still call the
   form without a version: at version 6 they would call an answer time a byte that must be zero. C6 and G6 have to move.
5. **RUN-233 and RUN-234** were green before the code of RUN-228: `applied_version` admits one pair, 4 on 5, and version 6 is
   in none. RUN-232 was green too: `RUN_TAG` is the hash of the whole manifest. Only their plants show that the tests can fail.
6. **The stream of version 6 in `tests/change.rs`** is the generated one of version 5 with every second request made late by
   hand and an advice put behind each approval of the network. The world has not judged it; `generate` at 6 exits 70.
7. **Three checks that a test is not empty were set by me after a first run**: 1,000 approvals of 100,000 in
   `tests/ops/stand_in.rs` (it has 1,799; I had guessed 2,000), and more than 50 steps for version 6 in
   `over_wild_streams…` (versions 1 to 5 keep 60). They bound how much a test sees, not what it compares.
8. `only_version_5_has_the_fields_of_the_request_limit` keeps its name though version 6 has the fields too.
9. The examples are read from `stand-in-examples.md` at run time, with the number of values per example typed into the test. S66 is a matter of the manifest and is listed apart.
10. **How the older tests were taken to version 6.** Not by copies: the helpers run each call, step or whole run again at 6,
    with no issuer late, and compare every field that the lower version has, and both sinks. From version 1 and 2 only single
    steps are compared, since payments and fees differ. A defect at 6 that makes the same mistake at the lower version is not
    for these tests to find. Helpers: `Sixth` (`tests/ops/support.rs`), `tick_here_and_at_6` (`tests/settle/stand_in.rs`),
    `run_with` (`tests/settle/index.rs`), the shadow host (`tests/request-limit/host.rs`).
11. **SETTLE-092 had no test that could fail**: the plant "a resumed process takes every open approval as advised" stayed
    silent. `a_process_that_resumes_windows_before_the_advice...` was written for it and goes red on it.
12. **Four entries of `mutants.txt` had lost their places** when settlement was rewritten for 6 (`453f562b`); `9ed09f5d` writes
    the code so that the old fragments stand again. The list itself is untouched.
13. **The one exception to "versions 1 to 5 keep their output".** With the world's first hand-over (`5e5b4d27`) two refusals read
    differently at every version: an unknown `rules_version` is told "this program follows 1 to 6" (was "1 to 5"), and a flag of
    a later version is told "rules versions 4 to 6" (was "4 and 5") or "3 to 6" (was "3, 4 and 5"). Codes and exit codes are the
    same. Three test literals follow, in a commit of their own, by the coordinator's decision.
14. **A comparison of mine was wrong for two commits** (`9ce78ffb`, `2b315806`): `tick_at_4_and_5` held version 6 to the random
    bytes that version 4 reserves, where a closed day sets the network's two counters to 0. The test
    `on_random_tables_a_step_of_version_4...` was therefore red without any plant. The plants built on those commits (`p6d`,
    `p6e`) are read without that test (`ALWAYS_RED` in `plants6.py`).
15. **Older lines proved by a tag.** For some lines of the record layer a test already ran at version 6 and went red on the
    plant, but did not name the line. The tag was added; the test body is as it was.
16. **Plants that were at fault, not the tests.** Three plants were replaced because they could not show their line: RUN-226
    (`R-MISFIT-IGNORED` acts in `assemble`, the test builds below it: now `R-MISFIT-BUILT`), LIFE-032 (one second early is never
    reached by the stream of months: now a day early) and TICK-032 (never built: now `S-EX-WINDOW-ONLY`).
    `S-CAPPED-IS-NO-FEE` was silent in its first form, which changed nothing. RULES-SETTLE-076 had its plant under the label of the
    engine line of the same number.
17. **One test was tagged after its plants had run** (`5c5e3846`, a comment alone): STMT-061 and SETTLE-084 in `tests/settle/fees.rs`.

## Lines that may have nothing to show at version 6

RULES-SETTLE-009, 057 and 058 name versions up to 3 or 4. They are in the list of evidence owed; I have no plant for them.

Changes outside my files: literals of `RunParams` in `src/world`, `src/proof` tests, `src/proof/compare/payments.rs`, and one in
`tests/alloc.rs` now end in `..RunParams::slice(tag)`; without it nothing compiles once the four fields exist.

One run of `settle` (one test, 5 s) was started outside a slot by mistake, at 23:2x on 1 January, and one of `change` at 02:50 on
2 January, stopped at once.

Seven plants of `plants7.py` were first built on a `change` whose version 6 stream failed for a fault of the test (it looked for
NORMAL in egress, where the host writes ALERT). They were taken out before they ran and built again on `509994db`.
