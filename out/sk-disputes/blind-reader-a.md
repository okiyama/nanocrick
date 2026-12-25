# Blind reading A: `disputes-specs.md` (rules version 4) over `rules-specs.md`

Read: `disputes-specs.md` in full; `rules-specs.md` except the bodies of the known-answer record, the decision leg, the credit
decision and the worked examples. Nothing was run: every divergence below is by reasoning from the lines.
"Noticed" is a guess at whether an implementer would see the problem before a test or a second implementation shows it.

**Counts: 10 forks (F1 to F10), 3 results that follow from the words but look unintended (S1 to S3), 5 uncovered cases, 4 terms.**

## Forks

**F1. DISP-024 states two values for one byte.** "set `posted_cycle` to `v` ... so that it is the index of the first statement that contains the item, or `C` when no statement of the run does".
- Build 1: always store `v`. Build 2: store `C` whenever no statement will contain the item.
- `v = C` is not the only case without a statement. Input: `C = 12`, an account never opened (`status` 0, `v = 0`), one accepted CLEARING, one effective TICK, end. Build 1 writes 0, build 2 writes 12. Also: an account opened in month 3 with an item posted after its last close (`v = 10 < C`).
- DISP-076 (`posted_cycle <= m`) supports build 1, and build 2 needs the future. The second half of the sentence is false as written. Noticed: likely, but a test author could still assert `C`.

**F2. WIRE-017 still holds at `R = 4` and contradicts DISP-026 and DISP-028.** WIRE-017: streams that differ only in the timestamp of one accepted data record give equal slots except `request_s` and `clearing_s`. It has no condition on `R` and is not in the table of changed lines.
- Build 1: `claim_s` and `verdict_s` follow the timestamp (DISP-026, DISP-028). Build 2, or a property test written from WIRE-017: those bytes must be equal.
- Input: one accepted DISPUTE_CLAIM at second 100 of the run, against the same claim at second 101. Bytes 12 to 15 differ.
- WIRE-016 has the same omission: its closed list of stored seconds names APPROVAL fields only. Noticed: only when the old property test is run with dispute legs.

