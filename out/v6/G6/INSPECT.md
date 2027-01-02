# G6 inspected: rules version 6 in the world

Inspected: `cc/v6-world` at `d4e03e54`, the lane's own commits (`git log --no-merges 453f562b..d4e03e54` over `gym/card-year/src/world/**`, `gym/card-year/tests/world-*`, and `b062c34d`, `44a6ccef`). Not inspected: the oracle's and the pipeline's commits. Work was done in a clone of my own, `~/projects/cy-scratch/tmp.9DULv1BwT5/repo` (head, unchanged) and `.../plants` (head with my plants). Nothing was committed anywhere. Scripts and logs: `inspect/`.

How I know a thing is marked: **run** (a log under `inspect/logs/` or `inspect/plants/`), **read** (a place in the tree at `d4e03e54`), **lane** (taken from the lane's pages, not checked).

**THIS PAGE IS A FIRST VERSION, WRITTEN WHILE THE PLANTS WERE STILL RUNNING. SECTIONS MARKED "PENDING" ARE NOT FILLED YET.**

## Verdict

PENDING (see the end of the file for the state).

## 1. To put right before the join

### 1.1 Three tests outside the world's files fail at the head because of the world's changes, and the lane's pages do not say so

- **Place.** `gym/card-year/tests/proof-check/version_4.rs:109` (`version_4::at_version_6_check_and_run_refuse_the_manifest_and_judge_nothing`), `gym/card-year/tests/proof-core/expiry.rs:140` (`expiry::a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists`), `gym/card-year/tests/proof-core/fees.rs:114` (`fees::a_fee_flag_at_version_1_or_2_is_refused_as_such_before_anything_exists`). A fourth, `gym/card-year/src/run/inputs/tests.rs:205` (`run::inputs::tests::a_manifest_of_another_rules_version_is_refused`), fails at this head too and is already put right on `cc/v6-pipe` (its line 205 reads "1 to 6" at `2b315806`).
- **What is wrong.** Each pins a text that the world's code now writes otherwise.
  - `Rules::of(6)` gives a `V6`, so `run::inputs::is_followed(6)` holds and the refusal of an unknown version reads "this program follows 1 to 6"; two tests expect "1 to 5".
  - `WorldParams::set` got one message for every group of settings (`not_of_this_version`, `src/world/params.rs:919`): "hold_days is a setting of rules versions 4 to 6" where it said "rules versions 4 and 5", and "late_fee_first is a setting of rules versions 3 to 6" where it said "rules versions 3, 4 and 5". This is a text that `card-year generate --hold-days 9` prints at rules version 1: the output of a command at the versions 1 to 5 has moved. No requirement line fixes the wording (WORLD-244, 344, 374, 409 and 469 ask for exit 64 and the name), so the change is allowed, but it is one, and the lane's page says "Nothing changes at versions 1 to 5".
- **How I know.** Run: the whole leg with the machine alone, `inspect/logs/leg-d4e03e54.log` (5 failed; the fifth is the pipeline's own, see 3.1). Read: the four places; `git show cc/v6-pipe:…` for each (three still have the old text at `2b315806`).
- **Smallest correction.** Three literals in test files that belong to the joining lane: "follows 1 to 6" in `proof-check/version_4.rs:109`, "rules versions 4 to 6" in `proof-core/expiry.rs:140`, "versions 3 to 6" in `proof-core/fees.rs:114`. They are not the world lane's files; the coordinator gives leave as for `b062c34d`, or the joining lane takes them. Until then the leg of the joined branch is red by three tests.

PENDING: further entries from the plants.

## 2. Smaller

### 2.1 The refusal of a version 6 base with two answer times in one request cites a line that does not ask for it

- **Place.** `src/world/mutate/targets.rs:159` to `162` (`Index::message`), test `world::mutate::tests::standin::a_version_6_base_with_an_advice_of_no_account_or_with_legs_of_two_answer_times_is_refused_with_65` (`src/world/mutate/tests/standin.rs:437`), which carries `@spec NC-GYM-CARD-WORLD-132`.
- **What is wrong.** WORLD-132 lists the causes of step 2 of `world-design.md` §8.1 (the manifest, its kind, the generator version, the rules version, length and SHA-256). The refusal here is one of step 4 ("a base whose records lack the structure that the targets and places rely on"), for which the specs file has no line of its own (WORLD-227 names step 4 only to order it against the target directory). So the behaviour is held by a test under a line that does not state it. See section 8 for the two readings.
- **Smallest correction.** A line from the lane's block (WORLD-539 on) that says what step 4 is at version 6, or the `@spec` taken off the test and the decision listed for the owner. No code change.

### 2.2 The order of the commits does not show that the tests were red before the code

- **Place.** `git log --format='%h a:%ad c:%cd'` over the lane's commits.
- **What is wrong.** The six commits `03e02639` to `7397a538` (tests and code of the generator, of the check and of the mutation kinds, three pairs) have author times within seven seconds (00:42:48 to 00:42:55) and one committer time (01:16:58). They were made from finished work in one go. That the tests were red before the code rests on the lane's logs (`logs/genred_lib.log` 18 failed, `genred_wg.log` 1, `chkred.log` 15, `mutred.log` 25, `wp-red.alone.log` 43), which I did not reproduce. What I did reproduce is that the tests can fail: section 5.
- **Smallest correction.** None in the tree. The lane's page should say it.

## 3. For the joining lane

### 3.1 The leg at the head

See section 7. Five tests fail: the four of 1.1 and `mutants::every_fragment_of_the_list_occurs_once_in_its_file_and_every_named_test_exists_and_runs` of `proof-evidence`, which failed in the same way at `453f562b` (`M-NETWORK-ROUTE`, the pipeline's, put right there in `9ed09f5d` by its page). `mutants.txt` names no file under `src/world`, so the world's edits cannot break that list (read).

### 3.2 `PROOF-216`

PENDING (plant Z216).

### 3.3 At this head `card-year run` follows rules version 6

`run::inputs::is_followed` is true for 6 as soon as `Rules::of(6)` is a `V6` (read: `src/run/inputs.rs:58`). What a run of a version 6 stream does at this head I did not try; it is the pipeline's part. The command line does not know the set: `--world standin` is not in `src/proof/cli.rs` (read).

## 4. For the owner

PENDING.

## Sections 5 to 9

PENDING.
