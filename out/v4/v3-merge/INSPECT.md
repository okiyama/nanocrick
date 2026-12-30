# Inspection of the merge of version 3 into version 4

Branch `cc/v4-v3` of `nanocrick`, head `51fe1d8b`: the merge `ff0b6e96` of `cc/v3` (`80e9dedc`) into `cc/v4` (`7c39fd22`), base `29448e9f`, and
four repairs. I did not make it. Everything below was read or run by me unless it says otherwise.

## Verdict: DO NOT MERGE

There is one blocking finding. It is in the requirement lines and the design text, not in the code: ten closed lines are false of the merged
program, and the design states the opposite of what the program does at version 4. The fix is about a dozen lines of documents. The code, the
resolution of the conflicts, the behaviour and the test leg passed everything I tried. Tests read
`proof-design.md` (the library tests in `src/proof/compare/payments/tests/worked.rs` and `tests/proof-errors.rs`), so after the fix run
`cargo test -p nc-gym-card --lib --test proof-errors`. A new whole leg is not needed for documents alone.

## Blocking

### 1. Repair `79be1f9b` made ten `[x]` lines false, and the design and one line contradict the program

**Where.** `docs/intent/gym/card-year/proof/proof-specs.md`, lines NC-GYM-CARD-PROOF-175, 183, 184, 185, 186, 190, 191, 466, 545 and 1013;
`docs/intent/gym/card-year/proof/proof-design.md` §8, line 954.

**What is wrong.** Since `79be1f9b` the invariant checker evaluates nothing at rules version 4. These lines name no version and are `[x]`. The
preamble of the file says of such a line: "it is `[x]` when it holds at every version that the program follows … **and no gap at another version
is known**". The gap is known; the repair made it. The author leaves the lines closed and cites the preamble for a version that "the program
does not follow yet". That clause is about lines that name a version, or say "or higher", and does not cover these.
The author names eight of the ten. PROOF-184 and PROOF-1013 were missed.

| Line | What the text says | What the program does at version 4 | Smallest honest state |
|---|---|---|---|
| 175 | At a clean barrier V14, V15 and V16 are evaluated | Names them as skipped, at 71 of 71 clean barriers | `[ ]` |
| 183 | With `--previous`, V18 is evaluated against that image | Skipped | `[ ]` |
| 184 | V17 is evaluated on an image of a run directory, whether or not the stream is well formed | Skipped | `[ ]` |
| 185 | V18 is evaluated against the latest earlier image | Skipped | `[ ]` |
| 186 | In a well-formed stream a `recon_breaks`, a `ticks_ignored` or an approval flag is a violation | Skipped; none is reported | `[ ]` |
| 190 | `run --check-invariants` evaluates the invariants when a commit closes | Evaluates none; `checked    0 of 71 epochs` | `[ ]` |
| 191 | The same on a restored image without an `epoch` line | Evaluates none | `[ ]` |
| 545 | `INV-029` is evaluated at every barrier | Skipped | `[ ]` |
| 1013 | With a short sink, `check` evaluates V17 against the records there are, names the file and exits 1 | Names the file and exits 1, but does not evaluate V17 | `[ ]` |
| 466 | `check` that finds no violation and no other failure exits 0, "also when it reports invariants as skipped" | Exits 2, by PROOF-015 | Change the text, see the fix; else `[ ]` |

For PROOF-466 a marker is not enough, because the line asks for exit 0 where PROOF-015 and the new tests ask for 2. Design §8 has the same
contradiction: "Skipped invariants do not change its exit code". Neither design nor requirement lines mention the new behaviour (nothing
evaluated, an epoch without an evaluation not counted, exit 2), although `AGENTS.md` asks for design, lines and tests before code. Only the README describes it.

**Why it blocks.** The next lane is the checker of version 4. It finds its work by the `[ ]` lines, and these ten are its work.

**Smallest fix.**
1. Set 175, 183, 184, 185, 186, 190, 191, 545 and 1013 to `[ ]`.
2. In PROOF-466 say "When `card-year check` evaluated at least one invariant, finds none violated and …, it shall exit 0". It is then true at every version and can stay `[x]`.
3. In design §8 say that for a rules version the checker does not follow it evaluates no invariant and names each as skipped, that no epoch counts as checked, and that the command exits 2; and limit the sentence of line 954 to a judgement that evaluated something.

