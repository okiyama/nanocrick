# Inspection: failing tests of payments lane `proof-core` (commit 7feb9a1 against 29dc0dd)

**Counts.** 23 requirement lines in scope: 22 cited by a test, 1 (PROOF-642) without one, moved to lane
proof-measure by your ruling. One run of `cargo test -p nc-gym-card --test proof-core`: 143 tests, 123 passed,
12 failed, 8 ignored, no compile error in this target. That equals the author's report.
**BLOCKING 0. NON-BLOCKING 9. New forks 0.**

## Blocking
None.

## Non-blocking (most useful first)

1. **PROOF-654/648: a payment flag over a version-2 set that `--rules-version 1` lowers.** Every line in
   `a_payment_flag_at_version_1_is_refused_as_such_before_anything_exists` starts from `slice`, which is version 1
   already. An implementation that applies version 2 before the parameters but version 1 *after* them passes every
   test, the ignored ones included, and silently drops the flag in
   `generate --world payments --payment-stop-max 3 --rules-version 1`. The lines ask for 64.
   Fix: add that line, in both flag orders, to an ignored test that waits for `world-params`.
2. **`generate_and_run_make_a_stream_of_the_version_asked_for_or_else_of_the_set` names too few lanes.** Its two
   `run` rows at version 2 require exit 0, so they also need `ops`, `settle` and `run`. Un-ignored when the three
   named lanes land, it would fail for a reason that is not this lane's. Fix: name them, or split off the `run` rows.
3. **PROOF-584, "`past_due` 1".** The images hold only 0 and 1 in LEDGER byte 56, so an implementation that counts
   `!= 0` passes. (For the statement mark, flags 2 and 3 are tried.)
   Fix: `(6, 56, &[2])` in `the_payment_counts_of_version_2_...`; the expected `missed` stays 2.
4. **PROOF-048/646, wording.** `a_rules_version_that_differs_from_the_manifest_is_another_stream` fails today only on
   `message.contains("rules version")`. Exit 65 and `CARD-E-STREAM-DIFFERS` are already right, since the version is
   part of `WorldParams`. No line asks for these words. Acceptable as a demand for a useful message, but it is the
   author's addition. The same holds for "version" in the message of PROOF-654 (WORLD-244 asks for the
   setting's name alone) and for the exact text `slice|year|payments` in the usage text.
5. **PROOF-646, version-2 directory with `--rules-version 1`** is tested through `check_choice` on handmade
   manifests, not through the binary. The binary is tried only on version-1 directories. A row on the directory of
   the ignored `a_finished_run_of_version_2_...` would close it cheaply, as would a plain `run --dir {}` there (PROOF-047
   at version 2, also only through `check_choice`).
6. **Payment flags given twice or without a value** (`--payer-classes full:1 --payer-classes full:1`,
   `--payment-stop-max`) are not tried. The seven flags cannot come from `WorldParams::slice().lines()`, where the
   other parameter flags come from, so a separate branch could miss the "given twice" check. Add two rows.
7. **PROOF-667 test is stricter and more fragile than its line.** (a) It wants `scale_release` in the function's
   name, while the cargo filter matches the module path too. (b) From an annotation on something that is not a
   function (a `const`, a type) it reads on to the next `fn `, possibly past a later `#[test]`, and then blames that
   test. Neither happens today. It finds exactly WORLD-307 and WORLD-308, the two lines that say "scale `release`".
8. **PROOF-585 at version 2** has its end-to-end test only among the ignored ones (six lanes). Until then the
   known-answer test of `digest()` covers it, because the function takes no version.
9. **Small.** `copy`, `tsv` and `state_lines` in `pipeline.rs` were made `pub` and `versions.rs` uses none of them.
   The `FORK:` comment above `the_payment_counts_...` is settled by your ruling and can become a statement of it.

## Your questions

**Version 1 keeps every byte.**

| Text | Test that types or commits the version-1 text | Today | What makes it fail |
|---|---|---|---|
| `run`, whole text | `files::the_text_of_a_run_has_the_lines_of_the_design...` (581); `stdout.txt` in proof-matrix | passes; proof-matrix not run | any extra line |
| lines `responses` to `world` | `versions::the_counts_of_version_1_have_no_payment_lines_...` against the typed `LINES` | passes | `payments` filled in at R = 1: payment bytes are set in the image |
| `report statements` | `versions::a_statement_of_version_1_says_nothing_...` (578), three typed lines; `statements.txt` | passes; proof-matrix not run | columns or mark at R = 1: slots 9, 10 and 11 hold payment bytes |
| default directory | `args::the_default_directory_name_...`, `versions::run_without_a_directory_...` (004, 655) | pass | another hash text; a second directory; a default of version 2 |
| digest | `files::the_digest_of_three_byte_strings_is_the_known_one` (036) | passes | anything added to the hash |

