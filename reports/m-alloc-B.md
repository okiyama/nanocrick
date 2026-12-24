# Inspection B of lane `alloc`: the failing tests (PROOF-955 to 964, PROOF-245)

Worktree `nanocrick-m-alloc`, tests at `fd76e36`, documents at `117d62e`. Ids without prefix are `NC-GYM-CARD-PROOF-`. No file of the worktree was changed.

**Counts.** 11 lines in scope, all 11 cited by a test. BLOCKING 1, NON-BLOCKING 10, FORKS 2. Compile errors 0.
**Runs (debug).** `--test alloc`: 0 passed, 5 failed (all on `todo!("the harness")`), 1 ignored ("scale release"). `--lib proof::scan`: 20 passed, 3 failed (each because `tests/alloc.rs` has no exemption yet: the right reason). The 20 that pass test scanner behaviour that is already complete.
"Blocking" is used for a gap through which the claim itself could pass unmeasured; gaps in what a failure says are non-blocking.

## BLOCKING

**B1. Nothing fails if the release run does not check its counter (963, 958).**
- Quoted: 963 "When the allocation test begins a run of its cases, **in a debug or a release build**, it shall first require that its counter counts ... and otherwise fail without running a case."
- Tests: `d23_to_d27_a_faulty_counter_fails_the_run_before_its_first_case` and the plants D1 to D8 are ordinary tests. The release command, `cargo test --release -p nc-gym-card scale_release -- --ignored`, selects only `scale_release_no_operator_and_no_tick_of_the_handler_allocates_in_any_case`, which asserts an empty list of findings.
- Wrong implementation that passes everything: the check is written with `debug_assert!`, or under `cfg!(debug_assertions)`. The release run then has no guard: a counter that is blind there gives 28 cases of zero and passes. The design's own Decisions row names this danger ("where the optimiser may remove an allocation and the counter would be trusted unseen").
- Smallest fix: move the bodies of the D23 to D27 test and of the defective-subject test (at least D1 to D4) into functions, and call them from the `scale_release_` test before `nothing_allocates()`. The plants need `black_box`, or the optimiser may remove them; that failure would be loud.

## Ways to count nothing and still pass

"Self-check" is the check of 963. "Main" is `no_operator_and_no_tick_of_the_handler_allocates_in_any_case_from_the_first_call_on`.

| Way | What fails in the debug gate | In the release run |
|---|---|---|
| `count()` does nothing, as in the stub | D1 to D8 (no finding where one is expected); self-check | self-check only: **B1** |
| The switch is never turned on in the wrapper | D1 to D8. The self-check does not see it: it uses the switch, not the wrapper | nothing; same source as debug |
| Switched on in the harness thread, not the stage thread | D1 to D8, in both partitions | nothing; same source |
| Switched on for one operator or one stage only | the row of D1 to D3 (D5 to D7) for the others, D4 and D8 for the handler | nothing; same source |
| The first call is skipped as a warm-up | D1 to D4 | nothing; same source |
| `alloc_zeroed` or `realloc` is not counted | only the self-check: every plant may use a plain allocation (N1) | self-check only: B1 |
| The self-check is missing or faked | nothing, as long as `count()` works (N1) | nothing: B1 |
| The self-check's own allocation is optimised away | not in debug | the self-check itself, loudly |
| An operator's allocation is optimised away | — | none is made then; zero is true |
| A dependency allocates through Rust's global allocator | counted like any other | the same |
| A dependency uses `std::alloc::System`, C or `mmap` directly | nothing; disclosed in design section 13.2 | the same |
| An allocation on a thread an operator starts | the start of the thread is counted; the rest is disclosed | the same |
| An operator or the handler stands outside the wrapper | D12, D13; Main through 960. `card.edge` and `card.issuer` have no row of their own; one loop over the three makes D12 enough | 960 in the cases |
| A case with zero measured calls | 960 (numbers derived from the ingress); 961 with verification off; 962 for the handler | the same |
| All records dead-lettered, so 960 expects 0 | verification off: 961 fails. Verification on: only 962 and its sibling case | the same |
| The run stops early | 960, 959 | the same |
| A case is left out, or the list is empty | D22; Main asserts 28 cases and `report.ran == cases` | the same assertion |
| Something other than the card year is measured | 959, D9 to D11, if the reference really is `assemble` (N3) | the same |

## NON-BLOCKING

