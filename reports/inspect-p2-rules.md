# Inspection: `rules/rules-design.md` (NC-GYM-CARD-RULES), Phase 2

**1 BLOCKING, 9 NON-BLOCKING. 1 fork (in finding 3).** No stream was found that breaks V1 to V18 where the document claims them. The known-answer record, both CRCs and the worked example recompute exactly.

Stream notation: A=1, N=4, limit 50,000, all legs well addressed. `T(x)` is a TICK, `K` a CHECKPOINT, `n` the request number, `S0` = START_NS. The streams of findings 1, 2, 3, 4 and 5 were run (`cases.py`).

## Blocking

**1. BLOCKING. §7 last sentence with §9 "Clearings": "for a well-formed stream no approval has a flag set" is false for the well-formedness §9 defines.**
§9 says a clearing "names an approved request, once, for its amount". It does not say the clearing stands after the request.
Stream, which meets every bullet of §9 (hourly TICKs; the closing TICKs, CHECKPOINT and END_OF_STREAM left out):
`ACCOUNT_OPEN, T(S0), K, CLEARING n=0 100, T(+1h), AUTH_DECIDE n=0 100 (approved), AUTH_RECORD n=0 100, T(+2h)`
Result: approval 0 is `CLEARED`, `response` 1, `flags` = `NO_APPROVAL`, and no hold ever exists.
In the same window the order is harmless. One window earlier is enough to break the claim.
*Fix:* in §9 "Clearings", write "Each stands after both legs of the approved request it names, once, for its amount."

## Non-blocking

**2. §5.1 against §4.3 and the §1.1 term "open-to-buy": opening an account after a posting ignores the posting.** Worth deciding before specs, because it is a rule outcome and not only wording.
§5.1 sets `open_to_buy = primary_value`. §4.3 and §1.1 define it as limit minus posted balance minus holds. A clearing for an account that is not open is posted (§6.3), so the two differ.
Stream: `T(S0), CLEARING n=0 40,000, T(+1h), ACCOUNT_OPEN 50,000, AUTH_DECIDE n=1 50,000, AUTH_RECORD n=1 50,000, T(+2h)`
Before the opening `open_to_buy` is -40,000. The opening overwrites it with 50,000, the 50,000 request is approved, and after the step it is -40,000: 90,000 owed or held on a 50,000 limit.
No invariant is broken (V14 is claimed only when clean) and §5.1 is explicit, so two programs would agree.
*Fix, either:* `open_to_buy += primary_value` in §5.1 (it reads only the addressed slot, so the engine can do it, and an ordinary opening is unchanged), or a sentence in §5.1 and §4.3 saying that an opening ignores earlier postings until the next step.

**3. §7 preamble: "clean" is not in the table, and is undefined before the first effective TICK (FORK).**
(a) "Each can be evaluated from the table and the run parameters alone" is untrue of V14 to V16. Whether a barrier is clean depends on the stream since the last effective TICK, and no slot records that. After `T(S0), AUTH_DECIDE, K` the image shows `window_base` 0 and `window_next` 1. From the image alone a checker cannot tell a mid-window barrier from a V15 violation. `proof-design.md` §8 plans a checker over a bare image (`card-year check IMAGE`).
(b) For a barrier with no effective TICK before it, "no accepted data record since the last effective TICK" has two readings:
  - *Reading A:* there is no such TICK, so the condition holds and the barrier is clean. Then V15 is false on `AUTH_DECIDE n=0, K`, and V16 on `CLEARING n=0, K`.
  - *Reading B:* it means since the start of the stream. Then both barriers are not clean and nothing is violated.
*Fix:* "V1 to V13 can be evaluated from the table and the run parameters alone; V14 to V16 also need to know whether the barrier is clean", and "since the last effective TICK, or since the start of the stream when there is none".

**4. §6.4 bullet "The first cycle runs from the opening to the first cycle day" is not true of every stream.**
Stream: `T(S0 = 1 Jan), ACCOUNT_OPEN stamped 3 Jan 01:00 with cycle day 1, T(4 Jan 00:00)`
The step closes 1, 2 and 3 January and cuts statement 0 with `closing_day` 1 January, before the opening. The rule itself is unambiguous (status at the step), and no slot stores an opening time.
*Fix:* add "An account opened in a window that closes several days takes part in all of them, also in those before its opening."

**5. §6.2 and the §15 row "Two legs that disagree on the amount": `recon_breaks` does not see every disagreement.**
Stream: `ACCOUNT_OPEN, T(S0), AUTH_DECIDE n=0 100, AUTH_RECORD n=0 200, AUTH_DECIDE n=1 200, AUTH_RECORD n=1 100, T(+1h)`
Both requests disagree, `T` = `holds_window` = 300, `recon_breaks` stays 0. The true statement: a break implies a disagreement or a missing leg; the converse does not hold.
*Fix:* add "Disagreements that cancel within one account and window are not counted", and in §15 replace "the difference is counted" with "a net difference is counted".

**6. §3.1 table against §3.3: values a producer writes, or conditions of acceptance?**
The table gives END_OF_STREAM `sequence_id` 0 and control `record_flags` `0x01`. The host checks neither (`validate.rs`, `control_fields_zero`), and §3.3 correctly lists neither. A reader who takes the table as a condition would reject an END_OF_STREAM with `sequence_id` 5, with no reason code to use.
*Fix:* one sentence under the table: "The control column is what a producer writes; §3.3 alone decides acceptance. A control record's `timestamp_ns`, and the `sequence_id` of a TICK or END_OF_STREAM, are not checked."

