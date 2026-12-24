# Blind reading: rules-specs.md, facet WIRE (WIRE-001 to WIRE-114)

## Counts
- Lines read: 114 WIRE lines; the other facets for context only.
- Forks: 8. One changes whether a record is accepted (F1), one changes which table is compared (F2),
  five concern the run's surroundings (F3 to F5, F7, F8), one is a contradiction that breaks a test (F6).
- Forks in offsets, widths, signedness, byte order, CRC coverage or reason-code order: 0 found.
- Known-answer record: assembled from the lines with a script. All 128 bytes match WIRE-098,
  `0x981BC068` (099) and `0x09C70499` (100) match. Facts inferred on the way are listed below.

## Forks

### F1. `..` next to `..=`: is the last APPROVAL slot valid? (WIRE-072, 078)
Quoted: "not an APPROVAL slot (`1 + 2A + A × C .. slot_count − 1`)"; WIRE-071 and 077 write "`1 ..= A`".
- Build 1: `..` includes its end; the last valid id is `slot_count − 1`.
- Build 2: the file uses `..=` for inclusive ranges, so `..` excludes its end, as in Rust; the last
  valid id is `slot_count − 2`.
- Input: `A = 2, C = 1, N = 4` (`slot_count = 15`), an otherwise valid `AUTH_RECORD` with `domain_id =
  approval_slot = 14`, account slot 2. Build 1 accepts it; build 2 dead-letters it with reason 11.
- WIRE-029 and 030 settle it for build 1 (`approval(1, 3) = 14`), but 026 to 029 use the same `..`
  ("for `n` in `0 .. N − 1`"), so a reader must do the arithmetic to see it.
- Noticed? (guess) Often, but only by a test that uses the last request of the last account.
- Repair: write `..=` in WIRE-026 to 029, 072, 078.

### F2. Is a table committed when the stream ends? (WIRE-059, 061, 063, 065)
Quoted: "When a CHECKPOINT is accepted, the card year shall commit the table"; for END_OF_STREAM only
"leave every slot unchanged"; for end of input only "end the run". INV-028 compares "the same final table".
- Build 1: only a CHECKPOINT commits; records after the last one are in no stored table.
- Build 2: the end of the run also writes the table out, as the "final table".
- Input: ACCOUNT_OPEN, CHECKPOINT 1, TICK, END_OF_STREAM. Build 1's last stored table has a zero WORLD
  slot; build 2's has `run_tag`, `last_settle_ns` and `windows_settled = 1`.
- Noticed? (guess) Only when the two teams compare final tables; each build is consistent on its own.
- Repair: say whether the end of a run commits, and define "final table".

### F3. What "report it as truncated" is (WIRE-066)
Quoted: "the program that reads the input shall report it as truncated".
- Build 1: message on stderr, exit status 0, since every complete record was applied.
- Build 2: non-zero exit status.
- Input: one valid record followed by 1 byte. Egress, dead letters and slots agree; exit status differs.
- Noticed? (guess) Yes, as soon as a common harness checks exit status.

### F4. What a refusal leaves behind (WIRE-001 to 007, 009)
Quoted: "shall refuse the run", "before it applies any record".
- Build 1: checks parameters first; no output file is created or touched.
- Build 2: opens (creates or truncates) the egress and dead-letter files, then checks and exits.
- Input: `RUN_TAG = 0` with an egress file left by an earlier run. Build 1 keeps it, build 2 empties it.
  The exit status and message are also unstated.
- Noticed? (guess) Rarely.

### F5. RUN_TAG when it is not given (WIRE-006, 011)
Quoted: "default run parameters shall be `A = 1,000` ... and `I = 4`": five of the six parameters.
- Build 1: a run without `RUN_TAG` is refused (missing, or defaulted to 0 and refused by 006).
- Build 2: a non-zero default such as 1 is chosen and the run goes ahead.
- Input: a run with no parameters given. Build 1 refuses; build 2 writes 1 into WORLD bytes 0 to 7 at
  the first accepted TICK.
- Noticed? (guess) Yes, at the first run with defaults; the value itself would differ silently.

