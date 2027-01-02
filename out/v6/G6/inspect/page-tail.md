
## 7. The lane's plants that were silent at first

The lane says 27 of its plants were silent in its first pass and were "sharpened" or got a test. Its first versions are not kept (its scratch directory is gone; `logs/plants/third-red.tsv` lists the 28 that were run again, not what they were before), so I cannot run the original defects. I took five of the lines on that list and put a plain defect of my own under each.

| Lane's plant | Line | My defect under the line | Result |
|---|---|---|---|
| 494 | WORLD-494 | F494: no advice is written after the time of its clearing | noticed by the line's test, with "the set does not show this" |
| 495 | WORLD-495 | F495: silences last whole days from midnight and no answer is slow, so the issuer never answers on a day on which the network did | noticed by the line's test |
| 496 | WORLD-496 | F496: every payer of the set pays in full, so no late fee | noticed by the line's test |
| 503 | WORLD-503 | M34: the writer leaves out `records_advice` where the count is 0 | @@M34SHORT@@ |
| 514a | WORLD-514 | none built; read `w21_is_reported_for_an_advice_of_a_request_that_is_in_time_by_the_manifests_timer` (`tests/world-check/standin.rs:325`) | by reading: the test moves the manifest's timer across the answer time (1,999, 2,000, 2,001, 2,002) and the answer time across the timer (2,000, 2,001), so a comparison with a fixed timer or by `>=` is noticed |

The lane's sharpened plant for 503 writes `records_advice` under a version 5 manifest; that is the other half of the line ("none of them when it is any other number") and says nothing about the half M34 tests.

## 8. The digests of the versions 1 to 5

Run with the machine alone (`flock turnstile flock machine`), at `d4e03e54` in `repo`, 0 tracked files changed, release build made in this clone from this head; `NOTES/tools-main-pc/digests.sh` with both tables, each in a fresh `target/move`. Clock line before and after each: `back 0`.

- `digests-v5.table`: 12 rows, **ALL-SAME** (`inspect/logs/digests-v5.log`, `digests-v5.txt`; 03:37 to 03:44). slice `fd486ba3…`, payments `9d2750f6…`, fees `07d6462a…`, expiry `1ee4b27c…`, limits and limits-kill7 `a06ff7ac…`, hostile-expiry `a83e48a4…`, hostile-expiry-clearing_after_expiry `4f4c0a5d…`, hostile-limits `8fe064c7…`, rules3 `110d6ff5…`, rules4 `677b638f…`, year-rules4 `56155d4a…`. Every row: `check` exit 0 with 0 violations, `compare` exit 0.
- `digests-v4.table`: 20 rows, **ALL-SAME** (`inspect/logs/digests-v4.log`, `digests-v4.txt`; 03:44 to 04:16). The ten of slice, payments, fees, expiry, rules3, rules4, year `4f32e07e…`, year-rules3 `2e485bd6…` and year-rules4 each plain and with kill 7, and the two hostile ones.

The digest of the set `standin`: sha256 `8f1fdab0b469cd6de60a3253cd110334e809b11fa0b3ae7109ed77e17949215b`, identity `6eaeeb6f…719b`, held by `standin::the_set_standin_has_the_digest_and_the_identity_held_for_this_generator_version` (green in the leg; red under G13, G15, G36). The mutated set: `916176128477f9bb…0b9d`, held by the test of WORLD-474 (green in the leg); it has no second source, as the lane says.

## 9. The leg

