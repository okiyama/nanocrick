# sk-disputes: zero-context inspection A

Inspected: branch `claude/sk-disputes` at `07c2ef0`, `docs/intent/gym/card-year/rules/disputes-design.md`, `disputes-specs.md`, `disputes-examples.md`, against `rules-specs.md` / `rules-design.md` (version 3, unchanged), `decisions/disputes.md`, and 12 CFR 1026.7, .11, .12, .13, .52 with Supplement I. Read 25 December 2026, from 12:18 UTC (`date -u` in the workspace). The worktree was not edited.

## Counts

- BLOCKING: 3. B1 is mine. B2 and B3 were found by blind reader A; I had missed both, checked them and raise them to blocking.
- NON-BLOCKING: 14 of my own, and 13 more of the blind reader's that I confirm (last section).
- FORKS (two defensible readings, no choice made here): 4.
- My findings were written before I opened `blind-reader-a.md`; the section "Blind reader A" and B2, B3 were added after.
- Examples recomputed from the lines by an independent script: 34 of 34 runs (G1 to G34), every listed dispute, ledger, open-to-buy and statement value; E1, E2 and the two records G35, G36. No example departs from the lines.
- Deadlines counted independently: all agree (section "Deadlines").
- Provisional answers: 8 questions of the draft, 8 rows. Three things decided without a row (N10 to N12).

## BLOCKING

### B1. A late fee that exists only because of an earlier credited late fee is not credited (`DISP-063`, design §6)

`DISP-063` asks what the due test of `statement(a, i)` would have charged without the credited amounts `Y(i)`, but leaves every earlier fee where it was: `q = M(new_balance − X(i) − W(i) − Y(i), f(i))` still has, inside `new_balance` and as `f(i)`, the fee `F(i − 1)` that the same ending credits through `G(i − 1)`, and `F(i)` keeps the repeat amount that this earlier fee brought. The counterfactual is one statement deep. 1026.13(e)(1) and comment 13(c)(2)-2 require the credit of "any disputed amount and related finance or other charges"; a fee charged for not paying a fee that the error caused is such a charge, and for reason 1 design §4 says the house imposes no liability at all.

Two inputs, both run through my model of the lines (`scen.py`, below):

1. **Fee on a fee.** `DAYS = 120`, cycle day 1, one purchase of 100,000 on 1 January 2028, no payment, claim with reason 1 on 26 February 12:00, `UPHELD` 100,000 on 28 February 12:00. S0: `new_balance` 100,000, minimum 2,500, missed, fee 2,500. S1: `new_balance` 102,500, `late_fee` 2,500, minimum 3,525, missed, fee 3,525. At the ending `G(0)` = 2,500 and `G(1)` = 3,525 − min(3,525, M(102,500 − 100,000, 2,500) = 2,500) = 1,025, so `fee_credited` = 3,525 and `posted_balance` = 2,500. The account never had an authorized charge and owes 2,500; S2 requires it, and on 24 March a third fee of 2,500 is charged (balance 5,000 after the TICK of 25 March 00:00). The lawful result is `fee_credited` 6,025 and balance 0.
2. **The repeat amount.** As 1, with a second, undisputed purchase of 600,000 on 5 January (on S1). S1 is missed on 24 February with the repeat fee, min(4,100, 9,525) = 4,100, because S1 carries the fee of S0. At the ending `G(0)` = 2,500 and `G(1)` = 4,100 − min(4,100, 8,525) = 0. Without the item S0 would have brought no fee and S1 a first fee of 3,000: 1,100 of the charged fee is related and stays. Balance 604,100 against 603,000.

Smallest fix: define the counterfactual in ascending `i`, each statement taking the earlier answers: its balance less `Y(i)` and less `G(j)` of every earlier fee that stands in it, its fee term `f(i)` less `G(i − 1)`, and `LATE_FEE_FIRST` in place of `LATE_FEE_REPEAT` when no statement of the six before keeps a fee after its `G` is taken off. Or take the rejected alternative of design §11 (the whole fee whenever the item was on the statement), which over-credits and needs no recursion. No example has a dispute that touches two statements with a fee each and then ends with a credit (G9 has the two fees and no ending), which is why G1 to G34 do not show it.

### B2. `WIRE-017` holds at `R = 4` and contradicts `DISP-026` and `DISP-028` (blind reader F2, confirmed)

