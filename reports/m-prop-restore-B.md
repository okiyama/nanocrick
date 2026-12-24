# Inspection B of the engine proposal `restore` (`cc/m-prop-restore`, documents `d1b2930`, tests `8475db7`)

**Counts.** Lines in scope 3 (097, 098, reworded RT-075), all with a test that fails today. New tests 4: 2 fail on an
assertion of the behaviour, 2 pass (pins). Whole run: 24 tests, 22 pass, 2 fail, 0 ignored, no compile error.
BLOCKING 1 (wording of 097; no test changes). NON-BLOCKING 7. FORKS 1.

**Answers to the dispatch**
- *Option C throughout?* Yes. Decision, §6 step 8, §12, 097, 098 and RT-075 all refuse every epoch-0 image; nothing still argues
  for D. The reversed "cost to take back" argument of the first draft is gone.
- *What a host loses?* Stated, and mostly honest; too weak in one place, too strong in another (N1, N2).
- *Which error wins?* Stated in §6 and correct against the code:

| Image of epoch 0 | Error | Test |
|---|---|---|
| Both images valid with epoch 0 | `NC-E-INVARIANT`, 70 | pin 1 |
| Other profile | `NC-E-SAVEPOINT-CONFIG`, 78 | pin 1; 097 as worded says otherwise (BLOCKING 1) |
| Other slot count | same, same comparison in the code | none for epoch 0 |
| Foreign or too short ingress, short sink | `NC-E-INPUT-MISMATCH`, 65 | main test |
| Beside a valid later epoch | none, not selected | pin 1 |

- *Can the pins fail for a wrong repair?* Yes, both. Tried, see the mutation table.

## BLOCKING

1. **097 contradicts `NC-CORE-STATE-034`, the design and pin 1.** 097: "If the savepoint **selected** at restore has `epoch_id = 0`,
   **whatever its other header fields hold**, then the runtime shall fail with `NC-E-INPUT-MISMATCH`". `slot_count` and
   `profile_id` are header fields, and 034 compares them after the selection, failing with `NC-E-SAVEPOINT-CONFIG`. For an
   epoch-0 image of another profile the two lines require different codes and exits (65, 78). §6 chooses 78, and
   `selection_and_config_compare_come_before_the_refusal_of_epoch_0` asserts 78: against the literal words of 097. RT-075
   does not settle it; its order starts at the ingress check and does not name the config compare.
   Smallest fix, in 097 only: "If the savepoint selected at restore has `epoch_id = 0` **and passes the config compare
   (`NC-CORE-STATE-034`)**, whatever its **offsets and barrier time** hold, then ...". The tests are right as they stand.

## NON-BLOCKING

- **N1. The way out does not exist for the repository's own JSONL and Parquet sources.** The decision offers "put a CHECKPOINT
  with `sequence_id = E` at the head of the ingress". `nanocrick-ingress/src/engine.rs` makes a CHECKPOINT only after an
  accepted data record and numbers epochs from 1, so record 0 is never one. A host on these adapters loses prepared state
  altogether. "This needs control of the head of the ingress" implies it; one sentence should say it.
- **N2. The loss is overstated for a host written in Rust.** "which a host reading a stream it does not write lacks": such a
  host can wrap its `Source` and present the CHECKPOINT as record 0 without writing the stream. It is true of a host that
  gives the CLI a file or a pipe it cannot change.
- **N3. The cost of `E` is only half said.** "The epochs of the later CHECKPOINTs must be above `E`", and `E` is at least 1. A
  stream numbered from 1 (what the adapters and `nc-datagen` write) then has its CHECKPOINT 1 dead-lettered as
  `BARRIER_REGRESSION`, nothing is committed there, and the run still ends with success. So the host renumbers the stream too.
- **N4. "No caller restores an image of epoch 0" (C2) against "What it obliges".** The card year's attack N13 does, on the bare
  engine, and requires success. After the repair these are false and need the cascade: `NC-GYM-CARD-PROOF-651` and `652`,
  `judge.rs` 117-118, `proof-attacks.rs` (`n13-epoch`, `n13-moved`), `evidence.rs` 347, `proof-design.md` row N13,
  `engine-design.md` 511, 627, 658, `BREAKS.md` B-012. Say in C2 "except attack N13". By reading: those card-year tests go red
  with the repair. I did not run them. `PROOF-653` stays true.