**F3. DISP-061 / DISP-063, `P(i)`: gloss and definition disagree.** "the payments counted against it" against "the `payments` of `statement(a, i + 1)` ... otherwise `LEDGER.cycle_payments`".
- Build 1 (definition): every payment of the cycle, also those credited after the due test. Build 2 (gloss, and DISP-063's "would not have been charged without the credited amounts"): only payments the due test saw.
- Input: `statement(a, 0)` with `new_balance` 10,000, fee parameters 3,000 and 4,100, no payment by the due day: `req` 2,500, fee 2,500. After the due day a dispute of an 8,000 item in that statement is opened, 2,000 is paid, and the verdict upholds 8,000. `q = M(2,000, 0) = 2,000`. Build 1: `P = 2,000 >= q`, `fee_credited` 2,500. Build 2: `P = 0`, `fee_credited` 500.
- No slot keeps the payments as of the due test, so build 2 needs state the layout lacks. If build 1 is meant, the gloss and "would not have been charged" are wrong: the fee would still have been charged on the due day. Noticed: unlikely.

**F4. DISP-041 / DISP-064, several endings in one step.** "evaluated with this dispute's `state`, `credited` and `closed_cycle` already set".
- Build 1: end each dispute completely, in ascending `k`; a higher `k` still has `credited` 0 in `Y(i)`. Build 2: set the state and credit of all ending disputes, then compute the fees in ascending `k`.
- Input: the statement of F3, no payment, two items of 4,000 disputed after the due day in slots 0 and 1, both upheld in full in one step. Build 1: `q = M(6,000, 0) = 2,500`, slot 0 gets 0, then `q = 2,000`, slot 1 gets 500. Build 2: slot 0 gets 500, slot 1 gets 0.
- `posted_balance` agrees and every DV holds in both, so no invariant catches it; only a byte comparison does. DISP-045 has the same fork for lapses. Fix: "each ending is complete, `fee_credited` and `posted_balance` included, before the next begins". Noticed: unlikely.

**F5. DISP-073 (DV7), state 0 and `legs` bit 0.** "`legs` shall have bit 0 set in every state but 0".
- Build 1: nothing is asked of state 0. Build 2: bit 0 must be clear in state 0.
- Input: accepted claim, then a CHECKPOINT with no TICK between. Build 2 reports DV7 on a correct table. DISP-078 shows build 1 is meant. Noticed: about even.

**F6. DISP-073 (DV7), where bit 1 must be set.** "`legs` bit 1 shall be set, with `verdict` 1 in states 2 and 3 and `verdict` 2 in state 4".
- Build 1: bit 1 is required in states 2, 3 and 4. Build 2: bit 1 is required everywhere, the `verdict` value only in those states.
- Input: any open dispute without a verdict at a barrier; build 2 reports it. Noticed: likely, on the first test.

**F7. Names of the replaced invariants.** "DV1 replaces `INV-002`; DV2 replaces the equation for `new_balance` in `INV-003`; DV3 replaces `INV-004`", while the changed INV-021 still says to evaluate "each of V1 to V13" as well as DV1 to DV10 and DV13.
- Build 1: at `R = 4` a wrong balance is reported as DV1, and V2 and V4 are not named. Build 2: reported as V2 with the changed formula. Build 3: both. For a wrong `new_balance`: DV2 alone, or V3, whose remainder still applies.
- Input: a table with `posted_balance` off by 1. The reported names and the violation count differ. Names are observable: DISP-080 and INV-035 regulate them. Noticed: likely, and resolved differently by each.

**F8. DISP-001, manifest without the line at `R = 4`.** DISP-004 binds the maker of a manifest, not its reader.
- Build 1: refuse the run. Build 2: take 8.
- Input: a hand-written `R = 4` manifest without `disputes_per_account`. Refusal against a table with 8 slots per account. Noticed: likely.

**F9. DISP-007, manifest with the line at `R` 1 to 3.** "a value for `D` other than by a manifest" excludes exactly this case, and DISP-001 does not hold there.
- Build 1: refuse an unknown line. Build 2: ignore it.
- Input: an `R = 3` manifest with `disputes_per_account 8`. Noticed: likely.

**F10. DISP-066, a fee credit of 0.** "it shall show ... its `credited` and its `fee_credited` as credits".
- Build 1: always two amounts. Build 2: no line for a fee credit of 0.
- Input: a dispute in state 2 with `fee_credited` 0, statement shown as text. Noticed: unlikely to be thought a question.

## Literal results that look unintended

Both implementers would probably build these alike. They matter if they are not what is meant.

- **S1. DISP-064 gives a dispute fee credit that belongs to another.** The sum runs over all cut statements, and `P(i)` grows with later payments. Take F3 with the verdict before the 2,000 payment: the first dispute gets 500. After the payment, a second dispute on an item bought since then, which touches no statement, is upheld for 100. Its `fee_credited` is 2,500 − 500 = 2,000. The refund therefore depends on an unrelated dispute, and without one the 2,000 is never credited.
- **S2. DISP-054 can subtract a fee twice.** `W(c)` takes the whole `late_fee` of each `j <= c`, also when it was already credited or paid, so that `new_balance` no longer contains it. Input: disputes A and B both touch `statement(a, 0)`, whose fee stands on `statement(a, 1)`. A is upheld and credits that fee before `statement(a, 2)` is cut; B stays open and counts for `statement(a, 2)`. `req(2)` then subtracts the credited fee again and can be too low.
- **S3. DISP-041 lets a timely verdict lose.** The test uses the last day of the step, not `verdict_s`. A step that spans `resolve_by` lapses the dispute for the full amount even if a `DENIED` verdict is stamped well before `resolve_by`. Input: a TICK two days after the last one, `resolve_by` on the first of those days, a `DENIED` leg stamped on that day. State 5 with a full credit, not state 4.

## Cases no line covers

1. **No invariant bounds the values.** Nothing in DV1 to DV13 rejects `state` 10 or above, `legs` bits 2 to 7, `reason` other than 1 and 3 in an opened dispute, or non-zero `opened_day`, `resolve_by` or `closed_cycle` in a refused or state 0 slot, though DISP-022, DISP-023 and DISP-039 forbid them. One checker reports `state = 10` under DV7, another passes it.
2. **Damaged tables.** The disputed amount, `X`, `W` and `G` read `APPROVAL.posted` through `approval_slot`. No line says what V20, V24, V25, DV5, DV7 or DV8 do when an opened dispute's `approval_slot` lies outside the account or the table. DV5 fails; whether the others are evaluated, skipped or also reported is open.
3. **Oracle scope.** The list in "Who is bound" of lines that do not bind the oracle is not extended. DISP-004, DISP-066 and DISP-067 to DISP-080 have the same nature as the lines listed there.
4. **DISP-008 with a refused run.** Parameters can pass WIRE-007 at `R = 3` and fail DISP-003 at `R = 4`. The line then promises equal output for a run that is refused.
5. **DISP-074 (DV8)** bounds the sum of `fee_credited` from above only. A table in which every `fee_credited` is 0 and the balances agree with that passes all DVs. With F4 and S1, `fee_credited` is the least protected field.

## Terms used without a definition

- "stored second" (DISP-026, DISP-028): WIRE-016 defines it by a closed list that lacks both fields.
- "a dispute" as against "a claim" or a DISPUTE slot: a slot in state 0 is neither open, ended nor refused, yet DISP-067 and DISP-074 sum over "its disputes".
- "The two are that day" (*Words*, first and last day) fails for a first TICK at `START_NS`: the last day is then `START_DAY − 1`, before the first day. I found no line whose outcome this changes.
- "Clean barrier" (DISP-078) is not among the imported terms; it is defined inside INV-014.

## What I would have asked before starting

1. Is `P(i)` everything paid in the cycle, or what the due test saw, and may one dispute collect a fee credit caused by another?
2. When several disputes end in one step, is each complete before the next begins?
3. Which v3 lines did the change table miss (WIRE-016 and WIRE-017 at least), and under which names are V2, V3 and V4 reported at `R = 4`?
