# Inspection: `rules/rules-specs.md` (NC-GYM-CARD-RULES), Phase 3

Files as of 2026-12-23 22:32 (both rules files), read 22:35 to 22:40.

**278 lines (WIRE 114, AUTH 47, SETTLE 55, STMT 34, INV 28). 3 BLOCKING, 13 NON-BLOCKING, 4 FORKS.**

None of the three blocking findings makes the operative lines give a wrong byte. Two are lines that a correct
implementation cannot satisfy as written, because another line contradicts them. One is a disagreement with the
proof leaf about what the oracle must satisfy.

A model written from the specs file alone, before the design was opened, reproduces the known-answer record, both
CRCs and every value of the worked example. No fact had to be fetched from the design. It then agreed with the
earlier model, written from the design, on 4,000 random streams.

Short names below drop the prefix `NC-GYM-CARD-RULES-`.

## BLOCKING

**B1. STMT-025 contradicts STMT-026 when one step closes two cycles of an account.**
STMT-025: "When a cycle closes ... shall include in `STATEMENT.purchases` ... and `STATEMENT.new_balance` ... every
clearing that the same settlement step has posted". It has no exception. STMT-026 says that when one step closes more
than one cycle, all purchases go to the first and the others get `purchases = 0`.
- Input: account open with cycle day 1; `CLEARING` of 100; the next effective TICK closes 1 January to 1 February.
  Statement 1 must hold `purchases` 100 by STMT-025 and 0 by STMT-026.
- STMT-012, 018, 026, 027 and INV-003 all give 0, and so does design §6.4. STMT-025 is the wrong one.
- In 2,500 hostile streams a step closed 2 or more cycles of an account 250 times. In 144 of these STMT-025, read
  literally, was false.
- *Fix:* in STMT-025 write "When the first cycle that a settlement step closes for account `a` closes on day `d`", or
  limit the line to "`new_balance` of every statement, and `purchases` of the first statement, that the step cuts".

**B2. WIRE-017 contradicts WIRE-094: the egress CRC changes with the timestamp.**
WIRE-017: "the same effect and the same output whether its `timestamp_ns` ... is lower than, equal to or higher than
that of any other record, except for the timestamp itself in egress and the APPROVAL fields `request_s` and
`clearing_s`". WIRE-094 requires `record_crc32` over the egress record's own 128 bytes, timestamp included.
- Two runs that differ only in the timestamp of one approved `AUTH_DECIDE` (`START_NS` and `START_NS + 1`) differ in
  egress bytes 8 and 40 to 43. A test of WIRE-017 as written fails on a correct implementation.
- WIRE-018 has a milder form of this. "The same effect, whatever its `sequence_id`" is true of slots, but egress
  bytes 0 to 7 and 40 to 43 differ, and "effect" is not defined.
- *Fix:* WIRE-017: "except for `timestamp_ns` and `record_crc32` in egress and ...". WIRE-018: "the same effect on
  every slot and the same emission or dead-letter outcome".

**B3. The preamble says the oracle satisfies every line; the proof leaf gives it an interface that cannot.**
Preamble: "the nanocrick pipeline and the independent oracle each satisfy every line on their own". `proof-design.md`
§9.1 fixes the oracle as `Model::new / push / slot_count / slots` plus `record_crc`. `push` returns two flags and a
reason, and `compare` builds the sink files (§9.2, PROOF-217). Through that interface the oracle team cannot satisfy
or test these lines:

| Lines | Why |
|---|---|
| WIRE-065 to 067 | it never sees a partial record or an end of input |
| WIRE-088 to 095, 100 | it writes no egress or dead-letter record |
| WIRE-098 | it has no encoder |
| WIRE-013 | it exposes no rules version |
| INV-019, 020 | they are about an invariant checker, which is `proof::check` |
| INV-027, 028 | it has no batches, partitions, queues or resume |

- A team that takes the preamble at its word builds writers, an encoder and a checker that nobody calls, or stops to
  ask. The pipeline side does not satisfy INV-019 and INV-020 "on its own" either.
