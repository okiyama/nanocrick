# FORKS: places where the text admits two readings or leaves a case undefined (model A)

Written from `rules-design.md`, `rules-specs.md` and the permitted parts of the other documents, before any output of the
pipeline was looked at. "Impl." is the reading `oracle.py` implements.

## Of the rules

| # | Place | Reading 1 | Reading 2 | Impl. |
|---|---|---|---|---|
| R1 | §6.1 step 1: is `run_tag` written by an *ignored* TICK? | Yes: step 1 stands before the test of step 2 (`SETTLE-001`, `-005`) | No: "`ticks_ignored += 1` and nothing else happens" | 1. The specs say it outright; the design's sentence alone would allow 2 |
| R2 | §6.2 step 2: is `legs` bit 0 read as at the end of the window, or only for legs that arrived in the same window? | As the slot stands at the step | Only a leg of this window | 1. An `AUTH_RECORD` that arrived in an earlier window than its `AUTH_DECIDE` counts |
| R3 | §6.2 step 1 when `window_next` jumped far ahead (a number beyond the log) | Every number from `B` to `X − 1` gets a code, also slots no record ever addressed | Only slots with a leg | 1 (`SETTLE-015`) |
| R4 | §6.3: is an approval that the step declines and that has a clearing given `settled_s` and `NO_APPROVAL` in one step? | Yes, both rules apply in turn | Declined now, posted at the next step | 1: "each applies at most once per step", post sees what confirm left |
| R5 | §6.3, `CLEARED` with `NO_APPROVAL`, whose `AUTH_RECORD` or decision comes later: does `response` still change? | Yes; only `state`, `flags`, `hold` are frozen | A final approval is frozen altogether | 1 (`SETTLE-015`, `-031`) |
| R6 | §6.4: `status`, `cycle_day` of an account opened in the closing window | Read at the step: takes part in every closed day | Only in days from its opening | 1, stated in the text |
| R7 | §6.4 `cut_day` when one step closes several days | `S / DAY_NS` for all | `d + 1` for each | 1, stated |
| R8 | §6.4 `due_day`: 21 days counted from `cut_day` or `closing_day` | `cut_day` | `closing_day` | 1, stated |
| R9 | §6.5 due test with several closed days: is `cycle_payments` the value after a cycle close of an earlier day of the same step? | The value when day `d` is processed | The value at the start of the step | 1: "with `cycles_closed` as it stands when the day is processed", order due test then close per day |
| R10 | §6.5: a payment credited by the late step that closes several cycles, for the due test of a later day of that step | Counts only until the first close of the step zeroes `cycle_payments` | Counts for every due day of the step | 1. Cannot be reached: a statement cut by the step has its due day 21 days after the step |
| R11 | §6.5 a statement whose due day is on or after its own next cycle close | Never tested: only the *last* statement is looked at | Every uncovered statement is tested | 1, stated (`STMT-049`) |
| R12 | §6.4: `cycles_closed > C`, or `past_due` other than 0 and 1 | outside the rules | - | The program stops with an error. No stream leads there |
| R13 | §3.3 checks 6 to 8 against §3.4: a data record without CRC, with a bad `domain_id` | Reason 8, `0xFF` | Reason 11, op 0 | 1: host checks come first |
| R14 | §3.3 check 1 against an unknown status with a bad CRC | 4 | 2 | 1, by order |
| R15 | §3.3 check 5: a CHECKPOINT with `sequence_id` 0 before any other | Reason 9: "0 before the first", not greater | accepted | 1 |
| R16 | §3.4 test 5: "`1 <= primary_value`" on the signed value | signed | unsigned | 1, both reject alike |
| R17 | §2.2 stored second of a leg stamped on `OPEN_NS` or of a leg stamped before the window it stands in | exactly the formula, position ignored | - | formula |
| R18 | §6.1 step 3.3: `open_to_buy` of an account that is not open | Written: `0 − posted − holds` | left at 0 | 1 (`SETTLE-050`) |
| R19 | §3.3 end of the input: partial record without END_OF_STREAM | Apply the complete ones, then fail | Refuse before the first record | 1; exit status 65 after the files are written |
| R20 | §3.5 dead letters: is the CRC of a record without `CRC_PRESENT` or with damage touched? | Never | - | bytes 45 to 47 only |

R4, R9 and R12 are where a reader who has only the design could go wrong. No case was found in which the specs themselves
allow two outcomes for a stream.

## Of the formats around the rules (documents I may read do not state them)

| # | Gap | What the permitted text says | What I implement |
|---|---|---|---|
| F1 | **How `RUN_TAG` is derived from the manifest.** The rules send the reader to `engine-design.md` §5.2, which I may not read | "derived from its manifest"; any `u64` but 0; "the run tag from the manifest's hash" (proof-design §9.3); the stream identity is the SHA-256 of the manifest | First guess: the first eight bytes of the stream identity, little-endian, and 1 if that is 0. This cannot be derived from the text. The other guesses are the same bytes big-endian and the last eight bytes. If the guess fails it goes into `DISAGREEMENTS.md` as a gap, not as a rule |
| F2 | **Byte layout of the 128-byte savepoint header.** state-design §4 names `NCSVPT.cpy`, which I may not read | Magic, the fields and their values, `slab_write_offset` at 104, reserved 112 to 123, `header_crc32` at 124, and a known-answer vector for the CRC | The layout that reproduces the known-answer CRC (searched for by `scratch/header_search2.py`, from the text alone): one hit in some 65 million candidates of 2^32 CRC values, and a natural one. The vector cannot tell `layout_version` from `profile_id` (both 1) nor the egress from the dead-letter cursor (both 0); I take the order in which the text names them |
| F3 | `profile_id` of the export | `0x8020` (`card-year-design.md` §4) | that |
| F4 | Cursors in the header | ingress = position of the barrier record plus one; egress and dead letters = counts at the barrier (proof-design §9.2); barrier timestamp = the CHECKPOINT's | that; `slab_write_offset` 0, since the source is a plain file |
| F5 | Digest of a stream with records after its last accepted CHECKPOINT, or without any | Whole sinks and the export of the last epoch | that; without an accepted CHECKPOINT there is no export and no digest is printed |

(Written after the comparisons; everything above stood before them, see `scratch/FORKS-before-any-output.md`.) The
pipeline follows the implemented reading in every row a stream can reach. F1 and F2 held as guessed.