`WIRE-017` has no condition on `R`: two streams that differ only in the `timestamp_ns` of one accepted data record give equal slots except `APPROVAL.request_s` and `APPROVAL.clearing_s`. By "Where they hold" it stands at `R = 4`, and it is not in the table of changed lines. `DISP-026` and `DISP-028` store `claim_s` and `verdict_s` from the timestamp. Input: one accepted `DISPUTE_CLAIM` stamped one second later; bytes 12 to 15 of its slot differ, which `WIRE-017` forbids. A property test written from `WIRE-017` fails on a correct build. Fix: one row in the table (`WIRE-017`: also `claim_s` and `verdict_s` of the DISPUTE slot it addresses), and one for `WIRE-016` (N6).

### B3. Several endings in one step: `fee_credited` depends on an order the lines do not fix (blind reader F4, confirmed by a run)

`DISP-041` and `DISP-045` end disputes "in ascending `k`"; `DISP-064` evaluates `G(i)` "with this dispute's `state`, `credited` and `closed_cycle` already set" and says nothing of the other disputes that end in the same step. Reading 1: each ending is complete, fee and balance included, before the next begins. Reading 2: state and credit of all are set, then the fees in ascending `k`. Input (my model, `confirm.py`): S0 with purchases of 4,000, 4,000 and 2,000, no payment, fee 2,500; both 4,000 items claimed on 26 January and upheld in one window on 28 January. Reading 1: `fee_credited` 0 in slot 0 and 500 in slot 1. Reading 2: 500 and 0. `posted_balance` and every DV agree, so only a byte comparison of two programs shows it, and G29 (the only example with two credited disputes) ends them in different steps. Fix: one sentence in `DISP-064` ("each ending is complete, `fee_credited` and `posted_balance` included, before the next begins") and one example.

## NON-BLOCKING

**Law and citations**

- **N1. The date of a credit by verdict (design §7, `DISP-066`): outside the rules at version 4, a gap from the day interest lands.** 1026.7(b)(3), second sentence: "The date need not be provided if a delay in crediting does not result in any finance or other charge." In version 4 no rule reads the day of a credit: `DISP-051` and `DISP-053` read `closed_cycle` only, `DISP-061` to `DISP-064` read cycle sums, and there is no interest. So a delay in crediting can bring no charge, the exemption holds, and the missing date is not a breach. Design §7 states the shortfall without the exemption; it should cite the sentence and say what it rests on. Two things remain. (a) With interest on a daily balance the date decides a charge, the exemption ends, and design §9 does not list the date among what interest brings. (b) The same missing day leaves a hole in the invariants: no DV can tell a verdict applied after `resolve_by` from one applied in time (DV4 covers open disputes only), against criterion C1 of the draft. A `closed_day` would close both: days since `START_DAY` fit the reserved bytes 50 to 51 (`DAYS <= 3,660`), with DV "`closed_day <= resolve_by` in states 2 to 4, `= resolve_by` in state 5". In a stream with every TICK the day is already the day of `verdict_s`; only missing TICKs lose it.
- **N2. Design §4, "keeps the 30 days of 1026.13(c)(1) by construction".** Not with HR-D4: a claim counts as received on the first day of its window and is acknowledged by the step that ends it. A window of 31 to about 60 days acknowledges late and resolves nothing in the 30 days (G31 has a window of 86 days, saved only because the dispute also lapses in it). Nothing records it. Say "in a stream with a TICK at least every 30 days", or give the claim one more ending.
- **N3. `DISP-035` cites 12(b) and comment 12(b)(3)-3.** The comment keeps the liability protection of 1026.12 apart from the time limit of 1026.13. It supports "not refused". That the late claim then gets the clocks, the withholding and the lapse credit of 1026.13 is a house rule; the bracket should say so.
- **N4. No line makes a text statement show the notice of 1026.13(d)(4).** `DISP-066` shows credits; `DISP-025` and `DISP-060` set a bit. A program that shows `minimum_due` of a statement with `IN_DISPUTE` and no sentence that the disputed amount need not be paid meets every line. The proviso of (d)(4) is what permits showing the amount at all.
- **N5. `DISP-051` cites 13(d)(1) alone** for "or has a `closed_cycle` greater than `c`". That part rests on 13(g)(3) and comments 13(d)(1)-3 and 13(g)(1)-1, as design §5 says.

