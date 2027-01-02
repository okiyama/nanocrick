# G6 inspected: rules version 6 in the world

Inspected: `cc/v6-world` at `d4e03e54`, the lane's own fifteen commits (`b062c34d`, `efa6e8b4`, `f60a6d54`, `5e5b4d27`, `44a6ccef`, `eb2e5bb6`, `03e02639`, `7c2a861b`, `c8457c4c`, `3d36ff05`, `b426a4e0`, `7397a538`, `c703dfe3`, `5d8facdf`, `d4e03e54`). Not inspected: the oracle's commits up to `9df4fb09` and the pipeline's up to `453f562b`. I worked in clones of my own under `~/projects/cy-scratch/tmp.9DULv1BwT5` (`repo`: the head, unchanged; `plants`: the head with my plants). Nothing was committed anywhere and nothing was repaired. Scripts and logs are in `inspect/` beside this page.

For each thing stated, how I know it: **run** (a log under `inspect/logs/` or `inspect/plants/`), **read** (a place in the tree at `d4e03e54`), **lane** (taken from the lane's pages and not checked).

## Verdict

**MERGE AFTER CORRECTIONS.**

The world of version 6 is what the 74 lines say, as far as I read and planted: @@CAUGHT@@ The digests of the versions 1 to 5 have not moved. The corrections:

1. Three tests outside the world's files fail at this head because of what the world's code now prints (1.1). Three literals, in files of the joining lane or with the coordinator's leave. Until then the leg of the joined branch is red.
2. The lane's pages say "Nothing changes at versions 1 to 5" and "all green". Both need the exception of 1.1 written beside them: the text of one refusal has changed at every version, and the lane did not run the programs that pin it.
@@CORR3@@

## 1. To put right before the join

### 1.1 Three tests outside the world's files fail at the head because of the world's changes, and the lane's pages do not say so

- **Place.** `gym/card-year/tests/proof-check/version_4.rs:109` (`version_4::at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing`), `gym/card-year/tests/proof-core/expiry.rs:140` (`expiry::a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`), `gym/card-year/tests/proof-core/fees.rs:114` (`fees::a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`). A fourth, `gym/card-year/src/run/inputs/tests.rs:205` (`run::inputs::tests::a_manifest_of_another_rules_version_is_refused`), fails at this head too and is already put right on `cc/v6-pipe` (its line 205 reads "1 to 6" at `2b315806`).
- **What is wrong.** Each pins a text that the world's code now writes otherwise.
  - `Rules::of(6)` gives a `V6` since `5e5b4d27`, so `run::inputs::is_followed(6)` holds and the refusal of an unknown version reads "this program follows 1 to 6". Two tests expect "1 to 5".
  - `WorldParams::set` got one message for every group of settings (`not_of_this_version`, `src/world/params.rs:920`): "hold_days is a setting of rules versions 4 to 6" where `453f562b` said "rules versions 4 and 5", and "late_fee_first is a setting of rules versions 3 to 6" where it said "rules versions 3, 4 and 5". `card-year generate --hold-days 9` prints this at rules version 1, so the output of a command at the versions 1 to 5 has moved. No requirement line and no design text fixes the wording (WORLD-244, 344, 374, 409 and 469 ask for exit 64 and the name; `grep` over `docs/` finds the sentence nowhere), and the old wording would be false now, so the change is right. It is a change all the same, and the lane's page says "Nothing changes at versions 1 to 5".
- **How I know.** Run: the whole leg with the machine alone, `inspect/logs/leg-d4e03e54.log`, 5 failed (the fifth is the pipeline's own, 3.1). Read: the four places; the same files on `cc/v6-pipe` at `2b315806` (three still have the old text); `git show 453f562b:gym/card-year/src/world/params.rs` lines 710 to 722 for the old messages.
- **Why the lane did not see it.** It ran the five world programs and three modules of the library (`STATE.md`, "Tests at the head"), not `proof-core` and `proof-check`.
- **Smallest correction.** Three literals in test files that are not the world lane's: "follows 1 to 6" in `proof-check/version_4.rs:109`, "rules versions 4 to 6" in `proof-core/expiry.rs:140`, "versions 3 to 6" in `proof-core/fees.rs:114`. Either the coordinator gives leave as for `b062c34d`, or the joining lane takes them at the join. The lane's two pages get the sentence that the refusal's text changed.

@@F12@@

## 2. Smaller

### 2.1 The refusal of a version 6 base with two answer times in one request is held under a line that does not ask for it

- **Place.** `src/world/mutate/targets.rs:159` to `162` (`Index::message`); test `world::mutate::tests::standin::a_version_6_base_with_an_advice_of_no_account_or_with_legs_of_two_answer_times_is_refused_with_65` (`src/world/mutate/tests/standin.rs:437`), which carries `@spec NC-GYM-CARD-WORLD-132`.
- **What is wrong.** WORLD-132 lists the causes of step 2 of `world-design.md` §8.1 (the manifest, its kind, the generator version, the rules version, the length and the SHA-256). This refusal is one of step 4 ("a base whose records lack the structure that the targets and places rely on"), for which the specs file has no line of its own; WORLD-227 names step 4 only to order it against the target directory. The behaviour is held by a test (@@X60@@) under a line that does not state it. The two readings are in 10.5.
- **Smallest correction.** A line from the lane's free block (WORLD-539 on) that says what step 4 refuses at version 6, cited by this test; or the owner's word that step 4 needs no line. No code changes.

### 2.2 The order of the commits does not show that the tests were red before the code

- **Place.** `git log --format='%h %ad %cd'` over the lane's commits.
- **What is wrong.** The six commits `03e02639` to `7397a538` (tests, then code, for the generator, for the check and for the mutation kinds) have author times within seven seconds (00:42:48 to 00:42:55) and one committer time (01:16:58): they were cut from finished work in one go. That the tests were red before the code rests on the lane's logs (`logs/genred_lib.log` 18 failed, `genred_wg.log` 1, `chkred.log` 15, `mutred.log` 25, `wp-red.alone.log` 43), which I cannot reproduce from the commits. What I did reproduce is that the tests can fail for the reason they name: section 6.
- **Smallest correction.** None in the tree. The lane's page should say how the six commits were made.

### 2.3 The lane's plants for the floor of `standin` are blunter than its page says

- **Place.** `plants.patch` of the lane, the plants for WORLD-489 to 496.
- **What is wrong.** Each changes values of the set, and 491, 492 and 496 share one plant, "no silence and no slow answer", under which no request is late at all. That shows that the three tests fail when nothing is answered by the network, not that each fails when its own situation is missing. My plants take one situation away at a time (F489 to F496 in section 6): each of the eight tests fails for its own. So the tests hold; the lane's evidence for them did not show it.
- **Smallest correction.** None needed in the tree.

### 2.4 A note of the lane asks for what is there

- `STATE.md`, "Needs in other lanes' files": "E6, `src/run/constants.rs`: take the four stand-in parameters from `manifest.params.rules.standin()`". `src/run/constants.rs:37` to `51` does that at this head, since the pipeline's `a9810f22` (read; `git log a3964d8f..d4e03e54 -- gym/card-year/src/run/constants.rs`). The note is stale.

## 3. For the joining lane

1. **The three literals of 1.1**, if the world lane does not get leave for them. On `cc/v6-pipe` at `2b315806` only `src/run/inputs/tests.rs:205` is corrected (read).
2. **The leg at this head is red by five tests** (section 9): the four of 1.1 and `mutants::every_fragment_of_the_list_occurs_once_in_its_file_and_every_named_test_exists_and_runs` of `proof-evidence`, which failed with the same message at `453f562b` (`M-NETWORK-ROUTE`; `NOTES/out/v6/E6/logs/leg.log`). `gym/card-year/mutants/mutants.txt` names no file under `src/world` (read), so the world's edits cannot have broken that list.
3. **`PROOF-216` at version 6 is held by nothing.** @@Z216@@
4. **At this head `card-year` follows rules version 6** wherever it asks `run::inputs::is_followed` (`src/run/inputs.rs:58` to `66`, read), because `Rules::of(6)` is a `V6`. What a run of a version 6 stream does at this head I did not try: it is the pipeline's. The command line does not know the set: there is no `"standin"` in `src/proof/cli.rs` (read), so `--world standin` is refused, and my own generation of the set went through the library (10.1).
5. **The manifest test of WORLD-506** (`tests/world-params/standin.rs`, `every_command_over_a_manifest_that_says_version_6_with_the_lines_of_a_lower_one_exits_65_and_changes_no_file`) runs `card-year run`, `compare`, `report`, `check` and `check-stream`. It is green at this head (run: the leg). It stands on the reader of the manifest, so it should stay green when the pipeline follows version 6; it is the first test to look at if a command starts to read a version 6 manifest another way.

## 4. For the owner

1. **The decision of the lane** (10.5): `world::mutate` refuses, with 65, a base of version 6 in which the two legs of a request have different answer times. No line asks for it. The cost of keeping it is low and it can be loosened later; the cost of dropping it is a mutated stream in which kinds 62 to 64 mean nothing clear. It wants a yes or a no, and a line if yes.
2. **The text of a refusal changed at the versions 1 to 5** (1.1). "hold_days is a setting of rules versions 4 and 5" now reads "rules versions 4 to 6", for every setting and every version. Nothing fixes the wording and the new one is true; it is named here because the rule of the lane was that nothing of the versions before moves.

## 5. The lines and their clauses

The 74 lines WORLD-465 to 538, read clause by clause against the code at `d4e03e54`. "Tests that cite it": the first test whose `@spec` comment names the line, and how many more do. "How I know": what I read, and which of my plants (section 6) were put under the line and with what result. A line with "No plant of mine" is held by my reading of the code and by the lane's plant, which I take from the lane. No clause that I read was found to differ from the code.