- **N1. Nothing shows that the self-check exists.** D23 to D27 hand `run_cases` the name of a fault. `if let Defect::Counter(f) = defect { return finding(f) }` passes them all without any check. A counter blind to zeroed allocations or changes of size then passes every test. Fix: let D1 plant an allocation, D2 a zeroed one, D3 a change of size; and say in `Defect::Counter` that the fault sits in the counter and the check is the ordinary one.
- **N2. "The number of its allocations over the whole case, and the first of its calls that made one" (955) is never tested with a number other than 1.** Every plant allocates once. A harness that prints a constant 1, counts only the first allocating call, or names the *last* one passes, although the Decisions row says "The total tells an allocation per record from a single one". Fix: one row that allocates twice at the first record and once at the hundredth: 3 allocations, at the first position.
- **N3. The reference run of 959 may be the test's own copy.** D9 to D11 change outputs after the run, so a reference made with the same builder calls, without wrappers, passes, and drift from `assemble` goes unseen. Fix: hold the outputs of `golden` and `hostile` to the committed goldens as well (`fixtures::Golden::read`, public).
- **N4. Positions are tested only where they are easy.** D1 to D8 run over `short`, which has no dead letter, with verification on, one record a call. An implementation that takes the n-th data record of the ingress passes, and names the wrong record on `hostile`; so does one that is wrong for a batch. Fix: one plant over `hostile` behind the first rejection, and one with verification off.
- **N5. "At the engine's default batch size and ring capacity" (956) is held by nothing.** A harness that sets a batch of 512 or a ring of 2 passes; 961 asks only for more than one record. A comment on `Shape` states it. Fix: a comment at the builder call, or a longest call required to exceed 512 over a stream that has such a sub-batch.
- **N6. "More than those of the accounts' windows" has no defective subject.** The design says a handler "whose queue is always empty, does not pass for the real one". An implementation that takes every step below a full scan for `Noted` passes D13, D19, D20 and D21. A real empty queue would trip the handler's debug check, so the subject has to be a reporting one, like D20: a handler that reports the windows' number.
- **N7. D28 does not look at the reason.** 964 asks for "the reason in its report". D29 asserts the detail "planted"; D28 asserts only "ended with an error". Fix: require the engine's code in the detail.
- **N8. Faults must not be global.** The tests of the binary run side by side. If `CounterFault` is put into a process-wide static, D23 to D27 upset the other tests at random. The tests cannot show this; the implementer should keep the fault in a thread-local or pass it on.
- **N9. Stale words in `scan.rs`.** `check` says "only src/proof/probe.rs and tests/sync-calls.rs may hold it", and the comment on `exemption` says "three files" (four have an exemption before this lane, five after). No test holds either; change both with the code.
- **N10. Files outside the lane's list.** The lane also changed `engine-design.md` section 9 (one paragraph, the remedy inspection A gave for B6) and a comment in `tests/ops/declarations.rs`. `m-attack-lane.md` allows the two proof documents and "nothing else under `docs/`". Both edits are right in content; the coordinator should accept them knowingly. `BREAKS.md` B-018 is still "open" and needs its entry when the code lands.

House rules otherwise hold: no clock, float, hash map, real name or measured number; every cited id exists; names say what is tested. The tests need nothing outside `target/`. `STREAMS` clears `target/tmp/alloc` on first use, so a debug and a release run at the same moment would disturb each other.

## FORKS

1. **A case that ends with an error (964, D28).** (a) It gets that one finding and is held to nothing else; (b) it is also held to 955 and 959 to 962 as far as it got. The test takes (a). They differ for an operator that allocates and then fails: under (a) the report does not name the allocation, although 955 says it shall.
2. **The ignored TICK (962).** (a) One ignored TICK of either kind is enough; (b) both kinds the stream holds, out of range and not after the last, must occur. `Way::Ignored` takes (a). They differ only if the stream loses one of its two; both go through the same branch of `on_tick`.

## Inspection A: are B1 to B7 closed?

- **B1 closed.** 962 refers to the table of streams; `calendar` requires only the full visit, with the reason given.
- **B2 closed.** 957 binds D1 to D29, and each of 955, 956 and 959 to 964 has at least one row. What the rows leave open is N1, N2, N6.
- **B3 closed.** D1 to D4 plant at the first record and the first TICK.
- **B4 closed.** "Handled" is defined in `proof-specs.md` as the first `m` less those not `PASS` at index 1 and 2; 960 says "not equal"; D14 holds it. Checked against `exec.rs` and the default `apply_batch`: right in one stage and in three, with verification on and off.
- **B5 closed.** Principle 5 names the exception and its substitute.
- **B6 closed.** The paragraph in `engine-design.md` section 9 now says "tested twice" and points to section 11.4 (see N10).
- **B7 closed.** The stream `ignored-ticks`, a column of the table, and D21.

The corrected lines raise no new contradiction. Design table, spec lines and `defective_subjects` agree row by row on stream, topology, verification and findings.

## Recomputed and found right

- From the six stream files the test wrote: `short` 1,358 records, 1,299 of them data, 49 TICKs. First and hundredth data record at positions 0 and 105; first and tenth TICK have ids 1 and 10. So D5 to D8 tell a position from an ordinal.
- `short` holds no record that `card.edge` or the host would reject by CRC flag, CRC, amount or second value; the design says it has no dead letter. So "every data record reaches every operator" holds for D1 to D8.
- `hostile` has rejections by `card.edge` with a data record directly behind them (positions 1149, 1150, 2961), so D14 gives a finding for each of the three operators, as the row says.
- `card.network` returns only `PASS`, so "the other two get those without the ones `card.edge` rejected" holds.
- 961 with verification off does not depend on timing: the ring hands a sub-batch over in one stretch, so the later stages get more than one record at least once.
- `record::tick(0, 0)` passes host validation and reaches the handler, which ignores it; the repeated tenth TICK is ignored as not later than the last.
- The versions of the seven streams and the number 28 are asserted before the `todo!()` and hold today.

## Where I looked hardest, and what I did not check

Hardest at the table above, at the engine's batch loop against 960 and D14, and at which tests the release command selects.
Not checked: a release build (not run); the duration of 28 cases and their reference runs in the debug gate; that each stream really shows the ways its row requires (read from the handler's code, not observed); the full application checks of `card.edge` over `short` (CRC flag, CRC, amount and second value only); whether the stub's `unsafe` comments satisfy a lint.
