# Inspection A of lane `fix-manifest` (the manifest states its own hash; no stream beside a run's results)

Worktree `nanocrick-m-fix-manifest`, commit `d5e440c`. Read only; no cargo, no test run. Code was read only to see what an
implementer meets. Ids without prefix are `NC-GYM-CARD-…`.

**Counts.** 19 lines read (12 new: WORLD-321 to 331, ENGINE-RUN-187; 7 reworded). BLOCKING 7, NON-BLOCKING 13, FORKS 4.
Ids are unique, in range and in the house form; reworded lines keep their ids; no measured number in a line; no real brand.

**The main promise holds.** I hashed the 46 lines before `identity` in the example of `world-design.md` §6.1: the result is
`a2da5c64…37fb`, the value the line states and the identity `gym/card-year/README.md` prints today. With 105, 221, RUN-005/006 and
PROOF-038/216, run tag, printed identity and digests keep their values, and 213, 247 and PROOF-638 would catch a slip.

## BLOCKING

**B1. Most older refusals of the reader can be deleted and their tests stay green.**
- Lines: WORLD-097, 214 to 218, 278, 279, 313; ENGINE-RUN-036, 037, 038. Each says "refuse with exit code 65" (or `CARD-E-MANIFEST`, 65).
- Why: their tests edit manifest text (`all_refused(SLICE_MANIFEST, …)` in `tests/world-params.rs`, `edit_manifest` in
  `tests/run-start.rs`). An edited text whose `identity` line is not recomputed is refused by 322/323 with the same exit code and the same
  code name. The checks of canonical form, kind, `format`, label and `mutation` lines can vanish and nothing fails. The design wants them
  alive ("The reader therefore judges such a text as well"), for a changed line with a recomputed hash.
- Two groups stay sharp: the tests of RUN-036/038 look for the line's name in the message, and most cases of 216 are written by `to_bytes`.
- Fix: one new line, for example "If a text whose last line is the line `identity` with the SHA-256 of all bytes before it has a fault that
  WORLD-097, 214 to 218, 278, 279 or 313 names, then the manifest reader shall refuse it with exit code 65 and a message other than the one
  of WORLD-322 and 323." The test team then has to recompute the line in every such case.

**B2. WORLD-324 is circular, so the wrong order satisfies it.**
- Quoted: "If a manifest **is refused for its line `identity`** and has another fault as well, then the message … shall be the one about the
  line `identity`."
- Why: a reader that parses first and compares the hash last never refuses such a text "for its line `identity`"; the condition is false and
  the line holds. This is the half repair the design forbids ("No other line is looked at before that").
- Fix: "If a text meets the condition of WORLD-322 or WORLD-323 and also has a fault that another line of this section refuses, then …".

**B3. PROOF-666 contradicts the new order, on the very input this lane repairs.**
- Older line, unchanged: a manifest with "a `rules_version` other than 1 and 2, **also one that the manifest reader refuses for another reason
  first**" makes `run`, `compare`, `report` and `check` exit with "a message that **names the version**". `proof-design.md` §2 says the same.
- Delta, `world-design.md` §6.1: "a manifest that was changed after it was written is refused as damaged, **whatever the change**".
- Input: the byte `1` of `rules_version = 1` becomes `3` (one bit). `generate` and `check-stream` say "damaged, generate again". `run` says
  "rules_version is 3, this program follows 1 to 2" (`unread` in `src/run/inputs.rs` searches the raw text). The user looks for a newer program.
- Fix: limit 666 and the design sentence to a manifest whose line `identity` states the hash of the bytes before it. See fork F1.

**B4. WORLD-327 cannot hold for `generate` of a mutated fixture as the design orders the steps.**
- Quoted: "If the manifest reader refuses the manifest … of the directory of `card-year generate`, then the command shall … change no file
  other than a lock file."