**Lines**

- **N6. `WIRE-016` is missing from the table of changed lines.** It defines "stored second" by a closed list of APPROVAL fields. `DISP-026` and `DISP-028` use the term for `claim_s` and `verdict_s`.
- **N7. "Who is bound" of `rules-specs.md` is missing from the table.** It names by id the refusals a manifest reader performs (`WIRE-001` to `007`, `009`, `116`, `124`, `141`, `142`). `DISP-002` and `DISP-003` are refusals of the same kind and are named nowhere there.
- **N8. A manifest with `rules_version` 1 to 3 that carries the line `disputes_per_account`** has no line: `DISP-007` speaks only of a value handed "other than by a manifest". Refused, or read and ignored?
- **N9. DV7 (`DISP-073`) does not bind `verdict_amount` in state 2.** `DISP-042` needs `verdict_amount >=` the disputed amount; a table in state 2 with a smaller one passes DV7.
- **N10. DV1 to DV13 have no section in the design.** §7 and §8 name DV2 and DV10; `DISP-067` to `DISP-080` have their only basis in the draft's list. The acknowledgement (HR-D5) and the liability rule (HR-D7) are design statements with no line; neither is observable, which the design could say.
- **N11. Step before the first effective TICK.** With `S = START_NS` the last day of the step, `(S − 1) / DAY_NS`, is `START_DAY − 1`, one below its first day; the sentence "the two are that day" in *Words* does not hold there. No outcome changes (a claim and a verdict stamped before `START_NS` can open and end there with `opened_day = START_DAY`), but the definition should say so.

**Provisional answers and decisions**

- **N12. Bit 1 of `STATEMENT.flags` is taken without a row.** Question 6 asks Julian about APPROVAL byte 51 only. `rules-design.md` §12 (unchanged) holds "the other bits of `flags`" for the rest of the account under Regulation Z and says of disputes "none held; the area sizes its own slots". The two documents disagree until landing; the row of question 6 should carry the bit.
- **N13. Design §14, questions 1 to 3, are built on one answer each (HR-D9, HR-D10, HR-D11) with no row in §8 and no row in §11.** Question 2 (the past-due mark stays after the credit shows the smaller minimum was met) is the one closest to 1026.13(d)(2) and (e)(1): correcting the error arguably includes the delinquency it caused. These look like Julian's.
- **N14. Forks named in `FOR-INSPECTOR.md` that have no row in Decisions & Alternatives:** 5 (a later ending credits fee money its item had no part in), 7 (repeat and past-due mark after a credit), 11 (a kept verdict is judged by the last day of the step that takes the claim in), 13 (`D` may be 0, default 8), 14 (the date).

## FORKS

- **F1. How much of an earlier fee leaves the minimum (`DISP-054`).** Reading A, as written: the whole `late_fee` of `statement(a, j)` whenever a counting dispute touches `statement(a, j − 1)`. Reading B: the part that `DISP-063` would give with the disputed amount in place of `credited`, so that withholding and crediting use one notion of "related". Input: undisputed 600,000 on S0, missed, fee 3,000; a claim of 1 cent on that item after the due day. A leaves 3,000 out of every minimum while the dispute is open and drops the fee term as well; B leaves out 0. A is safe under "believes is related" but hands a hostile stream a switch.
- **F2. Payments in the second judgement (`DISP-061`, design §14 question 3).** The cycle's sum against the payments by the due day. Input: G25 with a payment of 1,000 on 26 January: by the cycle's sum the whole fee is credited, by the due day 2,000 of it.
- **F3. Who receives fee money that becomes due after an ending (`DISP-064`, design §6).** As written the next ending of any dispute of the account with a credit takes it, also one whose item was on no statement concerned; if none follows, nobody does. The other reading credits only at endings of disputes that touch the statement. Input: A credited with part of F(0); a payment later in the cycle lifts `P(0)` above `q`; B, an item posted in cycle 1, is upheld.
- **F4. The past-due mark while a dispute that touches the statement is open (not sure).** `LEDGER.past_due` set before the notice is copied to the next statement beside `IN_DISPUTE` (G28, `flags` 3). 1026.13(d)(2) forbids reporting an amount as delinquent "because the consumer failed to pay the disputed amount" until resolution; whether a mark set before the notice and shown after it is such a report is not decided by the text I read. The table has no reporting, so nothing breaks today.

