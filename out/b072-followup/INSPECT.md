DO NOT MERGE

Inspection of `cc/b072-followup` at `9889cea3`, 29 December 2026. The code, the floors, the merge and the loss model hold.
What blocks is text: three documents place the remaining loss in one commit, and a break entry says a test watches for more.
Correcting the sentences is enough to lift the verdict; no engine or judge change is needed.

## Blocking

**B1. The loss of the third way is not confined to the third commit.** My probe (it calls neither `run_unsynced` nor its judge)
cut the second run of `failed-directory-sync` after every one of its 132 calls, not only up to the end of the third commit.
Both images are lost, and the restart refuses with `NC-E-SAVEPOINT-INVALID`, after calls **73, 74, 109 and 110**: first
`sync_data` and header write of the third commit, and the same two of the **fifth**. `sp.b` never gets a name on the disk in
that run, so by the same mechanism every second commit from the third on, for as long as the run lasts, overwrites the only named image. (Seen: commits 3 and 5 of
6. Beyond that: reasoning from the protocol.) These sentences say or imply otherwise:

- `gym/card-year/BREAKS.md`, B-072, *What happened*: "After a failed directory sync it follows a cut during the third commit,
  between its first `sync_data` and its closing one".
- `gym/card-year/README.md` line 142: "and the power fails during that run's third commit".
- `docs/intent/gym/card-year/proof/proof-design.md` line 1336 (13.2): "both images can be lost during the third commit".

A reader takes a window of one commit per restart from this; it is about half of all later commits. Suggested: "during its
third commit, or any second one after it". Section 6.6 and PROOF-1154 are true as scoped (cuts end with the third commit), but
6.6 should say that the loss recurs after the range it looks at.

**B2. `BREAKS.md`, B-072, *Guard***: the card-year test "also holds the third way as it is and turns red when it loses more, or
nothing". It does not see anything after the third commit. It is green today although the way loses at four calls, and it
stayed green under plant E09, which drops closing syncs from epoch 7 on (fourth commit of this way, third of the other two).
Either say "more within the first three commits", or let the cuts run to the end of the second run and require the
recurring calls (the better repair; the whole probe over all three ways took 24 s in a debug build).

## Other findings, by weight

1. **A subset of the accepted loss would pass a weakened judge, and no test notices** (plant J11, a plant the author's page
   itself proposes). The code is right (`lost == accepted`), but no subject makes one of the two cuts keep a valid image. The restart
   subjects cannot: a restart that succeeds without an image lands in `others`. PROOF-1154 says "exactly".
2. **The number of cuts is held only by `restarts.len() > 40`** (plant J02: only the last 45 cuts, all green). The cuts lost there
   precede the first commit. Requiring one restart per call up to the third commit's end would pin it.
3. `survives-the-cut` asks for *a* valid image, not for the last completed commit. An engine that skips the directory sync of a
   replacement (E03) passes `failed-sync` and `kill`. It is caught by the third case and by `power_cut.rs` (5 tests red), and
   the design claims no more than a valid image. No change needed; know it when reading "survives".
4. PROOF-1118, 1119 and 1154 are marked `[ ]` though each has code and tests that name it. All of that section is `[ ]` on the
   line already, so the branch claims too little, not too much. For the lane that closes the section.