- *Fix:* replace the sentence by "The pipeline and the oracle each satisfy every line that their interface can show;
  the oracle's is `../proof/proof-design.md` §9.1. WIRE-065 to 067, 088 to 095, 098 and 100 bind whatever reads the
  stream and writes the records. INV-019 and INV-020 bind the checker. INV-027 and INV-028 bind the pipeline."

## NON-BLOCKING

**N1. WIRE-021 against SETTLE-014: `window_base + 16` wraps at `u16` if WIRE-021 is taken literally.** (Fork F1.)
WIRE-021: "every integer addition, subtraction and multiplication on slot fields with two's-complement wrapping at
the width of the field". SETTLE-014 tests "`window_base + 16 <= n < window_next`", and `window_base` is a `u16`.
- Input: `A = 1`, `N = 65,535`. `AUTH_DECIDE` for n = 10 (approved) and n = 65,529, TICK, `AUTH_DECIDE` for
  n = 65,534, TICK. Before the second TICK `window_base` is 65,530 and `window_next` is 65,535. At `u16` width the
  range starts at 10, so 65,525 stored responses become 15, that of request 10 included. With exact arithmetic the
  range is empty.
- SETTLE-016 forbids the first result, so the file does decide the case, but only for a reader who connects the two.
  The input needs `N > 65,519`; the slice has 256.
- The same literal reading of `n − window_base >= 16` in AUTH-010 also catches `n < window_base`. It is harmless
  there, because `window_next` is already at least `n + 1`.
- *Fix:* WIRE-021: "store every result with two's-complement wrapping at the width of the field it is stored in; the
  conditions in these lines compare exact integers". Or write SETTLE-014 with `n >= window_base` and
  `n − window_base >= 16`.

**N2. SETTLE-032 to 045: the order inside the post rule is not in the lines.**
Every line has the condition "`posted` ... is 0", and SETTLE-032 sets `posted`. SETTLE-036 subtracts the "whole
`hold`", and SETTLE-037 sets `hold` to 0. Applied one after another in file order, SETTLE-033 to 045 would never fire.
SETTLE-046 has the needed words ("before the step"); 032 to 045 do not. INV-001 and INV-002 expose a wrong reading.
*Fix:* one sentence at the head of the section: "The conditions and operands of SETTLE-032 to 045 are the values after
the confirm rule and before any effect of the post rule."

**N3. SETTLE-017 and 018 do not say when `window_base` and the log are read.** `holds_window` is "before the step";
`window_base + i` and "decision log entry `i`" are unqualified, while SETTLE-019 and 021 change both in the same step.
*Fix:* move "values before the step" so that it covers all three.

**N4. SETTLE-030 is false at the table when the clearing is already there.** "Shall create the hold for the full
`request_amount` ... at the effective TICK that ends the later window". Input: `AUTH_DECIDE` 200, TICK, `AUTH_RECORD`
300 and `CLEARING` 250, TICK. The table after the step has `hold` 0 and `state` 2, by SETTLE-037 and 038.
*Fix:* add "and no `CLEARING` for it has been accepted", or "before the post rule is applied to the same approval".

**N5. No line says where `n` and `a` of a payload leg come from.** AUTH-008 to 023 say "for request number `n`".
WIRE-031 gives the request number of a slot id, but nothing says the id is the record's `approval_slot`. Design §5.2
says it. An `AUTH_DECIDE` is addressed to an AUTH slot, so `domain_id` cannot give `n`, and only one reading is
possible. *Fix:* preamble: "the request number and account of a leg are those of its `approval_slot`".

**N6. No frame line for the settlement step.** SETTLE-016, 022, 048, 049 and STMT-015 say what some fields keep. No
line says that a step leaves STATEMENT slots and the LEDGER slot alone when no cycle closes and nothing is posted.
Design §4.5 "Written once ... never changed" is covered only by INV-018, between barriers.
*Fix:* "When an effective TICK is applied, the card year shall change no byte that no line of SETTLE or STMT changes."

**N7. "Accepted" is used in about 150 lines and defined in none.** The lines imply it (WIRE-052 to 055, 083). INV-014
to 016 and INV-019 turn on it. *Fix:* the definition of design §1.1 in the preamble.