`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `d4e03e54`, machine alone, 03:12 to 03:33, clock `back 0` before and after; `inspect/logs/leg-d4e03e54.log`. It compiles.

- **48 results: 3,944 passed, 5 failed, 20 ignored; 3,969 test lines.**
- The leg before (`NOTES/out/v6/E6/logs/leg.log`, `453f562b`): 3,973 passed, 1 failed, 20 ignored; 3,994 lines, of which 214 are `tests/settle.rs` a second time, so 3,780 names.
- **No name is gone.** 189 are new: library 41, `world-params` 19, `world-check` 15, `world-gen` 12, `world-mutate` 6, and the oracle's `tests/standin.rs` 84 and `tests/standin_lines.rs` 12 (`inspect/logs/names-e6.txt`, `names-head.txt`; names compared with their program).
- The five failures: the four of 1.1 and the pipeline's `mutants::every_fragment…` (3.2).
- What the lane did not run whole: the library, 1,000 passed, 1 failed, 2 ignored, with all 97 tests of `proof::check` passed; and the two programs that hold the modules `tests/version-3` and `tests/version-4`, which the lane edited in `44a6ccef`: `proof-check` 126 passed, 1 failed, and `proof-core` 298 passed, 2 failed. The three failures there are those of 1.1; none comes from the literals the lane changed in the two modules.
- The world's own: `world-params` 177 passed, 3 ignored; `world-check` 124; `world-gen` 68; `world-mutate` 28. These are the lane's numbers.

## 10. The other things asked

### 10.1 The third model and my own generation of `standin`

- Run: `third-model/stand-in/standin_world.py` (with `PYTHONPATH=../mid-year-rule`, through the light queue) prints sha256 `8f1fdab0…215b`, 4,349 records, 199 advices, 8 beyond the range; targets: every advice kind 199, `advice_late` 76, `answer_legs_differ` 1,530, `late_request_answered` 262, `answered_request_late` 1,268 (`inspect/logs/third-model-standin.txt`).
- @@OWN@@
- **What the equality is worth.** The model was written before the code, to choose the values of the set; the text's numbers (4,349 records) come from it. It decides approvals by a model of its own and not by the oracle, so the equal bytes also say that the two agree on which late requests the network approves. Its `silence()` has the shape of `silent_until` (the day before and the day, the later end), and both read the same sentences of §4.8, so a misreading shared through the text (the issuer counted from 1 in the key, the UTC day) would not show. The lane could read the model's folder. The equality covers one seed and one set: not an advice exactly at the end of the range, not the bounds of the settings, not the manifest's text, not the bytes of a mutated stream. For those the tests and the plants of section 6 are the evidence.

### 10.2 Versions before must not move

- Run: the digests of section 8.
- Read, for a path by which version 6 could change an earlier draw. I found none. Below version 6 `params.rules.standin()` is `None`: the answer time is 0, no stream of the concerns 14 to 16 is opened, and `answered_after(leg, 0)` seals the bytes as before. The three concerns draw from streams keyed by their own number, so they cannot shift another stream at version 6 either (WORLD-475; G-plants do not touch it, the lane's test `every_purchase_is_attempted_alike_under_any_stand_in_settings_and_at_version_5` holds it, taken from the lane). `Place::Advice` is the last place of the order.
- Tests that hold it: the pinned digests of the reference stream, of the mutated reference stream and of the sets `payments`, `fees`, `expiry` and `limits`, and `a_file_of_version_two_to_five_is_the_expected_stream_byte_for_byte…`; all green in the leg. By `git diff 453f562b d4e03e54` the lane changed no pinned 64-digit value (it added two, for `standin`) and removed no test function.
- The one thing that did move at the versions 1 to 5 is the text of 1.1.

### 10.3 No silent arm

Read, every `match` over a rules version or over `Rules` in the lane's files, and a `grep` for `== 5`, `>= 5`, `== 6`, `>= 6` in them.

- `src/world/params.rs`: the matches over `Rules` (the accessors `payments`, `late_fees`, `holds`, `limits`, `standin`, `version`, `parts_mut`) name every variant and have no catch-all; a `V7` will not compile until each is written. `Rules::of` ends in `other => Unknown(other)`: 7 is unknown, loudly. `set_rules_version` ends in `_ => Err(64)`. `not_of_this_version` takes the last version from `RULES_VERSIONS`.
- `src/world/request.rs:86`, `mutation_kinds`: `_ => &[]`. At 7 it gives no kind, so every request is refused with 64: wrong at 7 but not silent, and the line (WORLD-287) says "none for another value".
- `src/world/check.rs`, `mutate/targets.rs`, `edited.rs`: what belongs to version 6 is asked through `rules.standin().is_some()`, so it follows whatever later version has the settings; `check.rs:151` maps an unknown version to property W1.
- No `== 5`, `>= 5` or `== 6` in the lane's files outside tests.
- Not the lane's, read on the way: `wire` has `rules_version == 6` in `LegPayload::reserved_is_zero_at`, `7 if rules_version == 6` in `RecordKind::from_code`, and `_ => 4` in `RecordKind::all`. At version 7 these would say that an advice is no record and that an answer time is a non-zero reserved byte. For the pipeline lane.

### 10.4 The two commits outside the world's files

- `b062c34d`: one arm `Rules::V6` in `src/proof/compare/payments.rs` and two counts in a full literal of `tests/proof-core/support.rs`. `44a6ccef`: four fields passed on in `oracle_params` (`src/proof/predict.rs:63` to `66`) and the four as 0 in nine test literals. Read: each is the least that compiles. Together 10 files, 21 lines added, 8 removed; nothing else outside the world's and the oracle's files differs between `453f562b` and the head (`git diff --stat`).
- At the versions 1 to 5 nothing changes: the oracle reads the four fields only where `rules_version >= 6` (`oracle/src/plan.rs:108` to `130`, read), and the digests of section 8 are the run.
- Whether a test would notice zeros at version 6: 3.3.

### 10.5 The decision

`world::mutate` refuses a base of version 6 with exit 65 when the two legs of a request have different answer times (`targets.rs:159`).

- **Does a line ask for it?** No. `world-design.md` §8.1 step 4 speaks of "a base whose records lack the structure that the targets and places rely on"; no line of the specs file states step 4, and the test cites WORLD-132, which is about step 2 (2.1).
- **The other reading.** Such a base is accepted: the kinds 62 to 64 go by the answer time of the `AUTH_DECIDE` leg, as W21 does (WORLD-514 says "the first such `AUTH_DECIDE` leg"), and `answer_legs_differ` on a request whose legs already differ has a defined result by WORLD-528.
- **Which is right.** A base must be a well-formed stream (§8.1), and a well-formed stream of version 6 has equal answer times in both legs (W9, WORLD-508). `mutate` does not run `world::check` on its base, so step 4 is where a base that is not well-formed is met. The refusal follows the design's sentence. I take the lane's reading as the better one.
- **What it costs later lanes.** Little. `generate` never writes unequal legs (WORLD-481; plant G81 is noticed), a mutated stream cannot be a base (WORLD-132), so only a base written by hand or edited is refused. A lane that wants to mutate such a stream has to go through `manifest_for_edited`, as before version 6. The refusal is the stricter reading and can be loosened without changing a byte of any stream.

### 10.6 Nothing under `crates/` or `conformance/`

Run: `git diff a3964d8f d4e03e54 -- crates conformance` is empty. `git diff a3964d8f d4e03e54 -- docs` is empty too: the lane changed no text and no marker.

## 11. Breaks

In the form of `gym/card-year/BREAKS.md`. The last entry on the branch is B-111; the number below is mine, taken in this page only, and the joining lane gives the real one.

## B-112 Three tests pin the text of a refusal that names the versions, and version 6 in the world changes that text

- Class: harness
- Status: open
- Claim: the tests of the card year are green at a head that is handed over (`AGENTS.md`, "Green before merge"), and the lane's page: "Nothing changes at versions 1 to 5"
- Found by: the whole leg at `d4e03e54` with the machine alone; no seed, the three tests draw nothing (the commands they run take the seed of the set `slice`, `4341524459454152`)
- Reproduce: at `d4e03e54`, `cargo test -p nc-gym-card --test proof-core a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`, `cargo test -p nc-gym-card --test proof-core a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`, `cargo test -p nc-gym-card --test proof-check at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing`
- What happened: expected, green. Observed, `generate --hold-days 9: 64 hold_days is a setting of rules versions 4 to 6, and these are parameters of version 1` against the pinned "rules versions 4 and 5"; `late_fee_first is a setting of rules versions 3 to 6` against "versions 3, 4 and 5"; and "this program follows 1 to 6" against the pinned "rules_version is 99, this program follows 1 to 5"
- Root cause: `5e5b4d27` made `Rules::of(6)` a known version and gave the refusals of `WorldParams::set` one sentence with the first and the last version; the tests that pin the old sentences are in files of other lanes, and the lane did not run them
- Fix: none yet; three literals (1.1)

## 12. What I did not verify

- **Four runs that did not get a slot.** From about 04:50 to 06:50 runs of other sessions that take the machine alone stood one behind another at the turnstile (up to seven at once), and a run in a shared slot waits behind all of them; my last driver waited 1 h 25 min and was then stopped. Open: M34, X46b and X60 against the five world programs whole; the plants build with no plant against the same (the baseline); Z216 against every program of the package. To do them: a clone at `d4e03e54`, `python3 inspect/plant.py CLONE`, `cargo test --no-run -p nc-gym-card` (log to `CLONE/../logs/build-plants3.log`, which `z216.sh` reads for the names of the programs), then `inspect/drive2.sh CLONE inspect/plants`; `plants/whole.list` holds the four names. What I say of these four in 1.2, 2.1 and 3.3 is by reading.
- The oracle (`cc/v6-oracle` up to `9df4fb09`) and the pipeline's commits: not mine. Where a test of the world goes through the oracle, I took the oracle as right.
- That the lane's tests were red before its code (2.2), and the lane's 216 plants: taken from the lane, except the five lines of section 7.
- The lines with "No plant of mine" in section 5 (467, 473, 474, 475, 499, 501, 504, 506, 511, 515, 517): read against the code; for the tests I read the names and, where section 5 says so, the bodies.
- The lane's digests at `5d8facdf` and `5e5b4d27`: not repeated; I ran the head.
- WORLD-474's value: no second source exists; I did not make one.
- The GnuCOBOL leg, `cargo publish --dry-run`, `cargo test --workspace` and the release run of `settle`: not asked and not run. The lane touches no crate and no manifest of a package.
- A run of a version 6 stream through `card-year run` at this head.
- The worktree `~/projects/nanocrick-v6-world` itself: I read the branch from the repository, not the worktree's files, and did not check that the worktree is clean.