5. `decisions/first-commit-after-restore.md`, *Limits*, has the same gap as B1 ("The third overwrites the only image with a
   name"). It is engine text from the merge and is to be corrected anyway: do both at once.
6. The title of B-072 still names a kill and a failed sync as ways to the loss. It is the historic title; Status corrects it.

## The questions of the brief

**Do the first two cases prove something?** Yes. The design (6.6, table *must be able to fail*) names for `survives-the-cut`: a
first commit in place, a rename before the content is synced, a missing closing sync, an older image resumed, a refusing
restart, wrong outputs. Tests: `a_second_run_that_overwrites_the_older_image_in_place_turns_every_case_red`,
`a_second_run_that_leaves_out_a_sync_of_an_image_turns_the_cases_of_survival_red`, and those for refusal, outputs, older image.
With the real engine put back to a first commit in place (E01) both cases fail at `{35, 36}`, and the third at
`{38, 39, 73, 74}`.

**Third case.** Within three commits: exactly 73 and 74, confirmed by the probe; none in the first commit. Red when the loss
moves or grows inside that range (E01, E02) and when it vanishes (E07, J20). Not beyond it: B1, B2.

**Loss model.** `git diff 40f5ece7 9889cea3 -- gym/card-year/src/proof/errors/files.rs` is empty. Loosening `sync_dir` (J20) turns
nine tests red, B-095's among them.

**Pins.** The diff of fixtures, `world-gen`, `world-mutate`, `world-params`, `proof-matrix` is empty: no digest moved.

**Engine.** `git diff 280f8f03 9889cea3 -- crates conformance` is empty.

**Merge.** `--remerge-diff` shows one file, `proof-design.md`, two places: only conflict markers removed, rows and paragraph of
both sides kept. Fine.

**Floors.** No floor was lowered without a reason. I ran the suites with the binary of `0a9ee75` (its engine and card-year code are
those of the line) and of `9889cea3`; every old and new count in the comments of `scale.rs` that I ran came out as written.

| Suite | Seen, old to new | Reason checked |
|---|---|---|
| `errors` | `fast` 2582 to 2576 | A replacement offers 28 pairs of call and fault, the rewrite in place 31; one such commit in each stream at `fast` (2 x 3 = 6), and at `release` 4 x 3 x 2 = 24, which is 10056 to 10032 (from the author's log). `long` = 4 x `release`, computed and said so |
| `barriers` | 415 to 395; 2749 to 2709 | Two calls fewer and one write fewer with its three tears: 5 for each attacked commit above epoch 2, 4 of them at `fast` |
| `sim` | 319 the same; 1465 to 1461; `long` 5019 now | Fewer calls to interrupt; counts only |
| `power` | 4060 to 4040; 8120 to 8080; `long` 53328 now | The same |
| `kills` | 153, 66 to 151, 64; 1862, 1014 to 1848, 1026 | Seeded kills land elsewhere; one floor went up. `long` keeps 4361 and 2178, which are half of the sums in the comment; honest, and higher than needed if anything |

`survives-the-cut` 2 and `loses-both-images` 1 are whole numbers and add up to the former 3.

**BREAKS commands.** All three, run at `0a9ee75`, print `shows B-072 of BREAKS.md`; at `9889cea3` they print what the entry says.
The guard tests it names exist. `27c2523` contains the engine change.

**README.** The third image, `NC-E-IO` and exit 74, and "no row is a run of the engine here" agree with state LLD 5 and
`RESULTS.md`.

## Plants (scratch clone only)

Run: `proof-errors` filtered to `unsynced::`, `starts::`, the suite and report tests, then the three `--case` commands. "Tests"
means a test turned red. A judge plant is expected to leave the commands green on a sound engine.

| Plant in the judge or model | Tests | Plant in the engine | Tests | Commands red |
|---|---|---|---|---|
| J01 a loss counts as right in the survival cases | red | E01 first commit after a restart in place | red | all three |
| J02 only the last 45 cuts | **green** | E02 temporary file not synced before the rename | red | all three |
| J03 cuts from the end of the first commit | red | E02b the same, replacement only | red | all three |
| J04 cuts to the end of the second commit | red | E03 no directory sync after a replacement | red | third |
| J05 every second cut | red | E04 target removed before the rename | red | all three |
| J06 cuts between rename and directory sync skipped | red | E05 no closing sync in place | red | first two |
| J07 outputs not compared | red | E06 sync after the rename | red | third |
| J08 a right restart needs no image | red | E07 restored image unknown too | red | third |
| J09 unexpected outcomes ignored | red | E08 replaces the newest image | red | third |
| J10 a loss passes as nothing lost | red | E09 no closing sync from epoch 7 on | red, but not the test of the three cases | **none** |
| J11 third accepts a subset | **green** | E10 no sync before the header | red | third |
| J12 third accepts a superset | red | | | |
| J13 losing commit is the first | red | | | |
| J14 resumed epoch not checked | red | | | |
| J15 no power cut | red | | | |
| J16, J17 the first run leaves a durable header | red | | | |
| J18 any error code counts as the loss | red | | | |
| J19 a loss does not look at the image | **green**, no subject tells it apart | | | |
| J20 a later directory sync covers a failed one | red | | | |

17 of 20 judge and model plants caught, 10 of 11 engine plants caught by the B-072 cases. E09 turns other `proof-errors` tests red and six
of `power_cut.rs`.

## What I ran

In a shared clone under the scratch directory, under the machine lock, no suspend in the kernel log: `proof-errors` whole (71
passed, 0 failed, 2 ignored); the three cases at both revisions; `errors`, `barriers`, `sim`, `power`, `kills` at `fast` at both;
the last four at `release` at both; `sim` and `power` at `long` at the head; the probe; the plants; `power_cut` over the head,
E03, E07 and E09.

## Not verified

- The whole card-year leg: read in the author's log only (sums to 2,483 / 0 / 17, no failure).
- `attack errors --scale release` or `long`: the author's log for the first, nobody for the second. `kills --scale long`.
- `external`, `matrix`, `invariants`, `oracle`, `determinism`, `engine`, `mutants` over this engine.
- The assumption about file systems and later directory syncs: no real device, no real power loss.
- The engine change itself (inspected elsewhere), beyond reading its diff.