- Why: for `--fixture hostile` the base is generated into `base/` first, and the target's manifest is read afterwards by `mutate`
  (`fixtures::make`; §8.1 puts the base at step 2 and the target at step 3). With a damaged target manifest and no `base/`, the refusal comes
  after a whole base stream was written. The design places only the check for *results* "before the base of a mutated fixture is generated".
- A test over a well-formed world passes and never sees it.
- Fix: say in §5.4 that `generate` reads the target's manifest before it makes `base/`, and name the mutated fixture in 327; or exempt `base/`.

**B5. Not every reader of a manifest is named, and the claims table says it is.**
- Quoted, new row in `proof-design.md` §13: "A manifest damaged on disk is refused by **every command** … hold the refusal of the
  commands that call its reader without a start check (`WORLD-327`)".
- 327 names `check-stream`, `mutate` and `generate`. These also read a manifest without a start check, and no line covers a damaged one:
  - `card-year report IMAGE --manifest FILE` and `card-year check IMAGE --manifest FILE` (only PROOF-666, on the version);
  - `card-year life --raw`, which never calls `start` (`proof-specs.md`, second paragraph: the lines on reading the manifest do not hold for it);
  - `base/ingress.manifest`, read by `generate` and `run` for a mutated fixture (327 says "the directory of `card-year generate`").
- `run`, `compare`, `report DIR`, `check DIR` are covered: RUN-187 with RUN-136, PROOF-533 and PROOF-540.
- Fix: add `report` and `check` with `--manifest`, and `base/`, to 327 or to a line beside it; let the row name `life --raw` as not held.

**B6. A dangling `ingress.manifest` link lets `generate` replace the stream of a finished run after all (B-084 again).**
- Quoted, 328/329: "holds a result entry and **no `ingress.manifest`**".
- Why: the delta counts a dangling link as an entry for results and is silent for the manifest. `run` counts such a link as present
  (`exists` uses `symlink_metadata`). If the guard does the same, it passes; then `world::generate` opens the link, gets "not found", takes that
  for "no manifest" (`inspect_target`, exit 66 gives `Write`) and writes a new stream beside the results.
- Fix: in 328 and 329, "no `ingress.manifest` that leads to a file, a dangling link included", and the same words in §5.4.

**B7. The condition of ENGINE-RUN-147 can no longer be met.**
- Older line, unchanged: "… whose manifest differs from the given one **only** in the line `rules_version` and the lines that rules version 2
  adds (`world-design.md` §6.1)". Two manifests that differ in any line now also differ in `identity` (321).
- Read as written, the line binds nothing, and the claims table leans on it alone for "An image of a version-1 run resumed under version 2".
- Fix: add "and in the line `identity`" to RUN-147.

## NON-BLOCKING

1. **Generator version.** `world-design.md` §3.4: `GENERATOR_VERSION` is "raised whenever the same parameters produce different bytes". The
   manifest file gets other bytes, and raising the version would change every identity. WORLD-205 fixes it at 1. Say in §3.4 that the line
   `identity` does not count.
2. **Grammar order.** §6.1: the version 1 lines "are exactly those of the example, in that order … A mutated or edited manifest **then
   continues** with the lines of §6.2". The example now ends in `identity`, so this puts the further lines after it; §6.2 says between.
   WORLD-147 and 187 say "**append** to its manifest, after `ingress_sha256`". 321 decides it; align the words.
3. **The message is weaker in the lines than in the design.** Design: "generate the stream again **into another directory**, because …
   `generate` does not replace a manifest it cannot read". 322 and 323: "says to generate the stream again". A message that omits the
   directory passes, and following it is refused.
4. **325 has no floor.** "Any single bit of a manifest that the … writer wrote": one version 1 manifest satisfies a test. Name one manifest of
   each kind and of both rules versions. Outside digits most flips were refused before, so the cases that show the repair are flips in
   `clearings_beyond_range`, `seed` and the counts.
5. **Accidents the lines cover only by inference.** No final LF, bytes or a blank line after the last line, and CRLF line ends all fall
   under 322. Two `identity` lines, the second with a right hash, pass 322 and 323 and are refused only by 097 (see B1). One line or test
   list that names these five would settle it.
