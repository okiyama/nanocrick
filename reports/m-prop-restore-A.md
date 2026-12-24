# Inspection of the engine proposal `restore` (`cc/m-prop-restore`, `e7e9ee7`)

Read: the decision document, `state-design.md` §6 and §12, `state-specs.md`, the code named below, both downstream
repositories. Nothing was run: every statement about behaviour is from reading the code.

**Counts.** 2 new lines (097, 098), 0 reworded. BLOCKING 2. NON-BLOCKING 10, the first 3 of them for the owner's
decision. FORKS 3. Legitimate epoch-0 images the proposal would refuse: none that the engine can write.

## A. Is the claim about the engine true? Yes.

- `crates/nanocrick-core/src/restore.rs:32`: the barrier check stands inside `if h.epoch_id > 0`. For epoch 0 only the
  length test (29-31) applies, then `source.seek(off)` (47) and `Ok(off)`. `prepare_sinks` (55-65) then cuts the sinks.
- The engine writes a header at one place, `pipeline/exec.rs:506-513`: `epoch_id` is the `sequence_id` of a CHECKPOINT that
  passed validation, `ingress_record_offset` is `index + 1`. `validate.rs:76` rejects `sequence_id <= last_committed_epoch`,
  which starts at 0. So the engine writes neither epoch 0 nor ingress offset 0. EOF and END_OF_STREAM commit nothing.
- Epoch 0 can come only from a host calling `savepoint::image` or `Store::commit` (neither checks the epoch), or from an
  edited header. No correct run of `Pipeline` produces an image the proposal refuses. No BLOCKING finding here.

## B. Is option D sufficient? Against skipped records yes, against repeated ones no.

- **Skipping:** closed; the only accepted place is record 0. **Repeating:** open. Take the image of epoch 5, set `epoch_id` and all three offsets to 0, recompute the CRC. It is accepted.
  The slots already hold records 0..n, the ingress is applied to them again from record 0, the sinks are emptied first, the
  exit code is 0. No field tells this from prepared state. See N2.
- **`slab_write_offset`:** no silent loss, but a late refusal after the sinks are emptied. See BLOCKING 1.
- **`barrier_timestamp_ns`:** no effect in `Pipeline::run` (it is written at `exec.rs:511` and never read back). It has an
  effect in `murmuration`. See N3.

## BLOCKING

1. **098 contradicts `NC-INGRESS-RST-004` and `NC-CORE-RT-068`, and the reason given for not checking the slab is false for
   every sidecar source in the repository.**
   - 098: with epoch 0 and three offsets 0 "the runtime shall load its slot region into live state and process the ingress
     from record `0`", whatever `slab_write_offset` is.
   - RST-004: `restore_sidecar(c)` at position `k` with `c` different from `S_k` "shall fail with `NC-E-INPUT-MISMATCH`".
     `S_0` is 0, so the JSONL and Parquet adapters refuse every such image with a non-zero slab offset
     (`nanocrick-ingress/src/engine.rs:362`).
   - This happens in step 10, after step 9 has cut egress and DLQ to 0. The run fails with the outputs already gone, which is
     what 097 is written to prevent.
   - The decision document says "a prepared state may hold tickets into a slab that already exists". With these adapters it
     cannot. Only a source written elsewhere could accept it.
   - Smallest fix: one of the two readings of fork F1, stated in 098, §6 step 8 and the decision document.
2. **097 and 037 both apply to one input and name different errors.** Epoch 0, `egress_record_offset` 5, an egress sink of
   2 records: 097 requires `NC-E-INPUT-MISMATCH`; 037 requires `NC-E-SINK-SHORT` when the offset "exceeds the corresponding
   sink's length". Both exit 65, the codes differ. The design settles it (step 8 before step 9), but the line that fixes the
   order, `NC-CORE-RT-075`, defines the ingress check as `NC-CORE-STATE-036` alone.
   Smallest fix: in 097 "before it compares the sinks' lengths (`NC-CORE-STATE-037`) and before it truncates ...", and
   097 beside 036 in RT-075 (runtime segment: a cross-segment edit, one id).

## NON-BLOCKING

- **N1. The argument that decides D over C runs against its own criterion.** C1 says "A check can be relaxed in one release."
  By that, C (refuse all) is the cheaper one to take back: going from C to D accepts more and breaks nobody. Going from D
  to C withdraws a promise that 098 and the term *prepared state* have just made. The selection says the reverse
  ("restoring that ability later would be a new promise, while D becomes C by dropping its one exception"). The document also
  finds no caller that restores an epoch-0 image, so C3 protects a use nobody has. Under C a host still has a way, which the
  document names: an epoch above 0 and a CHECKPOINT at the head. D may still be right; the reason given does not show it.
- **N2. The accepted case is said to be harmless and is not.** "prepared state, which works without any rule and harms nothing"
  and G1 speak only of skipping. The repeated application under B is silent and is the strongest argument for C. It belongs
  in the assessment of D, in *What it does not do*, and in §6 *What restore leaves to the host*, which lists "Three things".
- **N3. "the time has no effect on a run" is true of `Pipeline::run`, not of `murmuration`,** which the same document names as
  a caller. `zoo/sim/src/sim.rs:1290` sets its clock from `barrier_timestamp_ns / TICK_NS`; with epoch 0, offsets 0 and a time
  above 0, every TICK whose id is not the current tick is dead-lettered (line 875) and the run can end with success. It never
  writes such an image itself. Limit the sentence to the pipeline.
