FIT TO BUILD ON

Object: branch `cc/v3` at `b5b6ad75`, base `ef62be98`. Inspected 29 December 2026. Nothing in the worktree was edited.
Paths are under `docs/intent/gym/card-year/` unless they begin with `gym/`. Prefix `NC-GYM-CARD-` is left out of ids.

## Blocking findings

New: none.

One blocking finding of the earlier inspection still stands and has to go before PROOF-1070 is built: **B1 of `INSPECT-TEXT.md`**, `rules/rules-design.md:702`: "S0 closes on 21,184 and is due on 21,207, S1 closes on 21,215 and is due on 21,238. `cut_day` is `closing_day + 1`." It is false for F10, F11, F17, F18 and F19, and PROOF-1070 (`proof/proof-specs.md:1050`) requires "general sentences" of each program. The correction there is right.

I weighed findings 1 to 4 below as possible blockers. They are not, because finding 1 changes nothing at versions 1 and 2, and for the others another requirement, a test or the existing code states the right thing. They should still be corrected before the lane that touches them.

## Other findings, by weight

All 23 are new: neither earlier report has them. Those marked (old) were already in the text at `ef62be98`.

**1. The program runs a stream of version 3 that it does not follow, and calls it right.** `gym/card-year/src/wire/consts.rs:6` is now `RULES_VERSIONS = 1..=3`, and `src/run/inputs.rs` refuses only what lies outside it, while settlement, the operators and the checker know version 2 as `== 2` and treat 3 as version 1.
Shown: the stream of the fixture `short` with `rules_version = 3` and a new `identity` line, nothing else changed. The program of `ef62be98` exits 65, "rules_version is 3, this program follows 1 to 2". The program of `b5b6ad75` exits 0 with a digest; `check` says "violations 0"; only `compare` fails (epoch 6, slot 53, seven slots differ).
By reading, a true version 3 manifest, with payment and fee lines, is still refused by the manifest reader, so only a manifest that lacks these lines gets through. No version 1 or 2 behaviour changes. `FOR-INSPECTOR.md` calls a program right that calls version 3 unknown; this one no longer does, and the README sentence "the commands do not follow it yet" does not warn of it.
Correct: refuse version 3 at the start until settlement follows it, or make WORLD-360 (a version 3 manifest without its lines is refused) the first thing the pipeline lane builds. `cc/v3` should not reach the card-year line before that.

**2. Two manifest requirements contradict WORLD-303.** `world/world-specs.md:235` (WORLD-273) and `:238` (WORLD-276): "Where the rules version is 2 or higher, the card year's manifest writer shall write the payment settings …", "… shall carry the number of `PAYMENT` records …".
WORLD-303 (`:35`) wants these lines at 2 or 3 "and none of them when it is any other number", and the writer also writes manifests of unknown versions; WORLD-278 and 280 agree with 303. The same words stand in `world/world-design.md:33`, `:56` and `:1041`; `:468`, `:532` and `:981` say 2 or 3.
Correct: "Where the rules version is 2 or 3, …" in all five places.

**3. A requirement that is false once there are three versions.** `proof/proof-specs.md:586` (PROOF-649, `[x]`): "through two models of the oracle that differ in `rules_version` alone and require … equal slots but for `STATEMENT.flags`, `STATEMENT.minimum_due` and `LEDGER.past_due`".
A pair with version 3 fits the words, and over P0 it also differs in `late_fee`, `new_balance`, `cycle_late_fee`, `posted_balance` and `open_to_buy`; PROOF-1082 requires that such a comparison fails. The code compares 1 with 2.
Correct: "through two models of the oracle, one at rules version 1 and one at 2 with otherwise equal parameters, and require …".

**4. The wrong worked case is named.** `proof/proof-design.md:1570`: "**False** where V20 is silent (§8): V24 and V25 take the mark as given. The comparison with the oracle finds it, and F18 states the values for one such case".
V20 is not silent in F18. S0 is due on 21,238 and S1 closes on 21,215, so S0 is not *tested*, and V20 then allows no mark. The case that fits is F13: S0 is tested, credits 6,000 equal the minimum 6,000, no barrier stands between due day and cut. A program that tests before it credits leaves mark 1, fee 3,000, balance 597,000 and minimum 8,970, and V2, V3, V4, V19, V20, V24 and V25 all hold (worked by hand).
Correct: "… and F13 states the values for one such case".

