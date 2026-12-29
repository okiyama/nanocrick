# Inspection: the text of rules version 3, the late fee

28 December 2026. Text: `origin/cc/m-a6` at `cea9fd6d`, against `96926b41`. Read-only; no branch was changed, nothing was built.

**Verdict: fit after the listed corrections.** One contradiction must go first (B1). It is small and touches a check, not the fee rule.

The rule itself holds. From the lines alone I found no input on which two careful builders would get different cents, dates, flags or bytes. All 51 worked-example lines agree with a model I wrote from the design prose.

Two accepted rulings (the five bits, the late fee on the statement text) are not in this text yet. The final text of version 3 will therefore differ from the one inspected here; see S1.

Prefixes are shortened: RULES-, ENGINE-, WORLD- and PROOF- stand after `NC-GYM-CARD-`.

## 1. Blocking

### B1. General sentences of the worked examples are false for five cases, and the attack must enforce them

- **Where:** `rules-design.md` §10.3, the list before F0; PROOF-1070; `proof-design.md` §9.4.
- **Words:** "S0 closes on 21,184 and is due on 21,207, S1 closes on 21,215 and is due on 21,238. `cut_day` is `closing_day + 1`."
- **Fault:** the sentences carry no exception, and five cases break them. The sentence before them excepts F17 and F18 only in that a late statement "is due later".

| Case | S0 closes, cut, due | S1 closes, cut, due | Line |
|---|---|---|---|
| F10 in 2027 | 20,854, 20,855, 20,877 | 20,882, 20,883, 20,905 | STMT-089 |
| F10 in 2028 | 21,219, 21,220, 21,242 | 21,248, 21,249, 21,271 | STMT-090 |
| F11 | 21,458, 21,459, 21,481 | 21,489, 21,490, 21,512 | STMT-091 |
| F17 | as stated | 21,215, **21,245**, **21,267** | STMT-097 |
| F18 | 21,184, **21,198**, **21,238** | 21,215, **21,240**, **21,267** | STMT-098 |
| F19 | 21,485, 21,486, 21,511 | 21,516, 21,517, 21,541 | STMT-099 |

- **Why it blocks:** PROOF-1070 requires every value stated "in tables, in the text of the case and in general sentences" of each program by itself. Taken as worded, correct programs fail. A builder must either break the line or decide alone which sentences to drop.
- **Smallest correction:** "Except in F10, F11, F17, F18 and F19, whose days the case or its line in `rules-specs.md` states, S0 closes on 21,184 and is due on 21,207, and S1 closes on 21,215 and is due on 21,238. `cut_day` is `closing_day + 1` except on S1 of F17 and on S0 and S1 of F18."

## 2. Sequence: what this text does not hold yet

### S1. Two accepted rulings are still to be written in

`out/rulings/RULINGS-LIST.md` §3.1 records both as accepted for version 3.

1. **Five bits for overtaken payments.** The present text says the opposite in several places. RULES-AUTH-051 and 053, HR-30 and §16 item 3 still give an overtaken payment no effect. RULES-WIRE-145 and 146 (versions 2 and 3 give equal bytes when no mark is set, or when the amounts are 0) become false for a stream with gaps in its payment numbers.
2. **The possible late fee on the statement text.** RULES-STMT-063 and 064 and PROOF-1052 and 1053 print the fee charged and the year's total, not the fee that may come.

**Recommendation:** make the corrections below in the same edit that folds these two in, then have only the changed lines inspected once more. Fee code that does not touch payment credit could start before that; the credit of payments, V21, V22 and WIRE-145/146 should not. This order is the cheaper one to reverse.

### S2. PROOF-1097 has to be done before version 3 code

It asks for texts printed by a program "that knows the rules versions 1 and 2 alone". Once version 3 code has landed, they can only come from an older revision.

### S3. The branch is behind the line

It left at `96926b41`, before the manifest gained its line `identity`. RUN-147, RUN-201 and WORLD-362 are already worded for both states. `PLAN.md` reports 16 conflict hunks and sentences that merge cleanly and are then wrong (WORLD-325, WORLD-339). I did not check that report.

## 3. Other findings

