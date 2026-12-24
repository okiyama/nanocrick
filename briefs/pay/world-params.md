# Dispatch: payments lane `world-params`

Read `~/projects/card-year-run/briefs/pay-lane.md` first (it sends you to `lane-rules.md`), then
`~/projects/card-year-run/briefs/pay/tests-affected.md`. Both bind you.

**Worktree** `~/projects/nanocrick-pay-world-params`, **branch** `cc/pay-world-params`. It starts at the skeleton commit of
rules version 2: every signature the designs declare exists; version 1 behaves as before; the version 2 bodies of
other lanes are `todo!()`.

**Your files:** those whose first line says `// lane: world-params` — precisely: the files of world-params, plus new files in your own module directories and test files.

**What you build:** the parameters and the manifest for rules version 2: `WorldParams.rules`, the payer classes and the other payment settings, `--rules-version`, the named sets (`slice` stays 1; `year` is re-tuned and is 2; the new set `payments`), the manifest's new lines and its reader.

**Requirement lines** (ids are written `NC-GYM-CARD-<leaf>-...`; "reworded" lines exist since version 1 and their
tests exist: adapt those tests to the new wording with the smallest change):
- world leaf (`docs/intent/gym/card-year/world/world-specs.md`): WORLD-002, 004, 005, 235 (reworded); 238 to 244; 303 to 309; 091, 096, 216, 217, 219 (reworded); 273 to 280; 313; 085, 088 (reworded)

**Design behind them:** `docs/intent/gym/card-year/world/world-design.md` §2 (parameters; §2.1 the sets), §6 (manifest; §6.1 the known answer), §11 (interface). The parent `docs/intent/gym/card-year/card-year-design.md` gives the whole picture in two pages.

**Particular to this lane:**
- The manifest text, identity and digest of every version 1 set are pinned by existing tests and must not move. `year` changes on purpose (new limits, activity and payer classes, rules version 2): the tests that pin the old `year` are the only pinned values you may renew, and you list each.
- WORLD-307 to 309 read the manifest's count lines or draw only; they belong to scale `release`: mark them `#[ignore]` with that reason and put `scale_release` into their names, because the release tier runs `cargo test --release -p nc-gym-card scale_release -- --ignored` (PROOF-667).
- A payment setting at version 1 is refused with 64 and never switches the version (WORLD-244).

**Order of work:** tests first for every line (failing on an assertion or a `todo!()`, never on a compile error),
then **STOP 1** with the reply the lane rules ask for (at most 250 words). A zero-context inspector reads your
tests before you write code. After my go: the code, a commit on your branch, **STOP 2**.