**5. A second way of the fee into the stream is denied.** `world/world-design.md:35`: "The fee reaches the stream only through the statements that cardholders pay from (§4.6)."
The fee also lowers `open_to_buy` (`rules/rules-design.md:580`, "Decisions of the next window see that figure"), so a purchase can be declined and then has no clearing. `world-design.md:248` itself says that the approvals differ.
Correct: "The fee reaches the stream through the reference model in two ways: through the statements that cardholders pay from (§4.6), and through the open-to-buy, which it lowers, so that a purchase can be declined and then has no clearing (§4.4)."

**6. Which amounts a run without fee flags has.** `proof/proof-design.md:98`: "With `--rules-version 3` and no fee amount the run has the default amounts of the rules leaf." `world/world-design.md:173`: "so a request for version 3 that names no amount runs with the defaults."
False for `--world fees --rules-version 3`: the set keeps 2,000 and 2,900 (WORLD-340, WORLD-342). PROOF-1051 has it right.
Correct: "With `--rules-version 3`, a set of rules version 1 or 2 and no fee amount, the run has …"; "so a request for version 3 that starts from a set without amounts and names none runs with the defaults."

**7. A manifest under another version is not always well formed.** `world/world-design.md:629`: "A manifest that names another seed, version or fee amount than the one that made the stream is well formed."
A stream with payments under version 1 breaks W3 and W9 (`:601`, `:607`).
Correct: "A manifest that names another seed, generator version or fee amount … is well formed, and so is one with rules version 3 for 2 or 2 for 3 and the lines of that version. Under version 1 a payment is a record of no known kind and breaks W3 and W9."

**8. `[x]` lines that are not true at version 3 today.** Each covers version 3, by its words or by the rule of its document that a line naming no version holds for all three. Set them to `[ ]`:

| Line | Why |
|---|---|
| `engine/engine-specs.md:20`, OPS-007 | "When a data record passes every application check that `rules-design.md` §3.4 lists for the run's `R`, `card.edge` shall return `PASS`." A `PAYMENT` at 3 is rejected; the red test `fees::f13_…` fails with "every record is accepted" for that reason |
| `proof/proof-specs.md:431`, PROOF-174 | "V1 to V13 … in the form they have for the rules version of the manifest": `src/proof/check.rs` has a version 2 form at `== 2` only. INV-002, 003, 004 and 013 are `[ ]` |
| `proof/proof-specs.md:463`, PROOF-188 | at 3 the checker names V19 to V25 neither as evaluated nor as skipped |
| `world/world-specs.md:25`, `:113`, `:269`, `:332`, WORLD-199, 052, 109, 232 | fee amounts are not validated; the model gets 0 for both; W17 and W18 are not judged at 3; there are no mutation kinds at 3 |

**9. A row that its attack has overtaken.** `proof/proof-design.md:1527`: "Years other than December 2027 to December 2028; a range of several years | No stream of the suite lies outside it".
`fees` runs 2028-06-01 to 2029-05-31, F10 also February to March 2027, F11 and F19 October 2028 to January 2029.
Correct: "Dates before February 2027 or after May 2029; a range of more than twelve months | No stream of the suite has them". The R11 row at `:1465` could name the version 3 streams that cross a year's end.

**10. Another such row.** `proof/proof-design.md:1509`: "Two cycles closed by one step while payments arrive, and a statement never tested because the next was cut first | No case states values for them."
F18 states values for the second half. Correct: "Two cycles closed by one step while payments arrive | No case states values for it: F17 closes two cycles in one step, without a payment. A fixture reaches it only by chance".

**11. V23 is not alone at version 3.** `proof/proof-design.md:933`: "one table fits both a mark and none, and only V23, which compares two barriers, finds a mark that was lost."
At version 3, V25 finds it in one table: `cycle_late_fee` above 0 with `past_due` 0. Add: "In a version-3 stream V25 finds it in the one table as well, unless the late fee was 0 or was lost with the mark." In the same way `:931` "V1 to V23 pass" should add V24 and V25.