**7. §9 "Windows": no upper bound on a leg's place.** "A leg stands after the last TICK stamped at or before its own timestamp" also holds for a leg several windows late.
*Fix:* add "and before the next TICK".

**8. §6.4 "Content": two regulatory correspondences are looser than stated.**
- (b)(2): "the account's approvals with `posted` not 0" is every purchase of the run so far, not the purchases of the statement's cycle. It is right only for `c = 0` at the cut.
  *Fix:* "those posted by the steps after the previous cut, up to and including this one".
- (b)(10) asks for the balance outstanding on the closing date. When a step closes a day late, `new_balance` includes postings of legs stamped after `closing_day`.
  *Fix:* say that the balance is that of the closing date when the day is closed by the step at its end.
- Purchases posted after the last cycle close of the range stay in `cycle_purchases` and appear on no statement. This follows from the rules but is not said.
  *Fix:* one bullet.

**9. §2.3 and §4.2: counter widths.** All money and per-account counters fit. `ticks_ignored` and `windows_settled` are `u32` and wrap after 2^32 TICKs (a 550 GB stream), while §4.2 defines them as plain counts and §1 claims every stream.
*Fix:* "both modulo 2^32".

**10. Form.**
- §1 says every number without a source is a named value of §11. These are not there: the slice defaults `A` 1,000 and `N` 256, the accepted bounds 60,000 and 3,660, the numeric record kinds, layout id `0xA0`, and "Card numbers begin with 9" in §12. *Fix:* add rows, or narrow the sentence to rule values.
- §1.1 "Window" is "between two consecutive effective TICKs", which leaves out the records before the first. §6 treats them as a window. *Fix:* add "or before the first".
- §13 shortens 1026.5(b)(2)(i): the text is "a debit or credit balance of more than $1 or on which a finance charge has been imposed". *Fix:* quote the condition in full.

## Checked and found right

- **§3.6.** All 128 bytes, slots 42 and 13,504, the timestamp, `record_crc32` 0x981BC068, egress CRC 0x09C70499.
- **§10.** Every value shown, including log 0x21, `windows_settled` 25, `closing_day` 21,184, `cut_day` 21,185, `due_day` 21,207 = 24 January 2028.
- **§6.4.** "23 to 26 days after closing" holds for every cycle day over epoch days 1 to 69,999.
- **§3.1, §3.3, §3.5 against `abi-design.md` §3 to §6, `validate.rs`, `exec.rs`, `io.rs`.** Offsets, check order, reasons 1 to 11, optional CRC on control records, epoch comparison, dead-letter form, trailing bytes, and nothing read after END_OF_STREAM all match. The ABI also zeroes `op_scratch` on egress; check 3 has already forced it to zero, so the bytes are the same.
- **12 CFR citations.** 1026.5(b)(2)(ii)(A)(1), 1026.7(b)(1), (b)(2), (b)(10), (b)(11)(i)(A), 1026.5(b)(2)(i), 1026.2(a)(4) and comment 2(a)(4)-3 (fixed date, first cycle exempt) say what they are cited for, apart from the wording points in 8 and 10.
- **Widths at the top of the accepted ranges** (START_DAY 60,000, DAYS 3,660, N 65,535): stored seconds, `window_next`, `cycle_purchase_count`, `holds_window`, balances. `c < C` never failed.
- **Engine fit.** Intake reads and writes only the addressed slot, the issuer needs only bytes 0..32, and all joins are in the TICK. Nothing found that one slot per record and a whole-table step cannot do.
- **Completeness.** Every (record kind, slot state) pair of the slice has a row, and every `state` in the post rule is listed.
- **Form.** No status markers, no bank, network or brand as a party, no measured numbers, no drafting history.

## What the model covered

`~/projects/card-year-run/scratch/inspect-rules/` (`model.py`, `fuzz.py`, `exh.py`, `cases.py`, `cover.py`, `known.py`): §3 to §6 over 64-byte slots, with field overflow raising an error. V1 to V12 and V14 to V18 were evaluated after every record, not only at barriers.

- 12,000 random hostile streams (491,520 accepted data records, 147,854 TICKs, 41,540 CHECKPOINTs, 85,623 dead letters): no violation. A of 1 to 3, N of 1 to 40, ranges of 1 to 366 days starting at 1, 21,184, 21,211, 21,242 and 59,999.
- Every sequence of up to 6 records over 8 legs and an advancing TICK (A=1, N=2; 597,820 steps): no violation.
- A coverage count over 3,000 of the seeds confirmed: numbers used up to N, spans above 16, negative open-to-buy, several cycles, and `CLEARED` and `DECLINED` under every response code that can reach them.
- 14 single-field corruptions of one settled table: 13 were reported. Changing a declined response code from 2 to 3 was not, because no invariant ties a decline code to its cause.

**Not covered:** V13 was not evaluated as a check (the model always writes reserved bytes as zero, so it holds by construction). No large A or N was run; those bounds are arithmetic only. No engine code was run, and kills, resume and topology were not modelled.

## Where I looked hardest, and what I did not check

Hardest: late, repeated and orphaned legs across window closes, and the points where §4, §7 and §9 restate what §5 and §6 do. The model is my single reading of the text, so a second reading I did not notice would not show up in it. I did not check the ISO 20022 message names, the SHA-256 values in the parent's registry, or the world and proof drafts beyond the lines needed for findings 1 and 3.