## Not blocking

1. **No test runs `run --check-invariants` with kills at rules version 2 or 3.** My plant 14 (`>=` for `>` in `not_followed`, `check.rs:33`)
   makes a correct version 3 kill run say that the checker does not follow its version. The six test programs I ran against it stayed green, and by reading `proof-kill` checks a kill run of version 1 only.
   Run by hand, `run --fixture fees --check-invariants --kill-seed 7 --kills 5` with the plant checks 366 of 366 epochs, then says that every
   check is skipped, and exits 2; the clean build exits 0. Fix: one kill run over `fees` in `tests/proof-check/late_fees.rs` that requires exit 0 and `366 of 366`.
2. **`attack invariants --case` would pass in silence at version 4.** Read in `check.rs` (`judge_images`), not run. The suite reports only
   what the checker evaluated and relies on floors for the rest; with `--case` there are no floors (design §13.2 says so). A version 4 fixture
   added before the checker follows it fails in the whole suite and passes with `--case`. Unreachable today, since no fixture has version 4. The author's page says
   that both suites "fail and do not pass silently", which is not so with `--case`. The checker lane should add its fixtures after the checker, or require at least one evaluated invariant.
3. **Two comments are false since the merge.** `src/proof/digest.rs:104` and `src/proof/compare/payments.rs:51` say that only rules version 3 has
   late fees. Version 4 has them, and `run` prints the line `fees` there.
4. **The marker rule can be read in two ways.** The README says that the program follows version 4 "in part", while the preambles count a version either as followed or not. Under a strict reading the 20 reopened lines about the checker, the
   report and the flag could have stayed `[x]`. Opening them is the safer choice (section B). A sentence that a version counts for a line once the command it is about follows that version would settle it.

## A. Nothing of either side is lost

- **Outside the seven conflicted files the merge is exactly what git makes of the two sides.** I repeated it with `git merge-tree` and compared the trees: only the seven files differ.
- **Requirement ids.** 2,683 in `cc/v3`, 2,814 in `cc/v4`, 2,814 at the head; none missing, none twice, none new. No line was changed in wording by both sides, so none needed a choice. The head carries the wording of the
  side that changed it: `cc/v3` for PROOF-1085 and 1180, `cc/v4` for all others. With the markers taken away, `proof-specs.md` differs from `cc/v4` in three lines, all of them changes of `cc/v3`, and `engine-specs.md` in none.
- **Markers.** Apart from the 28 lines of section B, every marker is the one that the side which changed it gave.
- **Tests, by a scan of the source.** 39 test functions of `cc/v3` and 2 of `cc/v4` are not at the head. I checked each of the 41: all stand in the base and are absent from the other parent, so that side removed them. No test that
  either side added is missing. Three are new, as the author says. I did not check which commit removed which.
- **Engine side.** `src/ops`, `src/settle`, `src/world`, `src/wire` and `oracle/src` are those of `cc/v4`; `src/run` differs by one `@spec` id of `cc/v3`. Nothing under `crates/` or `conformance/` changed.
- **Pinned digests.** Every hexadecimal string of 16 to 64 digits in the card year and its design tree of either parent is at the head, and none is new. The committed fixtures are unchanged.

## B. The markers

**The 28 reopened lines are rightly open.** Each names version 4, says "or higher", or speaks of the version of the manifest. None is bounded to version 3, so no inspected work was undone.

| Lines (PROOF-…) | Why open is right |
|---|---|
| 575, 577, 646 | They list version 4 as a value of `--rules-version`. The command knows 1 to 3, as the README says |
| 004 | The default directory. No command makes a version 4 stream, and no test names its directory |
| 174, 586 to 591, 644, 1056, 1171, 1174 | The checker evaluates nothing at version 4 |
| 579, 580, 1052, 1053, 1170 | `report statements` prints the text at version 4, but no test sees it: plant 24 takes the fee text away there and every test I ran passes |
| 582 to 585, 1055 | `run` prints the lines, but no test looks at them: plant 23 takes the line `fees` away at version 4 and every test I ran passes |
| 1067 | The only test of `last_statement` that cites it runs version 3 |
| 1068, 1177 | No test that cites them is at version 4. A unit test (`predict/tests.rs`) already shows the fee amounts reaching the model there, so 1068 lacks little |