**12. `[ ]` lines against the legend.** `rules/rules-specs.md:3`: "A `[ ]` line whose condition also covers runs with `R` 1 or 2 holds for those runs; its gap is `R = 3`." WIRE-144 (`:34`), WIRE-147 (`:184`) and INV-038 (`:541`) speak of `R` 1 or 2 alone, so they have no gap at 3. The behaviour is there; the tests of 144 and 147 are red only for a `todo!()` and for a closing assertion at version 3.
Correct: add "A `[ ]` line that names only `R` 1 or 2 waits for its test", or set them to `[x]` when the tests pass. Other `[ ]` lines whose behaviour looks complete by reading: WORLD-241, 243, 244, 278, 280, 286, 305, 312; PROOF-206, 597, 1066 (oracle alone).

**13. The proof specs lack the legend.** `proof/proof-specs.md:3`: "Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred." The three sibling documents say how a line for several versions is marked; here 105 open lines leave it open whether version 2 works.
Correct: add the sentences of `rules-specs.md:3`.

**14.** `proof/proof-design.md:1516`: "An image of a version-1 run resumed under version 2 | … Only a test of the engine leaf shows it". RUN-147 is for any two versions, and version 2 against 3 is untested. Correct: "An image of a run resumed under another rules version | … for versions 1 and 2".

**15.** `proof/proof-design.md:1793`: "**Kills at version 3** | One aimed run over a fee case". Lines 404, 1183, 1568 and PROOF-1086 give two runs. Correct: "One aimed run over a fee case, beside the fixed plans that every stream of `kills` gets".

**16.** `card-year-design.md:52`: settlement "credits payments, closes cycles, cuts statements and tests on each due day whether the minimum payment was made". It says "does all work that joins slots" and leaves out the fee. Correct: append "and, in version 3, charges the late fee when it was not".

**17.** `world/world-design.md:624-629`, the list "It does not verify": it names the fee amounts but not the payment settings and the other parameters that no property of §7 uses. Correct: add "and every parameter that no property of §7 names, the payment settings among them". (old, in part)

**18.** `world/world-design.md:998`: "256 for the slice, 2,048 for the year, 192 for `payments`". Add "128 for `fees`".

**19.** `world/world-design.md:1040`: "together with the payment settings that belong to it". Correct: "with the payment settings and fee amounts that belong to it".

**20.** `proof/proof-design.md:1038`: "The mutated streams and the payment cases of §9.3 are what take both sides outside it." Add "and the fee cases of §9.4".

**21.** `rules/rules-design.md:589`: "One step never closes two due days of one account". False by its words after a late cut: S0 due 24 February, S1 cut on 10 February and due 24 March, next TICK 25 March. No second test follows, so no amount changes. Correct: "One step never makes two due tests of one account".

**22.** `proof/proof-design.md:376`: "they show that the late fee changes no byte of what a version 2 run prints". Four commands over one stream show it; `:1517` says so. Correct: "no byte of what these four commands print for `payments`".

**23.** `engine/engine-design.md:723`: "what is attacked at one version would not be what runs at the other". Correct: "at another".

Beside the merge, seen in passing and not counted: `engine/engine-design.md:727` has three cells in a table of four columns (old); PROOF-935 to 954 and 1110 to 1119 are `[ ]` although the suite `errors` exists and has recorded passes (old, 30 lines).

## The earlier findings in the merged text

| Finding | State |
|---|---|
| TEXT B1 | **stands** (above) |
| TEXT S1, both accepted rulings not written in | stands; the text says "not yet" |
| TEXT S2, S3 | done |
| TEXT N1, STMT-088 does not say that the payment stands after the TICK of its instant | stands |
| TEXT N2 to N6, claims about Regulation Z | corrected |
| TEXT N7 (SETTLE-091), N8 (SETTLE-072, 074), N9 (WORLD-366), N11 (END_OF_STREAM in §10.3) | stand |
| TEXT N10, PROOF-642 and `proof-design.md` §12.2 | stands |
| ORACLE N1, no case for the look back over a year's end | stands |
| ORACLE N2, the refusal names `LATE_FEE_FIRST`, PROOF-1065 the field | stands |
| ORACLE N3, PROOF-1065 to 1067 cited by no test | stands |
| ORACLE N4, the crate does not build | done by the glue |

So 11 stand: B1, S1, N1, N7 to N11, and ORACLE N1 to N3.

## The seven points