- **N5. `RT-075` keeps `[x]`** though it now includes 097, which is `[ ]`. Its new test fails today.
- **N6. "`savepoint verify`, `inspect`, `export` and `validate_bytes` accept the same files" has no line, and half a test.**
  The helper `reheader` calls `validate_bytes` on every epoch-0 image, so a repair placed there fails. A refusal placed only
  in `inspect` or `export` would pass. One assertion each would close it.
- **N7. Ids** go from 076 to 097 with no word on the gap (also in report A).

## The tests

**1. `check_ingress_refuses_every_header_of_epoch_0_without_reading_the_source` (098).** Fails today for the right reason: offsets
0 to 5 give `Ok`. Offsets 6 and `u64::MAX` give the right code today through the length check, so they prove nothing alone.
It counts `seek` and `pull` as the line says, and allows `len_records`, as the line does.

**2. `a_run_refuses_every_image_of_epoch_0_before_it_touches_a_sink_or_the_sidecar` (097, RT-075).** 18 of 20 cases fail today; the
2 that pass are "an ingress offset past the end". It checks the code, no truncate, push or `restore_sidecar` call, the bytes of
both sinks and the image, and that a missing sink is not created (`open_lazy`, so "creates" is really tested). All three of
report A's traps are covered: sinks longer than the offset, a CHECKPOINT of `sequence_id` 0, a slab offset alone.

**3. Pin 1, `selection_and_config_compare_come_before_the_refusal_of_epoch_0`.** Fails when the refusal is put before the config
compare. A useful pin: `Store::open` is a natural wrong place for the rule.

**4. Pin 2, `prepared_state_starts_a_stream_whose_first_record_is_its_checkpoint`.** Fails when the repair also refuses ingress
offset 1 or an image whose sink offsets are both 0. Less likely mistakes, but it is the only test here that notices the first,
and it proves the way out that the decision promises. It does not cover N3.

## Mutation runs

Done on an exported copy in my scratch directory, not in the worktree. Same two test files, 24 tests.

| Repair | Failing tests |
|---|---|
| **Correct: refuse at the top of `check_ingress`** | **none, 24 pass** |
| Option B: drop `epoch_id > 0` | 1, 2 |
| Option D: accept when the three offsets are 0 | 1, 2 |
| Refuse only when the ingress offset is not 0 | 1, 2 |
| Refuse in `Pipeline::run` only | 1 |
| Refuse in `check_ingress` after the last seek | 1 |
| Refuse in `Store::open`, before the config compare | pin 1 |
| Also refuse ingress offset 0 or 1 | pin 2 |
| Also refuse when both sink offsets are 0 | pin 2, and two older tests |

## FORKS (no choice made)

- **F1. An epoch-0 image of another profile or slot count.** (a) `NC-E-SAVEPOINT-CONFIG`, 78: §6 and pin 1. (b)
  `NC-E-INPUT-MISMATCH`, 65: the literal 097. The design has chosen (a); BLOCKING 1 brings the line into agreement.

## Recomputed and found right

- Pin 2: 4 records in (the CHECKPOINT at the head is not counted), 0 dead letters, last epoch 6, slot byte 100 + 2 = 102 at file
  offset 4096 + 64 (slot 1), committed to `B.b` because `B.a` was selected.
- Test 2: `VALID[1] + 1` = 9; the case "after a CHECKPOINT of sequence_id 0" names offset 11, and record 10 is that CHECKPOINT.
- Header CRC over bytes 0 to 123, stored at 124, from the tests' own bitwise CRC. No engine run writes epoch 0
  (`validate.rs:76` refuses `sequence_id <= last_committed_epoch`, which starts at 0).
- No dependence on test order, clock, network or files outside `target/`; no floating point, hash map or brand name.

## Where I looked hardest, and what I did not check

Hardest: 097 against 033, 034, 036, 037 and RT-075; the order in `pipeline/exec.rs` 687-701; whether the promised way out works.
Not checked: the card-year suite and the rest of the workspace with the repair in place; an epoch-0 image of an older layout
under a migration registry; the claims about `murmuration` and `quantum-bio` beyond a search for their callers.