So 578, 581 and 655 pass today as true guards, and each can fail. I did not run proof-matrix (not this lane's
target). By reading, the source diff leaves `render`, `statements` and `digest` unchanged for version 1.

**Digest.** A known answer exists, and I recomputed two of its four values. The ignored end-to-end test builds
the hash from the files with its own code and pins the 29-byte first line.

**Flags.**
- `--rules-version`: 0, 3, 12, a word, empty, `01`, `+1`, `-1`, a list, 2^32 + 1, no value and twice are all tried,
  for both commands. The tests exclude the "unexpected flag" refusal, so today's 64 does not pass by accident.
- A payment flag without version 2: all seven, both commands, four forms, and nothing left on disk.
- Order: `--rules-version 1` with `--world year` is not ignored (fails today, rightly); `--rules-version 2` with each payment flag is ignored.
- `--world payments` gives 2, and with `--rules-version 1` gives 1 (ignored). `--world year` with `--rules-version 1`
  gives 1 (not ignored). `--world year` alone is held to `WorldParams::year()` by the existing args test.
- Version of the fixture `payments` (576): not here, but lane proof-fixtures asserts it (`proof-matrix/payments.rs`).

**Unknown version (666).** `run` (plain, `--fresh`, kill run, with a fixture, with the flag), `compare`, the three reports
and `check` on a directory with version 3; reports and `check` on a manifest file with 0 and 3, beside a good, a
missing and a broken image. Each requires 65, `CARD-E-MANIFEST`, empty stdout and an unchanged tree. The first four
`run` rows already pass; the test stops at `--rules-version 1`, so I cannot say which later rows pass today.

**Run text (581 to 584).** The expected values are typed in the test. None comes from the oracle or the code under test.
The version-2 text test takes its version-1 part from `example().render()`, which the neighbouring test types in full.

**The ruling on 584.** Slot 12 is not cut and has flags 1, a minimum and payments. The other reading gives `missed` 3
instead of 2 and fails, as would adding its `due` or `credited`.

**Existing tests touched (check 9).** `files.rs::example()` has two new fields, `rules_version: 1` and `payments: None`,
which the new struct fields force; no expected text changed. Two tests got `@spec` ids only. The rest is
visibility (`pub`). Nothing weakened, re-pinned, ignored or deleted.

**Both sides of the switch (check 10).** 004, 575, 579/580 (by 578), 582 to 584 (by 581), 585 (by 036), 646 and 654 have
both. The version-2 side of 004, 575, 646, 648 and 654 (flags accepted) is ignored for `world-params`.

## The 8 ignored tests, read as if they ran
- Default directory name, payment settings, counts: right as written (point 3 aside).
- `generate_and_run_...`: right, reason incomplete (point 2).
- `run_with_rules_version_2_refuses_...`: right.
- `a_finished_run_of_version_2_...`: offsets 32 (six bytes), 48, 56 of LEDGER and 40, 41, 44, 48 of STATEMENT agree with
  rules-design §4.4 and §4.5. It demands credited, due and marks above 0, so it cannot pass on an empty stream.
- 407: right; waits for the lane that adds the entry to `ENGINE_BREAKS`. 667: point 7.
- The author's "2 on `todo!()`, 6 on assertions" was not checked by running, as your dispatch forbids it. Reading agrees for
  the two that call `set_rules_version(2)` directly.

## The 12 failures
All on assertions. Eight fail because `--rules-version`, the payment flags or the usage words do not exist yet. Two
fail on the missing texts (run, statements), one because a missing image is judged before the version (66 instead of
65), and one, `a_rules_version_that_differs_...`, on wording alone (point 4).

## Recomputed and found right
- `slice-4487ca82fbc8fe73`, `slice-df4288c514488068`, `hostile-920d84489ce958f6`, `hostile-59a2acec1ce1cabc`: SHA-256
  over the lines of world-design §6.1 in the order of proof-design §2 (version line before the mutation lines).
- Digest known answers for three empty strings and for `egress`, `dlq`, `export`.
- Days 21,190, 21,198, 21,223 and 21,229 as dates; 0 as 1970-01-01.
- Credited 5,000,004,210; waiting 281,474,976,710,659 (the payment number in bytes 38 and 39 excluded); due
  8,589,934,590; missed 2. Slot ids 4 to 6 LEDGER and 7 to 12 STATEMENT for A = 3, C = 2. Labels padded to 11.

## Not checked
proof-matrix and all other targets (whether they compile with the new struct fields: a search finds no other literal of
`Summary` or `StateCounts`); the ignored tests by running; PROOF-642: a search of lane proof-measure's worktree finds no
citation of it yet, so somebody has to follow that up.