### F6. The timestamp exception omits the egress CRC (WIRE-017 against 094; also 018)
Quoted (017): "the same output ... except for the timestamp itself in egress and the APPROVAL fields".
- Build 1: a test masks egress bytes 8 to 15 only, as 017 says.
- Build 2: a test masks bytes 8 to 15 and 40 to 43.
- Input: the record of WIRE-098 and the same record 1 ns later (byte 8 `00` to `01`, input CRC redone),
  both approved. The egress CRC changes from `0x09C70499` to `0x98C9EA58`, as 094 requires, so a correct
  program fails build 1's test.
- WIRE-018 ("the same effect, whatever its `sequence_id`") has no exception at all, though egress bytes
  0 to 7 and 40 to 43 differ. It reads correctly only if "effect" means slots, as WIRE-019 says for TICK.
- Implementations should agree, because 094 is explicit; the tests are what fork.
- Noticed? (guess) Yes, when the test first fails.

### F7. The form of the three outputs (WIRE-059, 088, 091, 092, 095)
Quoted: "exactly one 128-byte egress record", "append the record to the dead letters", "commit the table".
- Build 1: egress and dead letters are bare concatenations of 128-byte records; a table is
  `slot_count × 64` bytes in slot order.
- Build 2: a file header, or a table file with a header holding epoch and parameters.
- Input: any stream with one CHECKPOINT; a byte comparison of the files fails at byte 0.
- The file may leave this to another document on purpose, but it does not name one.
- Noticed? (guess) Yes, at the first comparison.

### F8. Where the rules version appears (WIRE-013)
Quoted: "The card year's rules version shall be 1."
- Build 1: a constant in the source, written nowhere. Build 2: printed, or stored with the table.
- Input: any run. No slot or record field holds the version, so a slot comparison cannot differ; only
  build 2's extra output does. The line cannot be tested as written.
- Noticed? (guess) No.

## Facts inferred while assembling the record of WIRE-098
- `CRC_PRESENT` (WIRE-083, 098) is never defined as bit 0 of `record_flags`. WIRE-068 and 083 together
  imply it, and byte 44 = `01` confirms it.
- `status_flag = 0x01` and `layout_id = 0xA0` are not in the prose of WIRE-098. They follow from
  WIRE-049 to 051 and 068.
- `domain_id = 42`, zero `secondary_value`, zero bytes 45 to 63: from WIRE-046, 074, 080.
- "Reflected polynomial `0x04C11DB7`" (WIRE-034): this is the normal form, processed bit-reflected; the
  reflected constant is `0xEDB88320`. A literal reader could go wrong, but 099 catches it.
- The request time is 2028-01-01T09:30:00Z, inside the range.

## Checked, no fork found
- Several failures at once: 041 fixes the host order; every application failure is reason 11, index 0.
- A data record with bit 0 clear: no CRC check, later host checks first, then reason 11.
- A foreign layout with `domain_id >= slot_count`: 7, not 8. CHECKPOINT `sequence_id = 0`: 9.
- Dead letter: original CRC and flags kept, only bytes 45 to 47 rewritten. Egress: CRC recomputed.
- Timestamps: `OPEN_NS` accepted, `END_NS` rejected for data; a TICK at `END_NS` is effective.
- Overflow at parameter limits: `END_NS` at most 5.50e18 (below 2^63); stored seconds at most
  316,310,400; `holds_window` at most 1,599,999,984; `window_next` at most 65,535. All fit.
- WORLD `run_tag` is 0 at a CHECKPOINT before the first accepted TICK (101, 114, SETTLE-001).

## Terms used without a definition, values never stated
- `CRC_PRESENT`; "the slice" (011); "refuse"; "report"; "commit"; "final table"; "effect" (017 to 019).
- Default `RUN_TAG`; exit statuses; output file framing; how parameters reach the program.

## What I would have asked before starting
1. Is every `a .. b` in this file inclusive of `b`?
2. Does the end of a run commit a table, and what are the exact bytes of the table, egress and dead-letter files?
3. What do refusal and truncation look like from outside (exit status, files touched), and what is the default `RUN_TAG`?