1. **Two-version sentences:** findings 2, 3, 14, 16, 18, 19, 23.
2. **False of one version:** 4, 5, 7, 11, 21.
3. **Disagreements:** 2, 6, 9, 10, 15.
4. **The late fee read afresh:** no fault. A model I wrote from `rules-design.md` §6 alone gives all 1,038 values of the 51 worked lines. By hand, F13: S0 has 600,000 and a minimum of 6,000, due 24 January. The TICK of 2 February credits 6,000 first, tests 6,000 >= 6,000, charges nothing and cuts S1 with 594,000 and a minimum of 5,940; text and oracle say the same. `oracle/src/settle.rs` agrees with §6.4 to §6.6 in the order of the step, the look back `max(0, v − 6) ..= v − 1`, the cap and the minimum.
5. **Markers:** 8, 12, 13.
6. **Regulation Z:** no claim goes beyond the registry in `card-year-design.md` §8. The amounts are called an inference where they are one. I opened no source.
7. **Texts of version 2:** the origin is true. I built `ef62be98` in a scratch clone (release) and ran the four commands: all four texts are equal byte for byte. The test compares the whole of each output as bytes. It checks only the form of `texts-from.txt`, not which revision it names. Overclaim: finding 22.

## The author's claims

- **Tests, by script over both logs:** true. Base 2,519 green; now 2,483 green under the same name and 8 renamed, so 2,491; 27 red under their name and 1 renamed (`code_5_is_a_payment_…`), so 28; 69 red in all, 58 in `tests/settle.rs` and 11 in `tests/wire.rs`; all 69 stand in `red-tests.txt`; the same 17 ignored.
- **Seven red tests read, in code and log:** each fails for missing version 3 behaviour.
  - `payments::a_payment_credited_a_step_after_the_due_day_changes_nothing_but_the_mark` and `payments::at_version_1_a_closed_due_day_…`: the harness repeats the step at version 3, where `has_payments` is `== 2`.
  - `fees::f13_…`: the payment is not accepted at 3.
  - `fees::at_versions_1_and_2_the_two_new_fields_stay_zero_…`: passes its version 1 and 2 part, fails at the closing assertion for version 3.
  - `at_versions_1_and_2_any_late_fee_amounts_are_accepted_…`: `todo!()` in `late_fees()`.
  - `code_5_is_a_payment_…` and `a_record_of_code_5_is_classed_…`: no kind 5 at version 3.
- **Glue and 3 to 4:** I read the whole diff of `gym/card-year/src`. No behaviour of version 1 or 2 changes: the two zeros in `world/model.rs` are read by the oracle at version 3 only, and nothing calls the `todo!()` functions at versions 1 and 2. What did change is finding 1. The zeros must become the real amounts with the generator.
- **Pins:** the diff over `fixtures/golden`, `fixtures/hostile`, `crates` and `conformance` is empty.
- **Ids:** 2,030, none twice.

## What was read and run

- **Whole, by me:** `rules-design.md`, `rules-specs.md`, `engine-design.md`, `engine-specs.md`, `card-year-design.md`, both files of `decisions/`, `gym/card-year/README.md`, and the source diff.
- **Whole, by three readers I sent, not by me:** `proof-design.md`, `proof-specs.md`, `world-design.md`, `world-specs.md`. I checked every finding taken from them against the text; what they missed I would not know. Findings 2 to 7, 9 to 11, 13 to 15, 17 to 20 and 22, and most of 8, began with them.
- **Oracle:** `settle.rs` but for about its first 47 lines, which I saw as a preview; of `lib.rs` and `plan.rs` the diff.
- **Run:** the four commands of the texts at `ef62be98`; `cargo test -p nc-gym-card-oracle` (203 passed, 0 failed); `--test proof-matrix -- committed_texts only_golden_and_hostile` (3 passed); the trial of finding 1; all under the machine lock. Scripts for ids, test names, markers behind red tests, and the model of the late fee.

## Not verified

- The attack suites, the ignored tests and the whole leg were not run again; the counts come from the author's log.
- No source of Regulation Z was opened.
- The set `fees` against its floor (a reader simulated it and found all ten situations; I did not repeat it).
- The `[ ]` lines named in 12 as complete: read, not tested. Most `[x]` lines that name no version were not checked one by one.