- **N4. Option A is argued fairly**; its case (no run writes such an image; an editor can forge more than the epoch) is stated
  at full strength. The rejection of B is correct: `is_committed_barrier` would accept a dead-lettered CHECKPOINT of id 0.
- **N5. One more prepared state is refused than the text says.** Ingress 0 with egress or DLQ offset above 0 (a host that
  appends to an existing sink) skips nothing and runs today. "Prepared state restores, as it does without the rule" (C3) is
  not true of it. No such caller was found. Say that it is refused and why.
- **N6. Ids.** The brief asked for the next free number. The highest in use is 076, here and in the worktrees of the two other
  proposals, so that is 077 and 078. Nothing explains the gap.
- **N7. Design text without a line.** "A failure in step 8 leaves both sinks and the sidecar as they were": 097 covers epoch 0;
  for epoch above 0 only the order in RT-075 implies it, and 076 ends at selection. "It does not make restore try the other
  image": no line.
- **N8. 098 adds little to older lines.** Loading is 035, starting at the named record 039, cutting the sinks 037. Its own
  content is "is not refused". Written that way it is one behaviour and does not collide with RST-004.
- **N9. The tenet cited** (*Bounded memory and atomic crash safety ...*) is about rings, live state and commits, not about this.
- **N10. Callers' text.** "What it obliges" names attack N13 only. What changes meaning: `NC-GYM-CARD-PROOF-651` and `652`,
  `proof-design.md` row N13, `BREAKS.md` B-012, `engine-design.md` lines 511, 627 and 658 (request 10), the cases and tests
  of `n13-epoch` and `n13-moved`. `PROOF-653` and `RUN-155` stay true.

## C. The extra check: `barrier_timestamp_ns` against the CHECKPOINT's `timestamp_ns`

- **Catches:** another ingress whose barrier at that place carries another time. The original probe of B-002 is such a case
  (499007 against 499008).
- **Does not catch:** case `n1`, the reproduction that B-002 now cites: its streams differ only in amounts, and
  `proof-design.md` says "only the run tag differs". Nor two `nc-datagen` streams of equal length and barrier spacing: barrier
  times are `T0 + i * STEP` whatever the seed (`lib.rs:158`). Nor barriers with time 0, nor anything about epoch 0.
- **Cost beyond "one comparison":** it changes 036, and existing tests build headers with time 0 over CHECKPOINTs that have one
  (`tests/restore.rs`, `restored_header`; `tests/injector.rs:143-148`).
- **Belongs here? No.** It answers B-002, not B-012. The document is right to leave it out; it should add that `n1` still passes.

## D. Do existing callers keep their behaviour? Yes, confirmed by search.

- No code in `crates/`, `conformance/`, `gym/` or `zoo/` restores an epoch-0 image into a run, except attack N13 of the card
  year (both cases), which the document names. `museum/` does not exist on this branch.
- Hand-built images in tests use epochs of 1 or more (`zoo/petri/tests/cli.rs:416`: 99, offsets 0, read by `png` only;
  `nanocrick-cli/tests/cli.rs:541`: 3; `nanocrick-dst/tests/sim.rs:742, 879`: 3 and up, 7; `nanocrick-core/tests`: 1 and up).
- `murmuration` commits `rec.sequence_id` after the same validation, so 1 and up. `quantum-bio` archives with epochs of 1 and
  up and calls neither `check_ingress` nor `Pipeline`. Both pin older revisions and meet the rule when they move the pin.

## E. The test that fails without each line

| Line | Test | Fails today? |
|---|---|---|
| 097, ingress | `Pipeline::run`, epoch 0, ingress offset inside the stream. Expect the code, the bytes of both sinks unchanged, no `restore_sidecar` call | Yes: exit 0. An offset past the end already gives this code today and proves nothing |
| 097, egress and DLQ | One case each, the other two offsets 0, the sink at least as long as the offset | Yes: exit 0. With a shorter sink today's `NC-E-SINK-SHORT` hides the missing rule |
| 097, against option B | Offset directly after a CHECKPOINT with `sequence_id` 0 | Yes |
| 097, "creates" | Sinks opened with `FileSink::open_lazy`; `FileSink::open` creates the file before the runtime runs | Yes |
| 098 | Non-zero slots that an operator reads, non-empty sinks, all offsets 0. Expect output that depends on the slots, and record 0 processed | No: it holds today. It fails under options B and C, so it is a pin |

## FORKS (no choice made)

- **F1. Epoch 0, three offsets 0, `slab_write_offset` 4096.** (a) The slab offset joins the fields that must be 0: refused in
  step 8, sinks untouched; a foreign source with an existing slab loses prepared state. (b) It stays unchecked: 098 is limited
  to a source whose `restore_sidecar` accepts the value, and the text says that the in-repository adapters refuse it after the
  sinks are cut.
- **F2. Where the rule lives.** 097 says "the runtime". (a) In `restore::check_ingress`; (b) in `Pipeline::run`. They differ for
  `check_ingress(source, epoch 0, offset 5)`, a public function that `murmuration` calls by itself: an error under (a), `Ok(5)`
  under (b). The doc comment of `check_ingress` ("state-design §6 step 8") favours (a); no line says it.
- **F3. Option C or D,** given N1 and N2: refuse every epoch-0 image, or accept prepared state and state its risk.

## Where I looked hardest, and what I did not check

Hardest: every writer of a header, the path from selection to the first pull, the sidecar adapters, the two downstream hosts.
Not checked: nothing was compiled or run; the B-002 probe's numbers are quoted from `BREAKS.md`.
