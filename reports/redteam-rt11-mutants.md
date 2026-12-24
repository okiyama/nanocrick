# Red team rt11-mutants: damaged streams, judged by the oracle

Binary: `redteam/bin/card-year`, SHA-256 `9be04eed78af82a6…`. 2026-12-24, 07:37 to 08:22 CST.
Scripts and logs: `~/projects/card-year-run/redteam/rt11-mutants/`.

## Breaks

None. No panic, hang, death by an unplanned signal, or byte that differs from the oracle, in any case below.

## Conditions that qualify the result

- **No real syncs.** The disk was saturated by the other agents (one small run took 9 s). All loops therefore ran with
  `LD_PRELOAD=nosync.so`, which turns `fsync`, `fdatasync` and `sync_file_range` into no-ops. The binary is unchanged and
  the effect of `kill -9` is the same, but nothing here says anything about durability. With real syncs only three
  cases were run (one by hand, two by script); they passed. `RT_SYNC=1` runs any case with real syncs.
- **Kill runs on about half.** From 07:53 on, a case got its kill run with probability 1/2, to fit more streams in.
  Half of the kill runs used `--kill-seed 2`, the others a random seed; always `--kills 6`.
- **Truncated streams are judged through a proxy**, because `compare` refuses them (see `trunc`).
- Bases: 60 (`bases.txt`): the fixtures `short`, `payments`, `golden`, `dense`, and 56 worlds of 1 to 9 accounts, 1 to 130
  days, both rules versions, years 2000 to 2099, mostly with the smallest `approvals_per_account` that fits.
- Topology: about 70 % of plain runs drew partition, batch, ring and ownership checks at random. About half kept all images.

## What was run

"Judged" means `run`, `compare --epochs all`, `check`, and for the share above a kill run whose digest must be the same.

| Mode | Cases | Outcome |
|---|---|---|
| `mut`: 1 to 6 random kinds, counts 1 to 30 | 1,402 | 1,390 judged, 984 with kills: all equal, `violations 0`. For 12 no requested mutation fitted |
| `remut`: `mutate` over a mutated stream | 546 | 538 judged, 380 with kills: all equal. Only 240 were mutated twice to four times; see below |
| `fuzz`: 1 to 20 edits of my own | 1,095 | 1,095 judged: all that had a barrier equal. 973 exit 0, 118 exit 1 for a reason in the stream, 4 first met a fault of mine or a known refusal and were rerun |
| `synth`: streams built from nothing, 1 to 40 accounts, 1 to 600 approval slots | 537 | all equal; 400 with kills |
| `trunc`: cut at a record boundary (153) or inside a record (396) | 549 | all refusals clean; 473 compared through the proxy, equal; for 76 only the exit codes were checked |
| `overflow`: around and above 65,536 approval legs in one window | 27 | all equal, all with kills |
| `big`: one kind at the greatest count that fits (up to 3,021) | 97 | all 45 kinds at least once, all equal, all with kills |
| `rawkill`: streams `run` refuses, killed 1 to 6 times in the bare pipeline | 3,120 | same egress, dead letters and newest table as the undisturbed bare run |
| `props all`: every kind of the version in one stream | 100 | 33 fitted: all equal, each with dead letters of every reason 1 to 11. 67 refused for lack of targets |
| `props table`: one kind, `check-stream` against the "Breaks" column of world-design §8.3 | 830 | 620 agree; 103 refused for lack of targets; 107 version 2 kinds refused on version 1 |
| `cs`: W2, W4, W12, W17 with positions, against my own reading | 1,686 | all agree |
| `props forged`: a mutated stream whose manifest claims `well-formed` | 65 | `compare` equal in all; see Observations |

`mutate`, repeated in the same directory with the same request, changed nothing and exited 0; with another seed it exited 64
and changed nothing (620 each). It refused 2,317 requests for too many targets in the loops, each leaving at most `command.lock`.

### Mutation kinds in `mut` and `remut` (kind: streams / applications; differences found: 0 for every kind)

`amount_out_of_range` 227 / 1123, `bad_timestamp` 232 / 1177, `checkpoint_repeated` 255 / 1078, `clear_crc_flag` 255 / 1407, `clearing_above_approval` 234 / 1230, `control_nonzero` 251 / 1223, `corrupt_checkpoint` 259 / 1116, `corrupt_record` 247 / 1262, `corrupt_tick` 278 / 1299, `drop_leg` 267 / 1340, `drop_opening` 215 / 650, `duplicate_leg` 233 / 1209, `duplicate_message` 226 / 1247, `early_clearing` 222 / 1255, `layout_catalogue` 212 / 1029, `layout_unknown` 225 / 1153, `orphan_clearing` 208 / 909, `payment_after_tick` 76 / 336, `payment_amount_out_of_range` 96 / 350, `payment_bad_timestamp` 86 / 322, `payment_before_opening` 69 / 255, `payment_before_statement` 65 / 189, `payment_flood` 67 / 324, `payment_number_ahead` 83 / 309, `payment_number_unusable` 80 / 336, `payment_numbers_exchanged` 85 / 317, `payment_repeated` 84 / 395, `payment_without_opening` 69 / 201, `payment_wrong_account` 79 / 322, `request_number_beyond_log` 221 / 1077, `request_number_foreign` 242 / 1200, `request_number_repeated` 218 / 1170, `reserved_nonzero` 248 / 1167, `slot_out_of_plan` 257 / 1367, `split_by_checkpoint` 196 / 774, `split_by_tick` 250 / 1076, `status_alert` 242 / 1240, `status_poison` 222 / 1184, `status_unknown` 257 / 1343, `swap_legs` 246 / 1125, `swap_messages` 233 / 1113, `unknown_kind` 269 / 1472, `wrong_account` 253 / 1167, `wrong_issuer` 254 / 1148, `wrong_slot_kind` 227 / 1273