6. **`code: None` has no line.** §11: `code` is `CARD-E-MANIFEST` "when the manifest reader refused, **else `None`**". 326 holds the first half.
   A `WorldError` that always carries the name passes, and `mutate` over a base of the wrong kind would then be called a damaged manifest.
7. **327 is compound:** four places times exit code, code name and unchanged files. A test of `check-stream` alone half passes it.
8. **328 and 329** do not say where the code name appears; 327 does. PROOF-485 covers `run` only.
9. **`run` still generates beside results.** With `egress.bin`, `digest.txt` or `images/` and neither manifest, savepoint nor `epoch` line,
   PROOF-046 has `run` write a new stream there. The delta's reason ("a new stream beside them would make them look like its own") applies to
   it too. If intended, say so in §5.4; `proof-design.md` §2.2 still says "`run`, **like `generate`**, generates the world its flags name". An
   implementer who puts the check into the shared `materialize` changes `run` and breaks PROOF-046 unseen.
10. **The identity `generate` and `mutate` print** has no requirement line; PROOF-038 speaks of `run` only.
11. **`rules-design.md`, Decisions, "Where a run says its version":** "Another line would change the manifest, and with it the `RUN_TAG`". True of every line but `identity`.
12. **§8.1 step 2** still says the base's manifest "does not parse"; the table in §5.4 was changed to "refused by the reader".
13. **Fresh-author test.** The Decisions rows "`format` of a manifest with the checksum" and "A manifest without the checksum" compare with a
    manifest that lacks the line, which a cold reader has never met. Acceptable as rejected alternatives; otherwise the text is clean.

**"Only when the manifest is missing"** is said without ambiguity by §5.4 ("With a manifest in the directory the table decides alone"), 328, 329
and 331, except for the link of B6. The list of names above 328 equals the one `run --fresh` removes in the code (11 names).

## FORKS

- **F1 (B3).** Damaged manifest whose `rules_version` reads 3. (a) Every command calls it damaged. (b) `run`, `compare`, `report`, `check` name
  the version. Input: one flipped bit in `rules_version = 1`.
- **F2. `mutate` with a bad base and a target that holds results without a manifest.** (a) §5.4: the check "stands before the table above", in
  the command, so the target decides: 65, `CARD-E-STREAM-LOST`. (b) "Order of refusals" and WORLD-227: the base comes first: 66 for a missing
  one. The order list does not mention the new check. Input: `mutate --from missing --dir D`, with `D/sp.a` and no manifest.
- **F3 (B6).** `ingress.manifest` is a dangling link beside `sp.a`. (a) It is absent: refused, `CARD-E-STREAM-LOST`. (b) It is present: the table
  decides, and the stream is written.
- **F4 (B4).** `generate --fixture hostile`, damaged target manifest, no `base/`. (a) Refused with nothing written. (b) `base/` is made first.

## Where I looked hardest, and what I did not check

- Hardest: every value taken from the manifest (`Manifest::identity`, `run_tag`, `digest::summary`, which hashes the whole file today and must
  change under PROOF-038); the name of the default directory (parameter lines) and of `kill-at-…` (the plans), neither touched by the delta;
  every call of `Manifest::read` and `parse`; every line that quotes the manifest's text.
- `RESULTS.md` prints no identity. Manifests from `mutate`, `manifest_for_edited` and the copies of a kill run get the line through the one
  writer (321); no suite writes manifest text of its own.
- Tests that hash the whole manifest file and must change: `tests/run-start.rs` (`dead_letters_and_payment_bytes`), `tests/proof-core/inputs.rs`
  (`tag_of`), `tests/proof-core/pipeline.rs`, `tests/world-params.rs`, `tests/world-params/pay.rs`.
- Not checked: the identities of `payments`, `golden` and `hostile` were not recomputed (that needs a run); the code of `measure` and of the
  attack suites was only searched for manifest reads, not read.
