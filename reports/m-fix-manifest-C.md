Lines 31 (WORLD-321 to 339, RUN-187, PROOF-666, 10 reworded): 28 as written, 3 differ at an edge (328, 329, 335), 0 not found. BLOCKING 0, NON-BLOCKING 4, FORK 1. Shown 4, suspected 0.

# Inspection C of lane `fix-manifest`, commit `aa218d4` (code and tests)

RUN-188 to 192 do not exist; only RUN-187 was written. My tests are the `insp_…` functions at the end of
`scratch/code-fix-manifest/gym/card-year/tests/proof-core/manifests.rs`.
Command: `cargo test -p nc-gym-card --test proof-core manifests -- --nocapture`.

## BLOCKING

None.

## FORK

**F1. WORLD-335, a target whose only difference is `base_ingress_sha256`** (`src/proof/fixtures.rs`, `make`). Shown.
- Input: a `hostile-short` directory without `base/`, `base_ingress_sha256` set to zeros and `identity` recomputed.
  `generate --fixture hostile-short` exits 64 ("already holds another stream"), but has written `base/` by then.
- Reading (a), the line: the table of §5.4 refuses this manifest, so nothing may be written. The code breaks this.
- Reading (b), design §5.4: only parameters, versions and request are compared first, since the base's hash "follows
  from these". The code took this one.
- Reach: a hand-made manifest with a recomputed hash, or a generator changed without raising its version. No stream
  is replaced. Smallest fix: name the exception in 335.

## NON-BLOCKING

**N1. WORLD-328 and 329, links that lead to no file but do not dangle** (`src/proof/generate_cmd.rs`,
`result_without_manifest`). Shown for `generate`; `mutate` calls the same function.
- With `sp.a` in the directory and `ingress.manifest` a link to itself, to a path below a file, or to a directory,
  `generate` exits 74 and names no code. The lines ask for 65 and `CARD-E-STREAM-LOST` whenever no manifest
  "leads to a file".
- Read strictly this contradicts the lines. I do not call it blocking because the command still refuses and writes
  nothing. Smallest fix: limit the lines to a missing manifest and a dangling link.

**N2. The test of WORLD-331 cannot see a rewrite.** Shown by a plant.
- `generate` was made to write both files again with the same bytes. All 158 tests of `proof-core` passed, because
  `tree` compares contents only. A crash during such a rewrite would tear a finished stream.
- The code itself is right (`inspect_target` returns `Done`). Fix: compare inode and modification time as well.

**N3. No test keeps the new check out of `run`.** Shown by the same plant.
- The check for results was moved into `materialize`, which `run` shares. `run` then refuses a directory that holds
  only `egress.bin` or `digest.txt`, against PROOF-046, and the same 158 tests passed.
- Fix: one case of `run` over a directory with `egress.bin` and no manifest.

**N4. Markers.** The new and reworded lines still read `[ ]` although code and tests are in the branch.

## The seven blocking findings of inspection A

All closed, by reading code and tests:
- B1: WORLD-339; the older tests recompute `identity` and require a message other than the damage one.
- B2: 324 is reworded; its test compares the exact message for five other faults.
- B3: PROOF-666 is limited to a manifest that states its hash; `unread` looks for a version only in such a text.
- B4: 335, with `make` judging the target before `base/` (but for F1).
- B5: 336, 337, and the claims row names `life --raw` as not held.
- B6: 328 and 329 count a dangling link as none; tested with `generate` and `mutate`.
- B7: RUN-147 names the line `identity`.

## What I looked at hardest

- **Readers.** Every `Manifest::read` and `Manifest::parse` in `src/` goes through `stated_lines` first, those of
  `life --raw` and `timed-life` included. I found no other reader.
- **Identities.** The values for `golden`, `slice` and `payments` equal those already committed on `cc/card-year`
  (golden output, README, `tests/world-gen.rs`). The diff changes no golden file. The other fixtures have no committed
  identity to compare with; the lines that are hashed are written as before.
- **Legitimate manifests.** All 54 fixture names were made, found again by a second `make` with no byte changed, and
  read by `check-stream`. None was refused by the reader.
- **Crash between stream and manifest.** By reading: no result exists yet, so `generate` and `run` both write again.
  A leftover `base/` does not count as a result.
- **Old tests.** None weakened. "No final line feed" moved from the grammar test to that of WORLD-322.

## Not checked

The `year` world; a real kill between the two renames; `mutate` with the links of N1; suites other than `proof-core`;
the wrong implementations that the tests in `world-params` and `run-start` let through (read, not planted).