## Deadlines, counted here

- **60 days (`DISP-034`, E2, G9, G10, G34).** `cut_day + 60` inclusive, the first day of the step compared. 2 January 2028 + 60 = 2 March 2028 across 29 February; 2 January 2027 + 60 = 3 March 2027; 31 December 2026 + 60 = 1 March 2027; 2 December 2027 + 60 = 31 January 2028 across the year end. All five rows of E2 right.
- **Two complete cycles, at most 90 days (`DISP-038`, E1).** I counted the three closing days from the day of receipt on (the one that ends its cycle and two more) for every cycle day 1 to 28 and every day of receipt from 1 June 2026 to 31 May 2030: 40,908 cases, no difference from the formula. The 90 days decide only for a day of receipt that is the first day of a cycle, in March, May, June, July, August, October and November, and then by one day, as the draft says. No `resolve_by` falls on 29 February; 31 December occurs (G7, G8). A claim received on 29 February 2028 with cycle day 28 gives 28 May 2028 (E1 row 7); the closing day itself gives the same deadline as the day before (rows 1 and 2), which is the only reading of comment 13(c)(2)-1 I can find.
- **In time and late by one window (G5, G6, G7, G8, G23, G24, G32).** A verdict stamped 23:30 on `resolve_by` ends the dispute; one stamped 00:00:01 the next day finds it lapsed. A claim stamped 23:59:59 on the due day counts, one at 00:00:01 after it touches. All follow from the definitions of first and last day.
- **10 days of 1026.13(g)(3).** A denied item enters the required minimum only on a statement cut after the denial, due at least 21 days after its cut (`STMT-031`). Holds.

## Checked and found right

- Every example G1 to G34 (script, below); mutation of my own script (a 91-day limit; a minimum without the fee term) makes 4 and 10 of them fail, so the comparison is live.
- G35 and G36: 128 bytes, CRC-32 as stated, timestamps, `category_code` 6 and 7, payload offsets of `DISP-010` and `DISP-013`.
- `DISP-060` and DV9 say the same thing (a step that cuts a statement has `S / DAY_NS` above its first day).
- `X(i)`, `W(i)` and `f(i)` cannot change after the due test of `statement(a, i)`, so `req(c)` in `INV-031`, `INV-036` and `INV-037` can be evaluated from one table; the sum of `G(i)` never falls, so `fee_credited` is never negative and DV8 holds.
- The table of changed version 3 lines against every WIRE, AUTH, SETTLE, STMT and INV line I could find that names a rules version, a kind, a reserved byte, `flags`, `minimum_due` or a slot range: complete but for `WIRE-017` (B2, which I missed), N6 and N7. `SETTLE-050` already recomputes open-to-buy for every account, so a credit needs no change there.
- Citations opened: 1026.13(a) to (h), comments 13(c)(2)-1 and -2, 13(d)-1, 13(d)(1)-2 and -3, 13(e)-1, 13(f)-1, 13(g)(1)-1, 13(g)(2)-1, 13(g)(3)-1; 1026.12(b), comments 12(b)(2)-1, 12(b)(3)-3; 1026.7(b)(3) and comments; comment 7(b)(6)-5; 1026.11(a); comment 52(b)(2)(i)-1. Each supports its line except as N3 and N5 say.
- Ids unique, `DISP-001` to `DISP-080`, house form, all `[ ]`, no measured number, no real party. All three files begin with the provisional sentence.

## Where I looked hardest, and what I did not check

Hardest: `DISP-051` to `DISP-064` and the deadlines. Not checked: the engine, world and proof leaves; whether a generator can keep within `D`; anything built (nothing is). I did not fetch the eCFR: I read the copies under `/home/claude/nc/scratch/sk-disputes-inspA/ecfr/`, which were there when I started; their SHA-256 for 1026.7, .11, .12, .13, .52 and Supplement I equal `card-year-design.md` §8.2. I did not open `model-a/` or `model-b/`, nor the author's `model.py`, `gen.py`, `cases.py`.

## Blind reader A: what I confirm

Read after the above was written. "Mine too" marks what I had found independently.