The other lines that name version 4 and are closed hold: 206, 597, 666 and 1065 have tests at version 4, and 188 is met by the output of `check` and `run`. I read all lines that `cc/v3` closed and that stayed closed,
and all closed lines about the checker. Those false at version 4 are the ten of finding 1.

## C. Behaviour, release builds of the head and of both parents

| Streams | Compared | Result |
|---|---|---|
| Versions 1 to 3: `golden`, `hostile`, `short`, `payments`, `hostile-payments`, `fees`, `hostile-fees` | Head and `cc/v3`: every file of the run directory with all images kept, and the texts of `generate`, `check-stream`, `run`, `compare`, `compare --epochs all`, `check`, the three reports and `export`; for the two fee streams also `run --check-invariants` without and with 5 kills | Byte-identical: 148 texts and every file |
| Version 4: `expiry`, `hostile-expiry` | Head and `cc/v4`, the same commands without `generate` | Streams, images, sinks, `epochs.tsv` and exports identical, digests equal. The texts differ where intended: `run`, `report summary` and `digest.txt` gain `rules`, `payments`, `minimums` and `fees`, `report statements` gains payments and fees, and the checker is silent |

- **Version 3.** `compare` agrees at 366 of 366 epochs of `fees` and 364 of 364 of `hostile-fees`. `check` finds 0 violations in both. Over `fees` it evaluates V1 to V25 and the four other checks; over `hostile-fees` it skips three because the stream is not well formed.
  `run --check-invariants` checks 366 of 366 and 364 of 364, also under 5 kills. Digests `07d6462a…` and `8128fbe9…`.
- **Version 4.** `compare` agrees at 71 of 71 and 70 of 70 epochs. Digests `1ee4b27c…` and `a83e48a4…`, the same on `cc/v4`.
- **What the author says of version 4 is what happens.** `check` prints `evaluated  none` and 34 `skipped` lines and exits 2, also with `--epoch`, `--previous` and for one image with `--manifest`. `run --check-invariants` says `0 of 71 epochs incomplete, exit 2`, names the
  checks as skipped and exits 2, also under kills. `run` and the reports exit 0, and `run` and `report summary` print `?:174` (`?:223` for the hostile stream). `report decisions` names 174 requests `EXPIRED`.
  `attack oracle` passes 151 cases and `attack invariants` 53, both at the scale `release` and without a version 4 stream.
- **Nothing that checks passes in silence at version 4.** `report` and `run` do not say that they leave out the mark `AFTER_END`; the README does, and PROOF-1194 is open. The latent case is non-blocking finding 2.
- **The old checker on `cc/v4` did report false violations**: 80 on the last image of `expiry`. The repair was needed.
- **The guard fires at version 3.** With one barrier silently unjudged (plant 18), `attack oracle --case F0` fails with "the invariant checker judged 91 of 92 barriers", T8 with 60 of 61, and P0 (version 2) with 60 of 61. The clean build passes all three.
  With the guard itself removed (plant 19), one unit test fails.

## D. The conflicted code

`src/proof/compare/payments.rs` has one conflict, in `EdgeStream::constants`. The merged line takes the fee amounts of `cc/v3` and adds `hold_days: 0` of `cc/v4`; the field is not read below version 4. The conflict in its tests is the same line in the
helper `model`. In `tests/run-assemble.rs` only imports conflicted. All three are right, and no hunk of either side is missing.

I planted 27 errors, one at a time. For each I ran the library tests, `proof-check`, `proof-core`, `proof-compare`, `run-assemble` and `run-start`; `proof-matrix` only for the clean build and plants 1, 2, 6, 17 and 23, to save time under the lock. The clean build has no failure.

