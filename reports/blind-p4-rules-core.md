# Blind reading: rules-specs.md, facets AUTH, SETTLE, STMT, INV

## Counts
- Lines read for forks: AUTH 47, SETTLE 55, STMT 34, INV 28 (164). WIRE read for names, offsets and checks only.
- Forks: 2. One leaves a different byte in a slot (F1); one is about which table is compared (F2).
- Contradictions between lines: 0 found.
- Method: a second build tried for each line, then a small literal model of the rules (Python, scratch only)
  run on 6,000 random hostile streams, with most of V1 to V17 checked after every record: no violation.
  Limits: A = 2, N <= 40. The model is ONE reading, so it shows that the lines agree with each other, not
  that no other reading exists. It did not check V13, V18, `settled_s`, `purchase_count`, `cycle_index`,
  statement `status` or `dom(due_day)`; those I checked by reading only.

## Forks

### F1. `APPROVAL.flags` when the approval arrives after the clearing was posted
Lines: SETTLE-031, SETTLE-046, SETTLE-039/042, INV-011, WIRE-111.
Quoted: 031 "shall leave its `state` and its `APPROVAL.hold` ... unchanged at every settlement step, also when
its `AUTH_RECORD` record or its `APPROVAL.response` arrives after it was cleared"; 046 "shall not post it again:
`posted` and the LEDGER slot do not change on its behalf". Neither names `flags` (byte 50). SETTLE-048 covers
`settled_s`. No line says that a settlement step changes nothing it is not told to change.
- Build 1: `flags` is written once, when the clearing posts. It stays 1 (`NO_APPROVAL`) for ever.
- Build 2: `flags` is derived at each step from response, legs and amounts. Once the response is 1 and the
  request is present, `NO_APPROVAL` is no longer true, so it becomes 0, or 2 when posted > request_amount.
  Every invariant accepts this: INV-011 is met (state 2, response 1, posted > request_amount, bit 0 clear).
- Shortest input (A=1, N=4, account 0 with issuer 1, request 0):
  1. ACCOUNT_OPEN limit 100
  2. CLEARING n=0, 50 cents
  3. TICK START_NS            -> state 2, posted 50, flags 1, response 0, open_to_buy 50
  4. AUTH_DECIDE n=0, 20 cents -> approved, emitted
  5. AUTH_RECORD n=0, 20 cents
  6. TICK START_NS + 1        -> response 1; byte 50 is 1 in build 1, 2 in build 2
  With 50 cents in steps 4 and 5, byte 50 is 1 against 0.
- Same silence, same cure: state 3 with a later clearing is decided (SETTLE-044); a posted slot whose late
  response is 2, 3, 4 or 15 gives 1 in both builds.
- Would an implementer notice? Guess: most take build 1 without noticing a choice. Low likelihood, but a
  hostile stream with the clearing first hits it directly.
- Cure: add `flags` to SETTLE-046 ("`posted`, `flags` and the LEDGER slot do not change"), or one general line:
  "an effective TICK changes no byte that no SETTLE or STMT line names for it".

### F2. "The same final table"
Line: INV-028, "shall produce the same final table, egress and dead letters, byte for byte".
"Final table" is not defined. WIRE-059 commits only at an accepted CHECKPOINT; WIRE-061 says END_OF_STREAM
leaves slots unchanged and does not say whether it commits.
- Build 1: the final table is the last committed one.
- Build 2: the final table is the table after the last record, committed or not.
- Shortest input: ACCOUNT_OPEN, END_OF_STREAM. Build 1 has no table (or all zeros); build 2 has AUTH byte 0 = 1.
- Would an implementer notice? Guess: yes when writing the output file, but they would choose, not ask.
  It does no harm if the comparison is made only at barriers, as INV-025 and INV-027 do.
- Cure: "the same table at every later barrier", or define the final table.

## Tried and closed: second builds the text rules out
Listed because the dispatch named them; no change is needed.
- Window of a record: stream order between effective TICKs, not timestamp (SETTLE-010). An ignored TICK ends
  no window (SETTLE-005).
- Decision log: below base (AUTH-008), entries 0 to 15 (AUTH-013/015), 16 and beyond (AUTH-010/011). A jump of
  `window_next` makes every skipped number `UNLOGGED` (SETTLE-013/014); a later AUTH_DECIDE for one is dropped.
- Two requests in one window: the second sees the first's `holds_window` (AUTH-027/028, "values before this
  record"); equality approves.
- Decision priority: issuer, then not open, then funds (AUTH-025 to 028).
- Account not open: decisions are logged with 3 or 4 (AUTH-023); clearings post (SETTLE-033 to 035); open-to-buy
  is recomputed and may be negative (SETTLE-050); the later opening adds the limit (AUTH-004); no cycle closes
  (STMT-006).
- Second AUTH_RECORD, second CLEARING, second ACCOUNT_OPEN: no byte changes (AUTH-039, 046, 006).
- Clearing in the same window as its request: confirm runs before post (SETTLE-023/024/026), so an approved one
  ends CLEARED with flags 0 or 2, a declined one ends DECLINED with flags 1.
- Clearing before its request, in an earlier window: CLEARED with flags 1, and no hold later (SETTLE-031).
- Approved decision whose AUTH_RECORD is missing: a clearing gives flags 1 (SETTLE-028, 041, 042).
- `recon_breaks`: values before the step, bit 0 of `legs` whichever window set it (SETTLE-017); at most 1 per
  account per step; wraps (WIRE-021).
- Order of accounts: no line reads another account's slots, so it cannot be seen.
- Posting before cycle close, close before open-to-buy: SETTLE-009, STMT-025.
- Several closed days: ascending, all purchases in the first statement, one `cut_day` for all (STMT-004, 022, 026).
- Opening in the window that closes past days: those cycles close (STMT-008).
- First TICK later than START_NS: closes days from START_DAY (STMT-001). TICK at END_NS is effective; records
  after it are accepted, change their own slot and are never settled.
- Due date: `u >= cut_day + 21`, equality included, `e` always in 1 to 28, so no month lacks the day. I computed
  STMT-032 for every closing day from 1 to 63,660: only 23, 24, 25 and 26 occur.
- Widths: `window_next` <= 65,535, `cycle_purchase_count` <= N, `holds_window` <= 1,599,999,984 and
  `cycles_closed` <= C all fit. The WORLD counters wrap (SETTLE-004/008, WIRE-021).
- Worked examples SETTLE-051 to 055, STMT-033/034: slot ids, seconds, days and counts agree with the rules.

## Terms used without definition, values never stated
- "window" (SETTLE-030, STMT-008): never defined; SETTLE-010 gives it in effect.
- "reaches an approval" (SETTLE-023 on): which approvals a step reaches is not said. All N of every account is
  the only safe reading; a build that skips approvals must give the same bytes.
- "final table" (INV-028): F2.
- "a checker of the card year's invariants" (INV-019/020): what it prints or returns on a violation is not said.

## What I would have asked before starting
1. Is `flags` frozen once a clearing has posted, and is there a general "nothing else changes" rule for a TICK?
2. Is the table compared only at barriers, or also at the end of the stream after the last CHECKPOINT?
3. What must the invariant checker output, so that two checkers can be compared?