| # | Where | Words | Fault | Smallest correction |
|---|---|---|---|---|
| N1 | RULES-STMT-088 | "a `PAYMENT` of 30,000 cents ... at 2028-01-25T00:00:00Z" | The TICK that closes the due day carries the same instant, and the line does not say which stands first. Before it: no fee. After it: 2,500. Only the design (F9) says "also stands after that TICK". A line has to stand alone | "directly after the TICK and the CHECKPOINT of that instant" |
| N2 | `rules-design.md` §13 | row "The statement names the late fee that may be imposed" | Listed as used, but §6.4 says the amounts "are in no slot" and no line prints them | Goes away with S1 item 2. The clause and comment 7(b)(11)-4 want the highest fee together with a sign that it may be lower, so the phrase needs "up to", not the bare amount |
| N3 | `rules-design.md` §6.4 | "Their dates may be left out where no delay in crediting causes a charge, and none does" | In version 3 a payment credited one step later, across the end of the due day, brings a fee. 1026.7(b)(3) allows the omission only where a delay brings no charge | Limit it to version 2; for version 3 say that the clause asks for the dates and the statement lacks them |
| N4 | `rules-design.md` §1 and §13 | "limits a late fee to $8" | $8 is a safe harbour, not a limit on every late fee. 1026.52(b)(1)(i) allows a cost-based fee, and (E) gives smaller issuers $32 and $43 | "has a safe harbour of $8 for a late fee, higher for smaller issuers" |
| N5 | `rules-design.md` §15, "Cut-off" | "Later than the regulation asks" | 1026.10(b)(2)(ii) means 5 p.m. at the place named for receiving payments. 00:00 UTC is 16:00 in Pacific standard time. Keeping UTC is ruled; the claim is still too wide | "Met where the place of receipt keeps UTC-7 or a time east of it" |
| N6 | `rules-design.md` §6.6 | "There is no waiver and no reversal" | 1026.10(c) asks for a reversal when a payment is credited too late to avoid a charge. The text does not name the clause | One sentence: by the day of receipt of §6.5 this happens to no payment that is credited; the overtaken payment is the exception until S1 is written |
| N7 | RULES-SETTLE-091 | "shall not count the cycle in which it was missed as one in which a late fee was charged" | Names an inner step, not something a test can see | "shall not choose `LATE_FEE_REPEAT` at a later due test because of that cycle" |
| N8 | RULES-SETTLE-072 and 074 | "shall take the whole `minimum_due` ... as the upper limit"; "shall charge no second late fee" | Both follow from SETTLE-069 and 070 and add no case. Testable only through examples | Keep them, and name their examples (F6; F0 between two due days) |
| N9 | WORLD-366 | "because a payment came after its due day" | The table named does not show a cause | Drop the clause |
| N10 | PROOF-642, `proof-design.md` §12.2 and §1.1 | "only where that version is 2"; "holds for one of version 3 as well" | Together they would print version 2 for a version 3 stream. Harmless now, since `measure` takes no version 3 stream | "from version 2 on, the version of the stream", or add that `measure` refuses version 3 |
| N11 | the worked-example lines | "the stream consists of" | No line names END_OF_STREAM, but the attack runs these cases through `card-year run`, which refuses a stream without it. Only `proof-design.md` §9.3 says so | One sentence in `rules-design.md` §10.3: the attack adds END_OF_STREAM, which changes no value |

**Form.** The new lines follow the EARS patterns, state their scope and are testable, apart from N7 to N9. Two remarks, no correction asked: the shared precondition of SETTLE-069 to 074 is most of 170 to 200 words each time, and STMT-079 and 080 hold 95 values each, so a failing test should name the field.

## 4. The earlier blocking findings

All five are answered in the text as it stands.

| Report | Finding | Now |
|---|---|---|
| `m-a6-ew-A` B1 | who supplies the default amounts | `rules-design.md` §2.1: "The defaults belong to whoever makes the manifest"; "A version 3 manifest without one of the two lines is refused like one that lacks any other line". WIRE-143, WORLD-341 and 360 agree |
| `m-a6-ew-A` B2 | the line `identity` | RUN-147, RUN-201, WORLD-362: "and in the line `identity`, where the manifest has one" |
| `m-a6-ew-A` B3 | the wide minimum | TICK-027: 3,000 where `minimum_due` is 65,536 and `LATE_FEE_FIRST` is 3,000; also TICK-028 and the case `wide-minimum` |
| `m-a6-proof-A` B1 | which versions are refused | PROOF-666: "other than 1, 2 and 3, also one that the manifest reader refuses for another reason first" |
| `m-a6-proof-A` B2 | when and how far stated values are judged | PROOF-1070 now says both. Its extent ("general sentences") is what makes B1 above a fault |

**Sample of the others:**

