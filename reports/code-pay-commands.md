Lines in scope 58: as written 57 / differs 1 (PROOF-666) / not found 0. BLOCKING 1, NON-BLOCKING 2, FORK 1. Shown 4, suspected 0.

Part `pay-commands`, commit `adcf4b2`, debug build in `scratch/code-pay-commands` (no release build). "As written" means I read the code
for the line and, where the sections below say so, also ran it; it does not mean every line was attacked.

## BLOCKING

### B1. `compare` removes a directory before it refuses an unknown rules version (PROOF-666) - shown
- Where: `gym/card-year/src/proof/compare_cmd.rs:34`. `compare_run` calls `remove_scratch(<dir>/compare.tmp)` and only on the next line
  `check_inputs`. The file is of lane `proof-compare`; the line is in this part's scope.
- Line: with a rules version other than 1 and 2 the command shall exit 65 "before it ... changes a file other than a lock file".
- Shown by `scratch-runs/compare-unknown-version.sh <binary>`: a finished `short` directory, manifest relabelled `rules_version = 3`,
  a `compare.tmp/f` in it. Output: `CARD-E-MANIFEST ... rules_version is 3`, `rc=65`, `BROKEN: compare.tmp was removed`.
- From the order of the two lines, every other refusal of `check_inputs` (ingress of another hash, missing file) removes it too; not run.
- Harm: small. What is lost is the scratch that a killed `compare` left, which the next `compare` may remove anyway (design §2.1).
  It is BLOCKING because it contradicts the line, not because of the damage.
- The tests of PROOF-666 (`tests/proof-core/versions.rs:294`) use a directory without a `compare.tmp`, so they cannot see it.
- Smallest fix: move `remove_scratch` below `check_inputs`; give the test's directory a `compare.tmp/`.

## NON-BLOCKING

### N1. The tests of PROOF-618, 635 and 636 do not run by default - shown
- `tests/proof-matrix/payments.rs:160` and `:609` are `#[ignore = "needs lane world-mutate"]`, and that lane is in this commit. They are the
  only tests of the floor of `hostile-payments` (635, 636) and the only ones that run a matrix case over it (618; its list of streams is
  tested). Both pass with `--include-ignored` (28 of 28). If the mutation tool stops producing an overtaken payment, `cargo test` stays green.
- Fix: remove the two marks.

### N2. A third ignored test fails when it is run - shown
- `tests/proof-core/versions.rs:504` (PROOF-407, not a line of this part), `#[ignore = "needs the lane of the engine attacks"]`:
  `cargo test -p nc-gym-card --test proof-core the_breaks -- --ignored` gives 0 passed, 1 failed. I did not look into which of its two
  assertions fails. Settle it or say in the mark what is still missing.

## FORK

### F1. PROOF-666 and a manifest the reader cannot parse - behaviour shown
- A version-2 manifest whose `rules_version` is changed to 0, 3 or 4294967295 still has the payment lines, and the reader refuses those at any
  version but 2 (WORLD-278). In a run directory, `run`, `compare`, `report` and `check` wrap that as `CARD-E-MANIFEST`. Beside an image,
  `report|check IMAGE --manifest FILE` pass on the reader's own error: exit 65, nothing printed or changed, but **no code name**, and the message
  speaks of `payer_classes` and not of the version.
- Reading 1: the line holds for any file whose `rules_version` line is neither 1 nor 2. Then `report_cmd.rs:49` and the same call in
  `check_cmd.rs` differ from it.
- Reading 2: it holds for manifests the reader accepts (world design §6.1: version 3 "and the lines of version 1"). Then all is as written.
- The code took reading 2 beside an image. The tests relabel a version-1 manifest only.
- If reading 1: map the error of `Manifest::read` to `CARD-E-MANIFEST` there, as `check_inputs` does.

## What I tried and what held

**Where R comes from (check B).** One path: manifest -> `run_constants` -> operators, `Settlement`, checker constants, `predict::model` (oracle),
digest text, `report`. No global, no environment variable; `life` takes no version argument. The flag reaches only `generate`, `default_dir` and
`check_choice`. Run:
- Images of a version-1 run under a hand-made canonical version-2 manifest of the same `ingress.bin`, `epochs.tsv` kept: `run`, `compare`,
  `check`, `report`, and `report|check IMAGE --manifest` all refuse with 65 `CARD-E-IMAGE-FOREIGN`, by the run tag (the tag is a hash of the
  manifest text, `rules_version` included). The reverse (version-2 images, version-1 manifest) is refused by `run` the same way. `export` has no
  manifest to judge by and exports; no line asks otherwise. After `--fresh` the same stream runs under version 2, with another digest.
