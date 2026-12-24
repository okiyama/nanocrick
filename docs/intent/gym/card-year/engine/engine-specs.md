# engine — EARS Specs (`NC-GYM-CARD-ENGINE`)

Design: `engine-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

`start`, `assemble` and `check_images` are the library functions of `engine-design.md` §5.1. "Refuse with exit code N" means that the function returns an error carrying N and does not start the engine.

## Operators: declarations

- [ ] **NC-GYM-CARD-ENGINE-OPS-001** — The intake chain shall be `card.edge` at chain index 0, `card.network` at index 1 and `card.issuer` at index 2.
- [ ] **NC-GYM-CARD-ENGINE-OPS-002** — Each of the operators `card.edge`, `card.network` and `card.issuer` shall declare ABI version 1, layout `0xA0` and profile `0x8020`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-003** — `card.edge` shall declare `owned_slot_bytes = 0` and `owned_scratch_bytes = 0`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-004** — `card.network` shall declare `owned_slot_bytes = 0x0000_00FF_0000_0000` (slot bytes `32..40`) and, as its only scratch byte, `op_scratch[1]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-005** — `card.issuer` shall declare `owned_slot_bytes = 0x0000_0000_FFFF_FFFF` (slot bytes `0..32`) and `owned_scratch_bytes = 0`.

## Operators: `card.edge`

- [ ] **NC-GYM-CARD-ENGINE-OPS-006** — If a data record fails any application check of `rules-design.md` §3.4, then `card.edge` shall return `REJECT`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-007** — When a data record passes every application check of `rules-design.md` §3.4, `card.edge` shall return `PASS`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-008** — `card.edge` shall leave every byte of the record and of the addressed slot unchanged, whichever verdict it returns.
- [ ] **NC-GYM-CARD-ENGINE-OPS-009** — The verdict of `card.edge` on a record shall be the same for any content of the addressed slot.

## Operators: `card.network`

- [ ] **NC-GYM-CARD-ENGINE-OPS-010** — When an `AUTH_DECIDE` leg carries the issuer that holds the account it names (`rules-design.md` §2.4), `card.network` shall set `op_scratch[1]` to 1.
- [ ] **NC-GYM-CARD-ENGINE-OPS-011** — If an `AUTH_DECIDE` leg carries an issuer other than the one that holds the account it names (`rules-design.md` §2.4), then `card.network` shall set `op_scratch[1]` to 2.
- [ ] **NC-GYM-CARD-ENGINE-OPS-012** — When a record is an `ACCOUNT_OPEN`, `AUTH_RECORD` or `CLEARING` leg, `card.network` shall leave `op_scratch[1]` unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-013** — `card.network` shall return `PASS` for every record it receives.
- [ ] **NC-GYM-CARD-ENGINE-OPS-014** — `card.network` shall leave every byte of the addressed slot unchanged.
- [ ] **NC-GYM-CARD-ENGINE-OPS-015** — The value `card.network` writes to `op_scratch[1]` shall be the same for any content of the addressed slot.

## Operators: `card.issuer`