| Blind reader | Verdict | Note |
|---|---|---|
| F1, `DISP-024` "or `C` when no statement of the run does" | Confirmed, non-blocking | The operative words ("set to `v`") have one reading and `DISP-034`, `DISP-036`, `DISP-051` and DV10 all use `v`. The gloss is false: an account never opened keeps 0, and a range that starts after the cycle day of its first month never reaches `v = C` (`START_DAY` 20 January, cycle day 15, `DAYS = 30`: `C = 2`, one close). I had read past it. Delete the gloss |
| F2, `WIRE-017` | Confirmed, raised to B2 | Text of `WIRE-017` checked |
| F3, `P(i)`: gloss against definition | Confirmed, non-blocking. Mine too (fork F2) | The definition and design §6 agree; "the payments counted against it" and "would not have been charged" do not describe it |
| F4, several endings in one step | Confirmed by a run, raised to B3 | |
| F5, F6, DV7 wording | Confirmed, non-blocking | Second readings are weak, but a checker is written from this sentence alone. State per state what is asked |
| F7, names under which V2, V3, V4 are reported at `R = 4` | Confirmed, non-blocking here | Observable in a checker's output (`INV-035` and `DISP-080` regulate names). Must be settled before the proof leaf |
| F8, a manifest of `R = 4` without the line | Confirmed, non-blocking | Version 3 has the same hole for the fee parameters (`WIRE-143`); the manifest reader belongs to the world leaf |
| F9, a manifest of `R` 1 to 3 with the line | Confirmed. Mine too (N8) | |
| F10, a fee credit of 0 as text | Confirmed, trivial | |
| S1, a dispute collects a fee credit that belongs to another | Confirmed. Mine too (fork F3) | It is what design §6, second bullet, says; whether it is wanted is the fork |
| S2, `DISP-054` subtracts a fee that was already credited | Confirmed by a run, non-blocking | I had missed it. Input: items of 600,000 and 100 on S0, fee 3,000; both claimed on 26 January; the first upheld on 28 January (`fee_credited` 2,900); an undisputed purchase of 2,000 on 29 January. S1: `new_balance` 2,200, `W(1)` 3,000, required 0. With `W` less what was credited of it: M(2,200 − 100 − 100, 0) = 2,000. It errs for the cardholder, so no paragraph is broken, but 2,000 of undisputed debt leaves the due test |
| S3, a timely verdict loses in a step that spans `resolve_by` | Confirmed as written and as meant | HR-D4 and G32 state it. The price (the issuer credits 30,000 it denied in time, and no DV can tell) belongs beside it; see N1(b) |
| Case 1, no DV bounds `state`, `legs`, `reason`, or the fields of a refused slot | Confirmed, non-blocking | `DISP-022`, `DISP-023`, `DISP-039` bind the program and no invariant checks them |
| Case 2, an opened dispute whose `approval_slot` lies outside the account | Confirmed, non-blocking | Version 3 has a paragraph for tables outside the rules; this one needs a sentence there |
| Case 3, oracle scope in "Who is bound" | Confirmed. Mine too in part (N7) | |
| Case 4, `DISP-008` when `DISP-003` refuses the `R = 4` run | Confirmed, trivial | Add "both accepted" |
| Case 5, DV8 bounds `fee_credited` from above only | Confirmed, non-blocking, and it adds weight to forks F2 and F3 | A program that never credits a fee passes DV1 to DV13. An equality is impossible while `P(i)` can grow after the last ending; with the payments of the due test stored it would be possible |
| Terms: "stored second", "the two are that day" | Confirmed. Mine too (N6, N11) | |
| Terms: "a dispute" for a slot in state 0, "clean barrier" | Confirmed, trivial | Sums over "its disputes" read 0 in state 0 |

Not found by the blind reader, who was not given the regulation: B1, N1 to N5, N12, N13.

## Repro

```
cd /home/claude/nc/scratch/sk-disputes-inspA/py
python3 sim.py /home/claude/nc/wt/sk-disputes/docs/intent/gym/card-year/rules/disputes-examples.md   # 34 lines "OK"
python3 extra.py    # E1, E2, the months in which the 90 days decide, G35 and G36
python3 brute.py    # 40,908 deadlines; two mutants of the script
python3 scen.py     # B1: the differences printed are lawful value against value by the lines
python3 confirm.py  # B3 (blind reader F4) and blind reader S2
```
