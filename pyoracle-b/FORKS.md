# Forks of the rules text, as model B read them

Written before any output of the pipeline was looked at. Sources: `rules-design.md` ("RD"), `rules-specs.md`
("RS"), `proof-design.md` §4 and §9, `world-design.md` §6, `state-design.md` §4, `card-year-design.md`.
"Fork" = two readings or an undefined case. "Settled" = RD alone could be read two ways, but another sentence
excludes one; listed because a program written from RD alone could go wrong there.

## Open forks

**F1. How `RUN_TAG` follows from the manifest.** RD §2.1 says "derived from its manifest" and points at the engine
leaf, which I may not read. `world-design.md` §6.3 gives the stream identity (SHA-256 of the manifest file);
`proof-design.md` says the manifest's hash "is the run tag in the export". A `u64` out of 32 bytes: (a) the first
eight bytes, little-endian; (b) the first eight, big-endian; (c) the last eight, or a fold.
*Implemented:* (a), because RD §1.1 says "all integers are little-endian". A tag of 0 is refused (WIRE-006); what
the derivation does when the eight bytes are 0 is not stated in what I may read.

**F2. Layout of the 128-byte savepoint header.** `state-design.md` §4 fixes the regions, the padding, the Merkle
trailer, `slab_write_offset` at 104..112, reserved 112..124 and the CRC at 124..128, and names the other fields
without offsets (it refers to a copybook). *Implemented:* the fields in the order in which the text checks and
names them, to be confirmed against the known-answer header CRC `0xc902d889` in the same document. This is a file
container, not a rule: a difference in it is reported apart from differences in slots.

**F3. Records after the last CHECKPOINT.** RD §3.3: only an accepted CHECKPOINT commits a table; RD §9 says later
records "would reach egress and no savepoint". (a) `egress.bin` and `dlq.bin` hold everything up to
END_OF_STREAM or the end of input; (b) they are cut at the last barrier. *Implemented:* (a), the literal text of
WIRE-088, WIRE-092, WIRE-119.

**F4. A stream without an accepted CHECKPOINT.** There is no table to export and the digest is not defined
(`proof-design.md` §4 needs an epoch `E`). *Implemented:* no export and no digest; the sinks are still written.

**F5. A partial record at the end.** RD §3.3 allows two behaviours: apply all complete records and fail, or refuse
before the first record. *Implemented:* the first; exit status 1 after writing the outputs. Trailing bytes after an
accepted END_OF_STREAM are no failure (WIRE-120).

**F6. A table with `cycles_closed > C`, or `past_due` other than 0 and 1 at a cycle close.** Declared outside the
rules (RD §6.4). No stream leads there. *Implemented:* the program stops with an assertion.

## Settled by a second sentence

**S1. Window of a request whose entry stands above `window_next`.** RD §6.2 step 2 counts "all 16 log entries",
"also when `B + i` is not below `X`", step 1 stops at `X − 1`. No stream makes such an entry.

**S2. Does `T` (the reconciliation) need the `AUTH_RECORD` leg to have arrived in this window?** RD §6.2 step 2 asks
only that `legs` bit 0 is set, so a leg from an earlier window counts too (SETTLE-017). One that comes later
gives a break now and none later, since the log is cleared.

**S3. Are the 16 entries read before or after step 1 writes responses?** Different fields; no effect.

**S4. Confirm and post in one step.** Post sees what confirm left (RD §6.3, SETTLE-056): a request and its
clearing in one window end `CLEARED`, `hold` 0, `confirmed_holds` unchanged on balance. `OVER_CLEARED` compares
with `request_amount`; `hold` would be the same number.

**S5. `settled_s` when only `response` changes.** Unchanged (SETTLE-048), although RD §4.6 says "last changed
`state` or `posted`", which agrees.

**S6. A late decision or record for an approval that is already `CLEARED` with `NO_APPROVAL`.** `response` is still
written (SETTLE-015), state, flags, hold and `settled_s` stay (SETTLE-031, SETTLE-048).

**S7. `UNLOGGED` for a request whose `AUTH_DECIDE` never arrives while a higher number does.** Yes, every number in
`B ..= X − 1` (SETTLE-013), also a slot no record has reached. A decision that arrives afterwards finds
`n < window_base`.

**S8. The due test and `AUTH.status`.** RD §6.5 names no status; only `cycles_closed >= 1` counts. An account with a
statement is open anyway.

**S9. Several days closed by one step.** Day by day: due tests of all accounts, then closes (SETTLE-009). `cut_day`
is `S / DAY_NS` for all, so a statement cut in the step is never tested in the step.

**S10. `open_to_buy` of an account that is not open.** Written at every effective TICK (SETTLE-050), so it can be
negative before the opening; the opening then adds the limit (AUTH-004).

**S11. The first accepted TICK is ignored.** `run_tag` is written all the same (SETTLE-001), and `last_settle_ns`
stays 0, so `p` is still `START_NS` at the next one.

**S12. A data record without `CRC_PRESENT`.** Reason 11, but only after all host checks: with a wrong layout or slot
it is 6, 7 or 8 (WIRE-068, "passes every host check").

**S13. `PAYMENT` at version 1 with `domain_id >= slot_count`.** Reason 8 before reason 11 (WIRE-041, WIRE-129).

**S14. Host check 1 when `CRC_PRESENT` is clear but bits 1 to 7 are not.** Check 1 passes, check 3 fails: reason 5.

**S15. Version 1 and `due_day`.** `due_day` carries no "version 2" mark, so version 1 writes it too.

**S16. The range of data timestamps is `[OPEN_NS, END_NS)` but a TICK may be stamped `END_NS`** (RD §3.4, §6.1).

**S17. `proof-design.md` section numbers.** The brief says the digest is §3; the text has it in §4. The one
definition there is is used.

## What the data said afterwards

Added after the comparison; nothing above was changed.

- **F1** is (a): the run tag of every compared table is the first eight bytes of the manifest's SHA-256, little-endian.
  The rules leaf alone does not say so; the sentence lies in the engine leaf, which I did not open. A search of mine did print
  five lines of `engine-design.md` before this file was written, one of which says that `RUN_TAG` is a hash of the
  manifest, as `proof-design.md` does too; none says which bytes.
- **F2.** My guess of the order was not right (the root stands between the cursors and the barrier time, and the
  profile among the 16-bit fields). The offsets were read from the first 128 bytes of one image, before any slot was
  looked at, and confirmed by the known-answer header CRC. No permitted text gives them.
- **F3** is (a).
- **F4** was reached by three random streams that end before their first CHECKPOINT: the pipeline too writes both sinks,
  no image and no digest. **F5** and **F6** were not reached: `card-year run` refuses a stream that
  does not end in a CHECKPOINT and an END_OF_STREAM.
- `power.py` turns 60 other readings of single rules into variants of `oracle.py`. 56 of them give another result on
  at least one compared stream. The other four cannot differ on any stream: an unreceived leg has amount 0; an unopened
  account has cycle day 0; RD §6.5 says no stream shows the order of due test and close; an address that agrees
  only modulo 2^32 already fails the slot test.