**N8. WIRE-009 is weaker than design §2.1.** The line says "before it applies any record", the design "before it reads
a record". No slot or output can tell them apart. *Fix:* use one wording in both.

**N9. INV-028 leaves two points open.** "The same final table" is unclear for a stream with records after its last
CHECKPOINT (F3). "Resumed from a committed barrier" leaves out a run stopped before its first commit, which starts
again. *Fix:* "the same table at every later barrier", and "or started again when no barrier was committed".

**N10. Lines without a test of their own.** WIRE-020 ("without rounding or conversion"). WIRE-025 ("the only slot of
its kind"). The second half of SETTLE-003 ("no settlement period is a run parameter"). INV-021 ("shall be decidable").
STMT-029 and 030 (they define `e`, which STMT-031 defines again). STMT-010's "because" clause is a proof, not a
behaviour; its claim can be tested as a property over parameters. *Fix:* fold STMT-029 and 030 into STMT-031, and move
the reasons to the design.

**N11. Compound lines a test could half pass.** WIRE-033, 063 and 102 to 106; SETTLE-046, 051 to 053 and 055;
STMT-033 and 034; INV-003, 006, 008 to 011, 013, 015, 016 and 018. The INV preamble covers its own ("each is one
predicate"). The layout and example lines need a test that checks every named field.

**N12. EARS form.** SETTLE-051 to 055, STMT-033 and 034 ("With run parameters ...") and INV-001 to 018 ("At every
barrier ...") use none of the five patterns. "Where ..." and "While ..." would fit. INV-008, 009, 015 and 016 have
more than one "shall".

**N13. WIRE-109 allows 15 in "decision log entries", AUTH-031 forbids it there.** AUTH-031 is the stricter line and
holds. *Fix:* in WIRE-109, "15 `UNLOGGED` (in `APPROVAL.response` only)".

## FORKS

| # | Where | Reading A | Reading B | Input on which they differ |
|---|---|---|---|---|
| F1 | WIRE-021 with SETTLE-014 (N1) | `window_base + 16` is an exact integer | it wraps at `u16` | `N = 65,535`, `window_base` 65,530, `window_next` 65,535: no response is overwritten, or 65,525 are |
| F2 | STMT-025 with STMT-026 (B1) | the step's postings are in `purchases` of every statement the step cuts | of the first only | cycle day 1, `CLEARING` 100, one step over 1 January and 1 February: statement 1 `purchases` 100 or 0 |
| F3 | INV-028 "final table" (N9) | the table in memory when the input ends | the table committed at the last CHECKPOINT | a stream that ends `CHECKPOINT, ACCOUNT_OPEN, END_OF_STREAM`: AUTH slot open or zero |
| F4 | WIRE-017 "the same output" (B2) | all egress bytes but 8 to 15 are equal, CRC included | the CRC follows the timestamp (WIRE-094) | one approved `AUTH_DECIDE` at two timestamps: bytes 40 to 43 |

F2 and F4 have a second line that settles them. F1 is settled by SETTLE-016. F3 is not settled in the file.

## Coverage, design to specs

Every row of these tables has a line that says the same as the row:

| Design | Lines |
|---|---|
| §2.1 parameters and bounds, `C`, defaults | WIRE-001 to 013 |
| §2.2 day, `dom`, stored second; §2.3 cents, wrap, truncation, bounds | WIRE-014 to 024 |
| §2.4 five slot kinds, `slot_count`, inverse, issuer | WIRE-025 to 032, 007 |
| §3.1, 3.2 envelope, four kinds, two payloads | WIRE-033 to 040 |
| §3.3 eight checks, order, control records, end of input | WIRE-041 to 067 |
| §3.4 nine conditions | 1: 068. 2: 069. 3: 070. 4: 071, 072. 5: 073, 074. 6: 075. 7: 077 to 079. 8: 080, 081. 9: 076, 082. Accept: 083 to 085 |
| §3.5 output forms and order; §3.6 | WIRE-088 to 097; 098 to 100 |
| §4 every field of five slot kinds, and who writes it when | WIRE-101 to 114, INV-013 |
| §5.1 two rows; §5.2 four rows; §5.3 four codes and their order | AUTH-001 to 007; 008 to 024; 025 to 032 |
| §5.4 two rows; §5.5 two rows | AUTH-033 to 041; 042 to 047 |
| §6.1 effective, ignored, order; §6.2 three steps | SETTLE-001 to 011, 050; 012 to 022 |
| §6.3 confirm, two outcomes and neither; post, three states; `settled_s` | SETTLE-023 to 031; 032 to 046; 047 to 049 |
| §6.4 closed days, nine statement fields, three resets, due date | STMT-001 to 004; 005 to 028; 029 to 032 |
| §7 V1 to V18 and their scope; §8 | INV-001 to 024; 025 to 028 |

Without a line of their own:
- §4.3 "never below `window_base`" for `window_next`. It follows from AUTH-010, 017 and SETTLE-021. The engine relies
  on it (ENGINE-TICK-011 panics otherwise). An INV line would be useful.
- §10: intermediate states no example line pins: slot 1 after the opening, `windows_settled` 1 after the first TICK,
  log `0x1` after the first decision, `legs` 1 and 3, `request_amount`, `clearing_amount`, CHECKPOINT 2. The general
  lines determine them all.
- §3.3 "a rejected TICK is neither effective nor ignored". WIRE-056 implies it.

Specs to design: every line has a basis. INV-021 narrows "the run parameters" to `A`, `START_DAY`, `DAYS`, `N`; that
is correct, since no invariant of V1 to V13 needs `I` or `RUN_TAG`.

## Hostile inputs: does the file give exactly one outcome?

All were run through the model (`hostile.py`).

| Case | Outcome by the lines | One outcome? |
|---|---|---|
| Kind addressed to a slot of the wrong kind, WORLD, LEDGER and STATEMENT included | reason 11, op 0; `domain_id >= slot_count` is reason 8 | yes: 051, 071, 072 |
| `AUTH_DECIDE` repeated in the same window, other amount | nothing written, nothing emitted | yes: AUTH-013, 014 |
| Repeated in a later window | nothing | yes: AUTH-008, 009 |
| `AUTH_RECORD` or `CLEARING` repeated, any window | nothing; the first amount stays | yes: AUTH-039, 046 |
| `AUTH_RECORD` before `AUTH_DECIDE`, same window | `OPEN`, no recon break | yes: AUTH-032, SETTLE-017, 023 |
| `AUTH_RECORD` a window before `AUTH_DECIDE` | `PENDING`, then `OPEN` | yes: SETTLE-029, 023 |
| `AUTH_RECORD` a window after | recon break, then `OPEN` for the recorded amount | yes: SETTLE-017, 030 |
| `CLEARING` a window before its request, approved later | `CLEARED`, `NO_APPROVAL`; `response` 1 later; never a hold; one recon break if the record leg is later still | yes: SETTLE-031, 041, 042 |
| Request, record and clearing in one window | confirmed and cleared in one step | yes, given N2 |
| Amount 0, −1, 100,000,000 / 1, 99,999,999 | reason 11 / accepted | yes: 073 |
| `cycle_day` 0, 29, 255 / 1, 28 | reason 11 / accepted | yes: 075 |
| Timestamp `OPEN_NS − 1`, `END_NS`, 2^64 − 1 / `OPEN_NS`, `END_NS − 1` | reason 11 / accepted | yes: 069 |
| Layout 0, 6, `0x9F`, `0xA1`, 255 / 1, 5 | reason 6 / reason 7 | yes: 049, 050 |
| Epoch 0 first; equal; lower; 2^64 − 1, then anything | reason 9 / 9 / 9 / accepted, then reason 9 for ever | yes: 048, 055, 058 |
| Each parameter at 0, minimum, maximum, maximum + 1; `slot_count` 2^32 − 3 and just above 2^32 − 1 | refused or accepted | yes: 001 to 008 |
| TICK below `START_NS`, above `END_NS`, or equal to the last | `run_tag` and `ticks_ignored` only; the window stays open | yes: SETTLE-001 to 005 |
| Dead-lettered TICK | no slot changes, `run_tag` included | yes: 056 |
| First effective TICK in mid-range; TICK at `END_NS` | closes every day from `START_DAY`; closes the last day | yes: STMT-001 |
| 18 decisions in a window | 16 decided; 17th and 18th `UNLOGGED`, later `DECLINED`; `window_next` 18 | yes: AUTH-010 to 012, SETTLE-014 |
| n = 39 first, then n = 0 in the same window | n = 0 decided; 1 to 39 become 15 | yes: SETTLE-013, 014 |
| Postings before the opening | `open_to_buy` −40,000, then +10,000 for a limit of 50,000 | yes: AUTH-004 |
| `windows_settled`, `ticks_ignored` at 2^32 − 1 | 0 | yes: SETTLE-004, 008 |
| `recon_breaks` at 2^32 − 1 | 0 by WIRE-021. It cannot be reached: each break needs an approval of its own, and there are fewer than 2^32 | yes |
| `window_next` at 65,535 | reached with n = 65,534, no wrap | yes; see N1 for `window_base + 16` |

## Order of evaluation

Stated in the lines: host checks (WIRE-041); the three ranges of `n` and the log entry (exclusive conditions,
AUTH-008 to 015); issuer before status before amount (AUTH-025 to 027); the decision before its writes (AUTH-027, 028
"before this record"); window close, confirm and post, cycle closes, open-to-buy (SETTLE-009, 050); confirm before post
(SETTLE-023 to 027); closed days ascending (STMT-004); copy before reset (STMT-012, 013); `last_settle_ns` read before
the step (STMT-001). Application checks need no order, since all give reason 11. Not stated: inside the post rule (N2),
and the reads of the recon sum (N3).

## Checked and found right

- **Specs-only model** (`model.py`, `run.py`). WIRE-098 to 100: all bytes, `0x981BC068`, `0x09C70499`. SETTLE-051 to
  055, STMT-033 and 034: every value. STMT-032: the gap is 23, 24, 25 or 26 for every closing day 1 to 39,999.
- **Differential** (`diff.py`): 4,000 streams (667 well formed), 1,156,290 records, 170,327 tables, 9,862 egress and
  29,444 dead-letter records, every reason from 4 to 11 among them. No byte differs from the design-based model.
- **Invariants as the INV lines word them** (`inv.py`): INV-001 to 018 after every record of 2,500 hostile streams
  (199,418 tables, 21,686 clean). No violation. INV-017 was checked as set equality.
- **Host checks** against `abi-design.md` §4 to §6 and `validate.rs`: same order, same reasons.
- **Siblings.** Engine write bounds (TICK-010) match the "By" columns. The proof leaf's clean-barrier rule skips more
  barriers than INV-019 demands, never fewer. `Params` holds the six run parameters.
- **Form.** 278 unique ids, consecutive in each facet, house form, all `[ ]`. No measured number, no real bank,
  network or brand.

## Build order

`WIRE-041 to 067` and `088 to 097` are met on the engine side by the existing host. `INV-019, 020` need `proof::check`.
`INV-027, 028` need the engine leaf's assembly and resume. `WIRE-011` and `013` are visible only through the world
leaf's parameters and manifest. `INV-022 to 024` can be tested with streams written by hand. All other lines can be
tested with no sibling.

## Where I looked hardest, and what I did not check

Hardest: late and orphaned legs across windows, steps that close several cycles, conditions that read a field another
line writes, and pairs of lines that restate one rule at different scope (B1, B2, N4 came from there).

Not checked: the differential run compares two single readings, and both could share a mistake. It never drew statuses
`0x02`, `0xEE` or unknown (reasons 1 to 3), so WIRE-043 to 045 were compared by reading with `validate.rs` only. No
engine code was run, and kills, resume and topology were not modelled. N1 was shown by arithmetic on a model state, not
by running a wrapping implementation. Cited law and the source registry were not reviewed. Sibling specs were read only
where they touch this leaf.

Scratch: `~/projects/card-year-run/scratch/rules-ears/` (`model.py`, `run.py`, `hostile.py`, `diff.py`, `inv.py`,
`wrap.py`; `other/` holds copies of the earlier model for the differential run).