- **Rules text:** NB-1 to NB-11 looked at (NB-12, joins with other documents, only for the parent's §5). All but one are answered, among them the new cases F14 to F20, STMT-078 to 100 and the sentence on `open_to_buy`. NB-9 (SETTLE-072) was kept as a line on purpose.
- **Engine and world text:** NB-1 to NB-10 and fork 1 answered, for example WORLD-365 and 366, RUN-200, WORLD-363, and WORLD-235 now `[ ]`.
- **Proof text:** NB-1 to 11, 13, 14 and forks 2 and 3 answered. NB-12 is answered for PROOF-1081 ("with the fee amounts given there"); 1069, 1078 and 1060 stay compound, which is a matter of form. NB-15 is answered in `card-year-design.md` §5; `gym/card-year/README.md` still lists fees among rules that do not exist, which is true until there is code.

## 5. The examples, worked again

I wrote a model from `rules-design.md` §2, §5 and §6 alone and compared it with the text.

| What | Result |
|---|---|
| Worked-example lines SETTLE-077 to 090 and STMT-065 to 101 (51 lines, 1,046 values; F0 to F20) | no difference |
| F0 to F20 in the design, with its table of run ends | compared by eye with those lines; they agree, except B1 |
| Version 2 example, §10.2 | no difference |
| `calendar-fees`, 28 cycle days by 4 accounts | no difference |
| `wide-minimum`, `wide-amount` | all four rows agree |
| "at most 121 statements" (§2.3) | right |
| STMT-060; the planted images of V24 and V25 (PROOF-1062) | by hand; they agree |
| Kill plans aimed at F0; the count of 25 fee streams | by hand; they agree |
| Late-fee mutants of `proof-design.md` §11.2 | each traced by reading to a case that catches it |

The text leaves one figure open: STMT-088 (N1).

**Not worked:** the known-answer records in hexadecimal, the pinned hashes, and whether the parameter set `fees` meets its floors (WORLD-350 to 357, 365, 366). For the last I have only the earlier inspector's word, given at `02a7685`; the set's values have not changed since.

## 6. Interplay with what exists

- **Order at a settlement.** Payments are credited first. Then each closed day runs its due tests with the fee, then its closes. Then open-to-buy, then WORLD. `rules-design.md` §6.1, SETTLE-009 and `engine-design.md` §4.1 say the same.
- **Payments.** Nothing is unsaid for payments in order. Overtaken payments wait for S1.
- **Past-due mark.** Set before the fee, also when the fee is 0 (F14). A repeat is decided by an earlier fee, not by a mark. F14 and F20 hold this.
- **Statements.** The close copies `cycle_late_fee` to the statement and resets it. The year's total is derived from `closing_day` (F19).
- **Kill and restart.** All the fee needs is in the image: `cycle_late_fee`, `posted_balance`, `past_due` and the `late_fee` of earlier statements. PROOF-1086 to 1089 hold this.

**Left unsaid or admitted:**

1. RUN-147 and RUN-201 refuse a foreign image only once a TICK was handled. Nothing says why an earlier image may be resumed under other fee amounts. It is harmless, because no amount acts before the first effective TICK. One sentence in `engine-design.md` would do.
2. Version 3 has no storage-fault run, no kill at every barrier and no merge-gate matrix. `proof-design.md` §13.2 says so. Results must not claim more.
3. A wrong mark together with its matching fee passes every invariant (`rules-design.md` §7). Only the comparison with the oracle and the stated values catch it.

## 7. Law and network rules

**Opened by me today** through the eCFR service, issues of 2026-12-22 and 2024-05-01: 12 CFR 1026.2, .5, .7, .10, .11, .52 and Supplement I. My files have the SHA-256 sums that the registry (six sections) and `rules-design.md` §13 (1026.52 of 2024-05-01) state.

| Cite | Finding |
|---|---|
| 1026.5(b)(2)(i); (b)(2)(ii)(A)(1) and (2) | right |
| 1026.7(b)(1), (2), (5), (6)(iii), (10), (11)(i)(A), (13) | right |
| 1026.7(b)(3) | cite right, conclusion wrong for version 3: N3 |
| 1026.7(b)(11)(i)(B) | cite right, not carried out: N2 |
| 1026.10(a) | right |
| 1026.10(b)(2)(ii) | cite right, claim too wide: N5 |
| 1026.11(a)(1) to (3) | right |
| 1026.2(a)(4), comment 2(a)(4)-3 | right |
| 1026.52(a)(2)(i) | right |
| 1026.52(b)(1)(ii)(A), (B), (E) | amounts right in both issues ($30 and $41; $8, $32 and $43); called a limit: N4 |
| 1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1.i to iii | right |
| 1026.52(b)(2)(ii), comment 52(b)(2)(ii)-1.i | right |
| comments 52(b)(1)(ii)-1.i, -1.i.A, -2.i.J, -4 | right |
| comments 7(b)(6)-3.i, -4; 7(b)(11)-1, -2 | right |
| 89 FR 19128 | the Federal Register index gives this number for "Credit Card Penalty Fees (Regulation Z)", 15 March 2024. I did not read the rule |

**Not opened:** the court order of 15 April 2025 (the copy I tried answered 403), so I confirm neither its date nor its effect. ISO 20022 cain.001 and cain.003 were not tried; the text itself marks them "reported, not opened" and claims no field. The version 3 text relies on no card-network rule beyond those names.

**A correction already exists.** `origin/claude/rules-cite-fixes` (`b7313a4e`, `1fcc25b0`), built on this branch, rewrites the places of N2 to N6 in much the same way. I read its diff of `rules-design.md` after noting N2; N3 to N6 I then checked against the regulation myself. Its sentences on the stay of 10 May 2024 rest on orders I did not open. I recommend taking its wording rather than writing it anew.

## 8. What I did not read

- **Not at all:** the HLD, all code, `gym/card-year/README.md` but for one search, and the oracle and pipeline branches.
- **Unchanged parts:** those of the engine, world and proof leaves and of `card-year-design.md` only where a changed line led there. A contradiction with an unchanged line elsewhere in them can have escaped me.
- **In part:** `docs/lid/workflow.md` (phases 3 and 4, EARS), `PLAN.md`, `CONFLICTS.md`, `LINES.md`.
- **Independence:** I read the three earlier reports and part of `PLAN.md` before writing this, so sections 2 and 4 are not a fully cold reading. My model has one author and was checked by nobody else.