### Details

- **`remut`.** `mutate` refuses a mutated base, as documented. To get past that I rewrote the manifest to `kind = well-formed`.
  406 chains then ended in the clean refusal "the base is not well formed at record …" (65). 168 streams
  were mutated twice, 53 three times, 19 four times. A stream left with the forged manifest was relabelled `edited`.
- **`fuzz` edits.** Random bytes with and without a new CRC; every field set to edge values; records and ranges duplicated,
  moved, deleted, shuffled; TICKs removed or re-stamped (also backwards, 31 days ahead, 2^64 − 1); CHECKPOINT epochs changed,
  up to 2^64 − 1; control records without a CRC; random records; records of another stream; END_OF_STREAM in the middle.
- **The 118 `run` exits of 1.** I scanned each stream: in every one an END_OF_STREAM is accepted before the end, or the last
  CHECKPOINT is not acceptable. `compare` was equal in 115; in 3 no CHECKPOINT was accepted, so there was nothing
  to compare (exit 2).
- **12 kill runs ended in `CARD-E-IMAGE-UNTAGGED`.** In all 12 a CHECKPOINT is accepted before the first TICK. This is B-009, known.
  For the one I followed up (`fuzz` 71), `run --fresh` gives the reference digest. No `mutate` stream met it, as world-design §8.3 says.
- **`trunc`.** `run`, `compare`, `check` and a kill run under the old manifest, and `run`, `compare` and `run --fresh` under
  a matching one, exited 65 and changed no file but the empty locks. The bare pipeline is
  `card-year life DIR --raw --plan 'finish@3/b4096/r1024/v0+0,0,0x0000000000000000'`. It exits 65 on a cut inside a record and 0
  otherwise, also when started again. Its output was held against a second stream: the complete records plus one
  CHECKPOINT and END_OF_STREAM, itself approved by `compare`. Egress, dead letters and the newest table were equal, without the
  run tag, which differs by design. When bytes follow an accepted END_OF_STREAM the bare pipeline exits 0; the rules allow that.
- **`rawkill`.** Kills that landed: commit 1,616, restore 1,475, source 2,638, egress 1,105, dead letters 426. In 2,951 of the 3,100
  cases counted here the stream had at least one epoch. The reference is the bare pipeline itself, not the oracle.
- **Control.** One flipped bit in `egress.bin` or `dlq.bin` makes `compare` exit 1, so the judge sees damage.
- **Faults of my own harness**, each case rerun and passed: 13 `trunc` cases with a wrong expected exit code, 1 `fuzz` case with a
  number out of range, 20 `rawkill` cases in which my image reader met the empty file a killed commit leaves.

## Observations, not breaks

- With a manifest forged to `well-formed`, `run` exited 0 on 20 of 65 mutated streams, although `check-stream` names broken
  properties. `check` exited 1 on 8 of these and 0 on 12. The outputs were right by the oracle. `run` never claims to
  check the properties; only `check-stream` does.
- `check` exits 0 with `violations 0` on nearly every damaged stream. It is consistent: it says that the stream is not well formed
  and names what it skipped. It is no verdict on the stream.

## Not tried

- Real syncs beyond three cases; power loss. Mutated `slice` or `year`.
- `compare` directly on a truncated stream (impossible from the command line).
- W1, W3, W5 to W11, W13 to W16 and W18 of `check-stream` against a second reading; only that single kinds break what the table says.
- Shrinking: there was nothing to shrink.

## Reproduce

In the scratch directory: `python3 rt.py case MODE N [--keep]` (`mut`, `remut`, `fuzz`, `trunc`), `synth.py case N`,
`rawkill.py case N`; the seed is the mode and N. Others: `overflow.py`, `big.py BASES FIRST_KIND`, `props.py table|all|forged SECONDS`,
`cs.py SECONDS FIRST`, `control.py`, `recheck.py`; totals: `sum.py`, `report.py`. One line per case in `early-*.jsonl` and `log-*.jsonl`
(`cs` logs differences and a total only). `synth.py` was changed after its first 13 trial cases, which are not counted.