| Plant | Tests that fail |
|---|---|
| 1 fee amounts exchanged in the attack's constants | 35 |
| 2 the side of `cc/v4` taken in the hunk (no fees) | 51 |
| **3 `hold_days: 7` in the same line** | **0**, equivalent below version 4 |
| 4 fee amounts exchanged in the attack's manifest | 40 |
| 5 statements asked for at version 4 and not 3 | 11 |
| 6 checker follows only to version 2 | 78 |
| 7 checker judges version 4 by the forms of version 3 | 2 |
| 8 `transitions` without its version guard | 1 |
| 9 names only V1 to V25 as skipped | 2 |
| 10 `check` at version 4 exits 0 | 1 |
| 11 epochs without an evaluation count as checked | 1 |
| 12 `run` gives the wrong reason at version 4 | 1 |
| 13 a kill run gives no reason at version 4 | 1 |
| **14 the reason is given at version 3 too** | **0**, non-blocking finding 1 |
| 15 `compare` gives the oracle a term of 1 day | 3 |
| 16 `compare` caps the first fee | 3 |
| 17 run constants lose the fees at version 4 | 5 |
| 18 one barrier left unjudged in silence | 98 |
| 19 the guard over unjudged barriers removed | 1 |
| 20 V3 without the fee at version 3 | 41 |
| 21 the open cycle's fee read as 0 at version 3 | 57 |
| **22 `check_inputs` ignores a refusal of the run constants** | **0**, code and condition as on `cc/v4`. Every manifest I know of that would reach it is refused by an earlier check |
| **23 line `fees` at version 3 only** | **0**, line 1055 is open for this |
| **24 fee text of the report at version 3 only** | **0**, lines 1052, 1053 and 1170 are open for this |
| 25 payments out of turn taken only from version 4 on | 30 |
| 26 V29 missing among the skipped | 1 |
| **27 a table difference named by the fields of version 2** | **0**. Changes the field name in a failure message of the attack, not whether it fails; the line is that of `cc/v3` |

Six survive. Plants 14 and 27 are gaps in the tests at version 3, 23 and 24 are known open lines at version 4, 3 is equivalent, and 22 is not from this merge.

## E. Breaks and README

`BREAKS.md` is that of `cc/v4`, byte for byte; `cc/v3` did not touch it. B-001 to B-105 are there without a gap or a double heading, and B-105 has its commands. Every requirement id it names exists. The README is true of the merged program where I
checked it. It says that `check`, `run --check-invariants` and `report` do not follow version 4 yet, and what they do there.

## F. The leg

At `51fe1d8b` on a clean clone, under the machine lock, after a build. The laptop was suspended from 07:37 to 08:01 and from 10:59 to 11:06 on 30 December, each time while my runs waited for the lock; the kernel log shows no suspend inside any run that I count. Scripts and logs are in `/tmp/claude-1000/s/932045526554/scratchpad/insp.SFwd`.

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast`, 08:05 to 08:26 | 3,066 | 0 | 17 |
| `cargo test --release -p nc-gym-card --test settle` | 203 | 0 | 0 |

These are the author's numbers, and the 3,083 test names are the same as in the author's log.

## For version 4's checker lane

**Closed lines that are not yet true at version 4:** PROOF-175, 183, 184, 185, 186, 190, 191, 466, 545, 1013.

**Closed and only empty there**, since nothing is evaluated or reported: PROOF-187, 189, 192, 193, 559, 702, 1060, 1172, 1173. Read them again when the checker evaluates version 4.

**Code that needs version 4:** `EdgeStream` has no term. `constants` passes `hold_days: 0`, which `RunConstants::new` refuses at version 4, and `write` puts the case's fee amounts into the manifest at version 3 only. The attack asks for
`report statements` only where the version is exactly 3 (`payments.rs:750`). `violation` knows only names of the form `V<number>`, which fits V26 to V30.

## Not verified

- No other leg of the repository's gate ran: not the workspace build, `crates/`, `conformance/` or the other gyms.
- No attack suite but `oracle` and `invariants` ran as a command, and nothing at the scale `long`. The world set `year` was not run.
- The plants did not run against `proof-kill`, `proof-attacks`, `proof-sim`, `proof-errors` and the other test programs not named in section D. A survivor could be noticed there.
- I did not work out a figure of version 4's report or run text by hand.
- I did not run the reproduction commands of `BREAKS.md`.
- I once started `card-year` without arguments, which prints the usage text, outside the machine lock. That broke the protocol; it was no measured run.
