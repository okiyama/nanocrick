MERGE

Closure check of `cc/b072-followup` at `e0d342b2` (author's head `6c4f36f7` plus the merge of the line), 29 December 2026.
B1 and B2 are closed, every plant is caught, and I found no false sentence about the loss.

## 1. B1, the texts: closed

`BREAKS.md`, `README.md`, `proof-design.md` 6.6 and 13.2 and PROOF-1160 all say: third commit, then every second one after it.
`BREAKS.md` keeps apart what the case sees (third and fifth of six), what one run by hand saw (30 commits, 524 calls, up to the
twenty-ninth) and what follows from the root cause. The author's log and probe source agree with those numbers; my own earlier
probe saw commits 3 and 5. I did not rerun the run of 30 commits.

## 2. B2, the range: closed

Run at `e0d342b2` in my scratch clone, `unsynced::` tests and the three `--case` commands. Without a plant: 14 passed, all three
commands exit 0.

| Plant | Tests | Commands |
|---|---|---|
| E09 no closing sync from epoch 7 on | red (7) | all three red |
| J11 the third case accepts a subset | red (1) | green, as expected of a judge plant |
| J02 only the last 45 cuts | red (5) | third red |
| K1, new: cuts end with the fifth commit | red (3) | green, as expected |
| K2, new: only the first two losing calls are compared | red (1) | green, as expected |
| K3, new: engine, one closing sync missing, of the last commit but one | red (7) | all three red |
| K4, new: engine, replaces images again from epoch 7 on, so loses less | red (4) | third red |

(My J02 differs from the author's in which cuts it keeps; both are red.) The guard sentence in `BREAKS.md` is now true, and it
states its bounds: one stream, six commits. PROOF-1161 has code and two tests, one with a shorter stream, one that stops early.

## 3. The decision document: true

`97be57c6` is on `main`, and `docs/intent/core` is the same in the branch. *Limits* agrees with the engine's code and with both
probes. The card-year sentence under *Consequences* describes what the cases require.

## 4. The other findings of INSPECT.md

1. Subset: closed (J11). 2. Number of cuts: closed, exact count now. 3. `survives` asks for any epoch: 6.6 now says "of whichever
epoch". 4. Markers `[ ]` on 1118, 1119, 1160 (1161 too): unchanged, understated, for the lane that closes that section.
5. Decision document: closed. 6. Title of B-072: unchanged, historic, corrected by Status.

## 5. The merge `e0d342b2`

`--remerge-diff` is empty. Requirement ids are unique across the card year, every PROOF id cited in its Rust files is defined,
and 1154 now means the order of refusals everywhere. Break ids are unique (103). Every entry with status `open` or `mitigated`
is in the README's list, and none listed there is fixed. B-023 and B-068 are "not reproduced" and unlisted, which fits the list's
heading. I found no contradiction between the other lane's text on images, exports and links and the replaced image. `crates` and
`conformance` equal `280f8f03`; `files.rs` and `scale.rs` are unchanged since my first inspection. `proof-matrix.rs` changed in
the other lane by one expected line of `check`; no digest moved.

## For later

- **The loss can outlive the run.** The texts say "for as long as the run lasts". That is true and not the whole of it: when the
  second run stops after an even number of commits, the newest image is the one without a name. A third run, with no new
  failure, then loses both images in its own third commit. Seen with a probe: second run stopped after its second commit, third
  run loses after calls 72 and 73; stopped after its first commit, it loses nowhere. One clause in `BREAKS.md`, the README and
  *Limits* would say it: "and into the next run, when the run ends on the image without a name".
- *Limits* says every later commit of the run is in place. After a migrating restore the second is a creation too, so the way is
  closed there. The text errs on the safe side.

## Not verified

- The whole leg and `attack errors` at `fast` and `release` at `6c4f36f7`: author's logs read (2,486 / 0 / 17; 2,591 and 10,049
  cases, 0 failed). The gate at `e0d342b2`: its `summary.txt` says legs 1 to 9 green, card year 2,527 / 0 / 17.
- The other lane's code: only its texts, for disagreement with this branch.
- Real file systems and real power loss.