- `run --dir <payments>` with `--rules-version 1`, with `--world payments --rules-version 1`, with `--rules-version 2` alone (names `slice`) and
  with `--fixture short`: 65 `CARD-E-STREAM-DIFFERS`. Without a flag, with `--fixture payments` and with `--world payments --rules-version 2`:
  resumes, `rules 2`.
- A kill run over `payments` (`--kill-seed 7 --kills 6`): exit 0, the digest of the plain run.

**Order of the checks.** Version 3 with one ingress byte changed, and with the ingress cut to 100 bytes: `CARD-E-MANIFEST` both times. Ingress
missing: 66. Partition 9 as well: 64. This is the order of RUN-045.
Version-1 manifest relabelled 0, 3 and 4294967295: `run` (plain, `--rules-version 2`, `--fresh`, `--kill-seed`), `compare`, `report`, `check`
exit 65 with the code name, empty stdout, all files but the locks unchanged (that directory held no `compare.tmp`). `generate` 64, `mutate` 65.

**Flags.** 0, 3, `two`, `01`, empty, no value, twice (equal or not), beside `--fixture`, `--rules-version=2`: 64, no directory made. A payment
setting on `slice`, with `--rules-version 1`, and with `--world payments --rules-version 1` in two orders: 64, no directory. Two orders of
`--rules-version 2 --payment-stop-max 1` name one directory. `--world payments --rules-version 1` is accepted and makes a version-1 stream in
`payments-c6b6bb57884283fe`; version 2 is `payments-4fd2a2c9e3f1518b`. `slice` is `slice-4487ca82fbc8fe73`, at version 2
`slice-df4288c514488068`.

**The text at R = 2, recomputed.** From the 78 lines of `report statements`: payments 1,558,472, minimums 195,690, 27 marks. From the LEDGER slots of
`export.bin`, read by a script of mine: `cycle_payments` 1,428,388, window 0, 9 marks. Sums: 2,986,860 credited, 0 waiting, 195,690 due,
36 missed, as `run` prints. The amounts of all PAYMENT records of the ingress also sum to 2,986,860.

**Digest.** The code hashes the 29 bytes, then length and bytes of egress, dead letters and export; the version enters only through those bytes.
The kill run and the plain run agree.

**Coverage floor, counted by a second reader** (`scratch-runs/floor.py`, over the 67 kept images and the ingress). Due tests with a minimum above
0: 62; exactly met 4, met in part 12, nothing 24, more than the minimum 22. In all 62 the ledger's mark equals "credits below minimum", so the
floor's way of reading a due test from the next barrier is sound here. Percentage minimums 9. **Whole balance below 2,500: 1** (823 of 823); the
author's figure is right, and a change of seed or parameters can lose it, which the test would report. Payments credited by the step that closes
a due day 9, by the next 9; by a cut 6, by the next 3; second payments in one window 14; credit balances at barriers 15; marks 27 and 9.
I found nothing the reader counts wrongly on this fixture. It takes every PAYMENT as credited, which is safe only because it is applied to
the well-formed stream; `hostile-payments` has a reader of its own that asks the oracle.

**Version 1 (check A).** The four committed texts and the goldens pass. They do not see `run --check-invariants`, whose text at version 1 now has
the line `skipped V18 (evaluated at 8)` on `short`; PROOF-702 and design §4 ask for it, so I do not count it as a finding.

**Tests run.** `proof-core` 143 passed, `proof-matrix` 74, `run-assemble` 25, `run-start` 89; none failed, 4 ignored (N1, N2 and a helper process).

## Not checked
Release build, so debug against release is by reading only (the new sums in `digest.rs` wrap explicitly). `scan.rs` beyond its diff. The scales
`release` and `long` of the suites. Whether the committed texts really come from the revision in `texts-from.txt`. The lib unit tests. The world
leaf's tests behind PROOF-667 (only the test of that line ran). `attack matrix --write-golden` was read, not run.