- [ ] **NC-GYM-CARD-ENGINE-OPS-016** — When `card.issuer` receives an `ACCOUNT_OPEN` leg, it shall change the addressed AUTH slot exactly as `rules-design.md` §5.1 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-017** — When `card.issuer` receives an `AUTH_DECIDE` leg, it shall change the addressed AUTH slot exactly as `rules-design.md` §5.2 and §5.3 prescribe.
- [ ] **NC-GYM-CARD-ENGINE-OPS-018** — When `card.issuer` takes the credit decision on an `AUTH_DECIDE` leg, it shall treat the routing test (test 1 of `rules-design.md` §5.3) as passed when `op_scratch[1]` is 1 and as failed for any other value of that byte.
- [ ] **NC-GYM-CARD-ENGINE-OPS-019** — The slot bytes `card.issuer` writes and the verdict it returns for an `AUTH_DECIDE` leg shall be the same for any value of the payload field `issuer`, given equal `op_scratch[1]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-020** — When `card.issuer` receives an `AUTH_RECORD` leg, it shall change the addressed APPROVAL slot exactly as `rules-design.md` §5.4 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-021** — When `card.issuer` receives a `CLEARING` leg, it shall change the addressed APPROVAL slot exactly as `rules-design.md` §5.5 prescribes.
- [ ] **NC-GYM-CARD-ENGINE-OPS-022** — When `card.issuer` enters the code `APPROVED` in the decision log for an `AUTH_DECIDE` leg, it shall return `EMIT` for that leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-023** — When an `AUTH_DECIDE` leg is declined, repeated, late or beyond the decision log (`rules-design.md` §5.2), `card.issuer` shall return `DROP` for that leg.
- [ ] **NC-GYM-CARD-ENGINE-OPS-024** — `card.issuer` shall return `DROP` for every `ACCOUNT_OPEN`, `AUTH_RECORD` and `CLEARING` leg, whether or not the leg changed its slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-025** — The slot bytes `card.issuer` writes and the verdict it returns shall be the same for any content of bytes `32..64` of the addressed slot.
- [ ] **NC-GYM-CARD-ENGINE-OPS-026** — `card.issuer` shall leave bytes `32..64` of the addressed slot unchanged.

## Operators: obligations of all three

- [ ] **NC-GYM-CARD-ENGINE-OPS-027** — The verdict and the writes of `card.edge`, `card.network` and `card.issuer` for a record shall be the same for any value of `OpCtx.epoch_id`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-028** — `card.edge`, `card.network` and `card.issuer` shall leave every byte of a record unchanged, except that `card.network` may write `op_scratch[1]`.
- [ ] **NC-GYM-CARD-ENGINE-OPS-029** — `card.edge`, `card.network` and `card.issuer` shall not override the default `apply_batch` of the engine's `Operator` trait.
- [ ] **NC-GYM-CARD-ENGINE-OPS-030** — When `card.issuer` receives an `AUTH_DECIDE` leg for an AUTH slot whose fields hold any bit pattern, sums and differences on slot and record values shall wrap in two's complement without a panic, in debug and release builds alike.
- [ ] **NC-GYM-CARD-ENGINE-OPS-031** — `card.edge`, `card.network` and `card.issuer` shall allocate no heap memory while handling a record.
- [ ] **NC-GYM-CARD-ENGINE-OPS-032** — While ownership verification is on, a card-year pipeline run over any sequence of records shall report no ownership violation.

## Settlement: effect of a TICK

- [ ] **NC-GYM-CARD-ENGINE-TICK-001** — When the runtime calls `Settlement` with a TICK that is effective (`rules-design.md` §6.1), `Settlement` shall leave the slot table exactly as `rules-design.md` §6.1 to §6.4 prescribe for the TICK's `timestamp_ns` and the run constants.
- [ ] **NC-GYM-CARD-ENGINE-TICK-002** — When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall change slot 0 as that section prescribes for an ignored TICK.
- [ ] **NC-GYM-CARD-ENGINE-TICK-003** — When the runtime calls `Settlement` with a TICK that is not effective (`rules-design.md` §6.1), `Settlement` shall leave every slot other than slot 0 unchanged.
- [ ] **NC-GYM-CARD-ENGINE-TICK-004** — If the WORLD slot holds a non-zero `run_tag` other than the run's `RUN_TAG` when a TICK is handled, then `Settlement` shall overwrite it with `RUN_TAG` and handle the TICK as if it had held `RUN_TAG`.
- [ ] **NC-GYM-CARD-ENGINE-TICK-005** — At an effective TICK, `Settlement` shall confirm and post every approval whose slot bytes make it due under `rules-design.md` §6.3, also when no record of the running process has addressed that approval.

## Settlement: determinism

- [ ] **NC-GYM-CARD-ENGINE-TICK-006** — The slot table `Settlement` leaves after a TICK shall be the same for any `tick_id`, given equal `timestamp_ns` and an equal table before the call.
- [ ] **NC-GYM-CARD-ENGINE-TICK-007** — A newly constructed `Settlement` and one that has handled earlier TICKs shall leave equal tables, given the same manifest, the same TICK and equal tables before the call.
- [ ] **NC-GYM-CARD-ENGINE-TICK-008** — `Settlement` shall read no clock.
- [ ] **NC-GYM-CARD-ENGINE-TICK-009** — `Settlement` shall perform no file, network or terminal I/O.

## Settlement: bounds

- [ ] **NC-GYM-CARD-ENGINE-TICK-010** — `Settlement` shall change no byte outside the non-reserved bytes of WORLD, LEDGER and STATEMENT slots, bytes `2..4`, `8..24` and `28..32` of AUTH slots, and bytes `48..51` and `52..64` of APPROVAL slots.
- [ ] **NC-GYM-CARD-ENGINE-TICK-011** — If an account's AUTH slot does not satisfy `window_base <= window_next <= N` at an effective TICK, then `Settlement` shall panic before it writes a `response` for that account, in debug and release builds alike.
- [ ] **NC-GYM-CARD-ENGINE-TICK-012** — If an account's cycle is due to close and its `cycles_closed` is not below `C`, then `Settlement` shall panic before it writes a statement for that account, in debug and release builds alike.
- [ ] **NC-GYM-CARD-ENGINE-TICK-013** — `Settlement` shall allocate no heap memory while handling a TICK.

## Assembly: `assemble`

- [ ] **NC-GYM-CARD-ENGINE-RUN-001** — `assemble` shall build a pipeline with layout `0xA0` and profile `0x8020`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-002** — `assemble` shall set the pipeline's `slot_count` to the value `rules-design.md` §2.4 derives from the parameters of the parsed manifest it is given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-003** — `assemble` shall take `A`, `START_DAY`, `DAYS`, `N`, `I`, `C` and `RUN_TAG`, for operators and `Settlement` alike, from the parsed manifest it is given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-004** — No parameter of `assemble`, `check_images` or `start` other than the parsed manifest or the run directory shall carry a value of `A`, `START_DAY`, `DAYS`, `N`, `I`, `C` or `RUN_TAG`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-005** — `RUN_TAG` shall be the first 8 bytes of the SHA-256 of the manifest file's bytes, read as a little-endian `u64`, when that value is not 0.
- [ ] **NC-GYM-CARD-ENGINE-RUN-006** — If the first 8 bytes of the SHA-256 of the manifest file's bytes are all zero, then `RUN_TAG` shall be 1.
- [ ] **NC-GYM-CARD-ENGINE-RUN-007** — `assemble` shall accept each of the partitions `3`, `2,1`, `1,2` and `1,1,1`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-008** — Where the caller of `assemble` gives no partition, the pipeline shall run in partition `3`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-009** — Where the caller of `assemble` gives no batch size or no ring capacity, the pipeline shall use the engine's default for the one not given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-010** — Where the caller of `assemble` gives a batch size, a ring capacity or an ownership verification setting, the pipeline shall use the given value.
- [ ] **NC-GYM-CARD-ENGINE-RUN-011** — If `assemble` is given a partition that does not split three operators into stages of at least one, then it shall return the engine's `NC-E-PARTITION` (exit code 78).
- [ ] **NC-GYM-CARD-ENGINE-RUN-012** — The pipeline built by `assemble` shall read ingress, write egress and dead letters, and perform every savepoint file operation only through the `Source`, the two `Sink`s and the `Storage` given to `assemble`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-013** — The pipeline built by `assemble` shall use the savepoint base path given to `assemble`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-014** — Where the caller of `assemble` gives a `stop_at_epoch`, the pipeline shall stop as the engine defines for that value.
- [ ] **NC-GYM-CARD-ENGINE-RUN-015** — Where the caller of `assemble` gives an operator wrapper, the pipeline shall run at each chain index `k` the operator the wrapper returns for `k` and the card year's operator at `k`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-016** — Where the caller of `assemble` gives a tick wrapper, `assemble` shall call it once with `Settlement` and register the handler it returns.
- [ ] **NC-GYM-CARD-ENGINE-RUN-017** — Where the caller of `assemble` gives no tick wrapper, `assemble` shall register `Settlement` as the tick handler.
- [ ] **NC-GYM-CARD-ENGINE-RUN-018** — `assemble` shall not itself open, create or lock any file.
- [ ] **NC-GYM-CARD-ENGINE-RUN-019** — When `assemble` is given a stream, manifest or savepoint image that `start` would refuse, it shall still return a pipeline, provided the engine's builder accepts the configuration.

## Start: the lock

- [ ] **NC-GYM-CARD-ENGINE-RUN-020** — If the run directory does not exist, then `start` shall refuse with exit code 66 without creating it.
- [ ] **NC-GYM-CARD-ENGINE-RUN-021** — When `start` is called on an existing run directory, it shall try to take an exclusive lock on the file `lock` in that directory before it performs any other check.
- [ ] **NC-GYM-CARD-ENGINE-RUN-022** — When the file `lock` does not exist in the run directory, `start` shall create it.
- [ ] **NC-GYM-CARD-ENGINE-RUN-023** — If another process holds the lock on the run directory's file `lock`, then `start` shall refuse with exit code 75 without waiting for the lock.
- [ ] **NC-GYM-CARD-ENGINE-RUN-024** — If taking the lock on the run directory's file `lock` fails for a reason other than another holder, then `start` shall refuse with exit code 74.
- [ ] **NC-GYM-CARD-ENGINE-RUN-025** — `start` shall hold the lock on the run directory's file `lock` until it returns.
- [ ] **NC-GYM-CARD-ENGINE-RUN-026** — When `start` returns, whether with an outcome or an error, it shall have released the lock on the run directory's file `lock`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-027** — `start` shall never remove the file `lock` from the run directory.
- [ ] **NC-GYM-CARD-ENGINE-RUN-028** — When a process is killed with `SIGKILL` while its `start` holds the lock on a run directory, a later `start` on that directory shall obtain the lock without any clean-up.

## Start: checks of options, manifest and stream

- [ ] **NC-GYM-CARD-ENGINE-RUN-029** — If the partition given to `start` does not split three operators into stages of at least one, then `start` shall refuse with exit code 64.
- [ ] **NC-GYM-CARD-ENGINE-RUN-030** — If the batch size given to `start` is outside the range the engine accepts, then `start` shall refuse with exit code 64.
- [ ] **NC-GYM-CARD-ENGINE-RUN-031** — If the ring capacity given to `start` is not one the engine accepts, then `start` shall refuse with exit code 64.
- [ ] **NC-GYM-CARD-ENGINE-RUN-032** — If the `stop_at_epoch` given to `start` is 0, then `start` shall refuse with exit code 64.
- [ ] **NC-GYM-CARD-ENGINE-RUN-033** — If `ingress.manifest` does not exist in the run directory, then `start` shall refuse with exit code 66.
- [ ] **NC-GYM-CARD-ENGINE-RUN-034** — If `ingress.bin` does not exist in the run directory, then `start` shall refuse with exit code 66.
- [ ] **NC-GYM-CARD-ENGINE-RUN-035** — If `ingress.manifest` does not parse under the grammar of `world-design.md` §6, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-036** — If the rules version in `ingress.manifest` is not the rules version of the running program, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-037** — If a run parameter in `ingress.manifest` is outside the values `rules-design.md` §2 accepts, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-038** — If the slot plan in `ingress.manifest` differs from the one `rules-design.md` §2.4 derives from the parameters in the same file, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-039** — If the length of `ingress.bin` differs from the length in `ingress.manifest`, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-040** — If the SHA-256 of `ingress.bin` differs from the one in `ingress.manifest`, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-041** — If the length of `ingress.bin` is not a multiple of 128 bytes, then `start` shall refuse with exit code 65, also when the length equals the manifest's.
- [ ] **NC-GYM-CARD-ENGINE-RUN-042** — If the last two records of `ingress.bin` do not have the `status_flag` values CHECKPOINT and END_OF_STREAM, in that order, then `start` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-043** — When the last two records of `ingress.bin` have the `status_flag` values CHECKPOINT and END_OF_STREAM but the host would reject the CHECKPOINT, `start` shall run the stream.
- [ ] **NC-GYM-CARD-ENGINE-RUN-044** — If reading a file during the start checks fails for a reason other than the file being absent, then `start` shall refuse with exit code 74.
- [ ] **NC-GYM-CARD-ENGINE-RUN-045** — If several start checks would fail, then `start` shall refuse with the exit code of the first in the order lock, topology and options, presence of `ingress.manifest` and `ingress.bin`, manifest content, length and SHA-256 of `ingress.bin`, end of the stream, savepoint images.
- [ ] **NC-GYM-CARD-ENGINE-RUN-046** — When `start` refuses at any check before the engine runs, every file that existed in the run directory shall have the bytes it had before the call.
- [ ] **NC-GYM-CARD-ENGINE-RUN-047** — When `start` refuses at any check before the engine runs, it shall have created no file in the run directory other than `lock`.

## Start: the image check `check_images`

- [ ] **NC-GYM-CARD-ENGINE-RUN-048** — When neither savepoint image file exists, `check_images` shall pass.
- [ ] **NC-GYM-CARD-ENGINE-RUN-049** — When savepoint image files exist and none passes `savepoint::validate_bytes`, `check_images` shall pass and leave the refusal to the engine.
- [ ] **NC-GYM-CARD-ENGINE-RUN-050** — If a valid savepoint image has a `slot_count` other than the manifest's, then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-051** — If a valid savepoint image has a profile other than `0x8020`, then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-052** — If a valid savepoint image has an `ingress_record_offset` of 0 or above the number of ingress records, then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-053** — If the ingress record at index `ingress_record_offset - 1` of a valid savepoint image has a `timestamp_ns` other than the image's `barrier_timestamp_ns`, then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-054** — If the `run_tag` in the WORLD slot of a valid savepoint image is neither 0 nor the `RUN_TAG` of the manifest, then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-055** — If the `run_tag` in the WORLD slot of a valid savepoint image is 0 (an image committed before the first accepted TICK), then `check_images` shall refuse with exit code 65.
- [ ] **NC-GYM-CARD-ENGINE-RUN-056** — When `check_images` refuses an image whose `run_tag` is 0, its message shall name the recovery: removing `sp.a`, `sp.b` and the record of commits beside them, after which the run starts from the first record.
- [ ] **NC-GYM-CARD-ENGINE-RUN-057** — If two savepoint images are valid and the one with the lower epoch fails a check of `check_images`, then `check_images` shall refuse with exit code 65, also when the one with the higher epoch passes.
- [ ] **NC-GYM-CARD-ENGINE-RUN-058** — `check_images` shall read each existing savepoint image file exactly once.
- [ ] **NC-GYM-CARD-ENGINE-RUN-059** — `check_images` shall access savepoint image files only through the `Storage` it is given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-060** — `check_images` shall read ingress records only through the `Source` it is given.
- [ ] **NC-GYM-CARD-ENGINE-RUN-061** — `check_images` shall write, create, rename and remove no file.
- [ ] **NC-GYM-CARD-ENGINE-RUN-062** — If reading a savepoint image through the given `Storage` fails for a reason other than the file being absent, then `check_images` shall refuse with exit code 74.
- [ ] **NC-GYM-CARD-ENGINE-RUN-063** — When `start` reaches its last start check, it shall apply `check_images` to the images `sp.a` and `sp.b` of the run directory.

## Start: running

- [ ] **NC-GYM-CARD-ENGINE-RUN-064** — `start` shall use `sp` in the run directory as the savepoint base.
- [ ] **NC-GYM-CARD-ENGINE-RUN-065** — `start` shall use `egress.bin` and `dlq.bin` in the run directory as the egress and dead-letter sinks.
- [ ] **NC-GYM-CARD-ENGINE-RUN-066** — When every start check has passed, `start` shall create `egress.bin` and `dlq.bin` where they are missing, before the engine processes a record.
- [ ] **NC-GYM-CARD-ENGINE-RUN-067** — When `start` has created or found both sink files, it shall sync the run directory before the engine processes a record.
- [ ] **NC-GYM-CARD-ENGINE-RUN-068** — `start` shall build its pipeline by calling `assemble`.
- [ ] **NC-GYM-CARD-ENGINE-RUN-069** — Where the caller of `start` gives a wrapper for the source, a sink or the storage, the engine shall use the seam that wrapper returns.
- [ ] **NC-GYM-CARD-ENGINE-RUN-070** — No seam returned by a caller's wrapper shall receive a call from `start` before the engine's restore begins.
- [ ] **NC-GYM-CARD-ENGINE-RUN-071** — When no savepoint image file exists in the run directory, `start` shall run the stream from its first record.
- [ ] **NC-GYM-CARD-ENGINE-RUN-072** — When the images in a run directory pass `check_images`, `start` shall resume from them also when the partition, batch size or ring capacity differs from that of the run that wrote them.
- [ ] **NC-GYM-CARD-ENGINE-RUN-073** — If savepoint image files exist in the run directory and none is valid, then `start` shall return the engine's `NC-E-SAVEPOINT-INVALID` (exit code 65).
- [ ] **NC-GYM-CARD-ENGINE-RUN-074** — If two valid savepoint images in the run directory have the same epoch, then `start` shall return the engine's `NC-E-INVARIANT` (exit code 70).

## Outcome: resume point

- [ ] **NC-GYM-CARD-ENGINE-RUN-075** — When the engine restores a savepoint image, the outcome of `start` shall say that the run resumed.
- [ ] **NC-GYM-CARD-ENGINE-RUN-076** — When the engine restores no savepoint image, the outcome of `start` shall say that the run started fresh, with epoch 0 and first record 0.
- [ ] **NC-GYM-CARD-ENGINE-RUN-077** — When the engine restores a savepoint image, the outcome's first record shall be the target of the last `seek` the engine made on the source before it pulled the first record to process.
- [ ] **NC-GYM-CARD-ENGINE-RUN-078** — When the engine restores a savepoint image, the outcome's resume epoch shall be the `sequence_id` of the CHECKPOINT record the engine read from the source during the restore.
- [ ] **NC-GYM-CARD-ENGINE-RUN-079** — When the engine returns success, the outcome of `start` shall contain the engine's `RunReport` unchanged.

## Outcome: verdict

- [ ] **NC-GYM-CARD-ENGINE-RUN-080** — If a run without `stop_at_epoch` stops for a reason other than END_OF_STREAM, then the verdict of `start` shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-081** — If, in a run without `stop_at_epoch`, the outcome's first record plus `records_in` differs from the number of records in `ingress.bin`, then the verdict of `start` shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-082** — If, after a run without `stop_at_epoch`, the `ingress_record_offset` of the newest valid savepoint image differs from the number of records in `ingress.bin` less one, then the verdict of `start` shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-083** — If no valid savepoint image exists after a run without `stop_at_epoch`, then the verdict of `start` shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-084** — If a run given `stop_at_epoch` `e` stops for a reason other than `StopAtEpoch(g)` with `g >= e`, then the verdict of `start` shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-085** — When a run given `stop_at_epoch` `e` stops with `StopAtEpoch(g)`, `g >= e`, the verdict of `start` shall not fail for the records of `ingress.bin` left unread or uncommitted.
- [ ] **NC-GYM-CARD-ENGINE-RUN-086** — If the caller of `start` gives an expected last epoch that differs from `last_epoch` in the `RunReport`, then the verdict shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-087** — If the caller of `start` gives an expected number of egress records that differs from the number of records in `egress.bin` at the end of the run, then the verdict shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-088** — If the caller of `start` gives an expected number of dead letters that differs from the number of records in `dlq.bin` at the end of the run, then the verdict shall be a failure.
- [ ] **NC-GYM-CARD-ENGINE-RUN-089** — Where the caller of `start` does not give an expected value, the verdict shall not depend on the quantity that value describes, except through the checks `start` makes without expectations.
- [ ] **NC-GYM-CARD-ENGINE-RUN-090** — When the verdict of `start` is a failure, it shall list every end check that failed.
- [ ] **NC-GYM-CARD-ENGINE-RUN-091** — When the verdict of `start` is a failure, it shall give for each failed end check the value required and the value found.
- [ ] **NC-GYM-CARD-ENGINE-RUN-092** — When the engine returns success and an end check fails, `start` shall return an outcome with a failed verdict and not an error.
- [ ] **NC-GYM-CARD-ENGINE-RUN-093** — `start` shall write nothing to standard output or standard error.

## Exit codes of a run

- [ ] **NC-GYM-CARD-ENGINE-RUN-094** — When `start` returns an outcome whose verdict is a pass and no check of the command itself fails, `card-year run` shall exit with code 0.
- [ ] **NC-GYM-CARD-ENGINE-RUN-095** — When `start` returns an outcome whose verdict is a failure, `card-year run` shall exit with code 1.
- [ ] **NC-GYM-CARD-ENGINE-RUN-096** — When the engine returns an error during `start`, `start` shall return that error with the exit code the engine assigns to it.
- [ ] **NC-GYM-CARD-ENGINE-RUN-097** — When `start` returns an error, `card-year run` shall exit with the exit code that error carries.
