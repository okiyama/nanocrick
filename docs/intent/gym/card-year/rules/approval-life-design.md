---
parent: rules
prefix: NC-GYM-CARD-RULES-LIFE
---

# rules — The Life of an Approval (rules version 4)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Specs: `approval-life-specs.md` (`NC-GYM-CARD-RULES-LIFE`)
Examples: `approval-life-examples.md`
Decision: `../decisions/approval-life.md`

## 1. Context

In rules versions 1 to 3 a hold ends in one way, by its clearing. A purchase that is never submitted keeps its hold for the rest of the run. Version 4 is version 3 and **expiry**: a hold ends when its term has run out, and a clearing that comes later is posted in full and flagged.

Version 4 is all settlement. It has one run parameter more than version 3, one more value of `APPROVAL.state` and one more bit of `APPROVAL.flags`. It adds no record kind, no record byte, no slot byte, no response code and no rule at intake. "Version 4" as a mark means every run with `R >= 4`, as `rules-design.md` §1 says for the other versions. Below it the value and the bit named here never occur, and every output is what `rules-design.md` gives.

A run with `R = 3` and one with `R = 4` over the same stream, with the same `RUN_TAG` and the same other parameters, do not differ at all when no approval expires in the second.

## 2. Terms

| Term | Meaning |
|---|---|
| Term | How long a hold may last: `HOLD_DAYS` days of 86,400 seconds, counted from the step that confirmed the approval |
| Expire | Of an open approval: to end at a settlement step that closes a day, because its term has run out |
| Late clearing | A `CLEARING` whose amount is posted to an approval that has expired |

## 3. The Run Parameter

| Name | Meaning | Accepted | Default |
|---|---|---|---|
| `HOLD_DAYS` | version 4: the term of a hold, in days | `1 ..= 3,660` | none; 7 for a version 4 run |

It reaches a run as the fee amounts do. The manifest of a version 4 run always states it, on the line `hold_days`; whoever makes the manifest states 7 when flags or a named set give no value; a version 4 manifest without the line is refused. The oracle always receives it, as the field `hold_days: u32` of its `Params`. In a run with `R <= 3` it is no parameter: a program that is handed a value other than by a manifest does not read it, refuses no run because of it, and gives the outcome it would give without it.

## 4. The APPROVAL Slot

No byte changes its place or its owner. Two fields take a further value in version 4, both written at settlement:

| Off | Field | Version 4 adds |
|---|---|---|
| 48 | `state` | 4 `EXPIRED`: the term ran out before a clearing was posted; final |
| 50 | `flags` | bit 2 `AFTER_END`: posted after the approval had expired |

`settled_s` keeps its meaning, the stored second of the step that last changed `state` or `posted`. An expiry changes `state` and a late clearing changes `posted`, so both set it. While an approval is `OPEN` it is the second of the step that confirmed it, which is why the term needs no byte of its own.

`OPEN` can move to `CLEARED` or to `EXPIRED`. `EXPIRED` is final: a late clearing is posted, sets flags and never brings a hold back. The slot stays that of its request to the end of the run, so a clearing of any age finds it.

## 5. Settlement

Every step does what `rules-design.md` §6 says. The approvals of an account (§6.3 there) have a third rule in version 4, after the confirm and the post rule. It applies to each approval in its turn and takes its conditions from the slot as the post rule left it.

**Expire.** When the step closes at least one day, `state = OPEN` and `now − settled_s >= HOLD_DAYS × 86,400`, with `now` the stored second of `S`:

- `LEDGER.confirmed_holds −= hold`, then `hold = 0`;
- `state = EXPIRED` and `settled_s = now`.

What counts is the second of the step and not the end of the day that it closes. A step at 12:00 on 9 January closes 8 January, and it ends a hold whose term ran out at 10:00 on the 9th (example L31). It ends every hold of the account that is past its term, however many there are. The difference is taken on exact integers. `posted`, `flags`, the balances and the counts of the cycle do not change. The step closes a day when `S / DAY_NS > p / DAY_NS`, with `p` as in `rules-design.md` §6.4: the time of the last effective TICK before it, or `START_NS`.

**Post** has a fourth case. As for every approval it applies when `legs` bit 1 is set and `posted = 0`, with `k = clearing_amount`:

| `state` after the confirm rule | Holds | Flags | New `state` |
|---|---|---|---|
| `EXPIRED` | — | `AFTER_END`, and `OVER_CLEARED` as well when `k > request_amount` | `EXPIRED` |

As in every other case `k` goes in full to `posted`, `posted_balance` and `cycle_purchases`, and the count of the cycle rises by 1. Nothing asks whether the account's open-to-buy covers it.

The credit of the payments, the due tests with their late fees, the cycle closes and the open-to-buy pass follow as before. The last of them comes after the expiry, so the step's own `open_to_buy` includes the released credit.

Consequences:

- A hold confirmed at 10:00 on 1 January expires with a term of seven days at 00:00 on 9 January. One confirmed exactly at midnight expires exactly seven days later. With a TICK at every midnight a hold lasts, in stored seconds, at least its term and less than a day longer.
- The step posts before it expires. A clearing in the window that ends with the expiring step is in time: the approval becomes `CLEARED` and carries no flag.
- An approval confirmed by a step does not expire in the same step, because the term is at least one day and no time has passed.
- An approval whose `AUTH_RECORD` arrives a window late has a term that starts late. One without that leg stays `PENDING`: it has no hold and does not expire.
- After missing TICKs, the next step that closes a day posts everything it finds and then expires what is left. An approval confirmed late by such a step has its whole term before it.
- The decisions of the window that ends with the expiring step were taken against the credit still held. The first decision after that step has the released credit.
- A late clearing is posted although its credit may have been spent. `open_to_buy` can fall below 0.
- A second clearing has no effect, before or after the expiry, as for every approval.
- A statement shows what was posted in its cycle. An expiry leaves no trace on it, and a late clearing is a purchase of the cycle in which it was posted.
- Expiry moves no money that is owed. It changes no balance, no minimum payment, no past-due mark and no late fee. A late clearing raises the balance of the next statement like any other, and with it the minimum payment that may be missed.

## 6. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. V1 to V25 hold in version 4, two of them in a wider form:

| Id | In version 4 |
|---|---|
| V11 | `OVER_CLEARED` implies `CLEARED` or `EXPIRED`, `response = APPROVED`, `posted > request_amount` and `NO_APPROVAL` clear |
| V18 | `state` moves along the transitions of §4, so `OPEN` to `EXPIRED` as well, and a cut statement does not change |

Five are new. All hold at every barrier of every stream.

| Id | Read from | Invariant | Catches |
|---|---|---|---|
| V26 | one table | No approval with `state = OPEN` has `D − settled_s >= HOLD_DAYS × 86,400`, with `D` the stored second at which the last closed day ended: that of `(p / DAY_NS) × DAY_NS`, with `p` as in V12 | a hold that never ends |
| V27 | one table | `AFTER_END` is set exactly when `state = EXPIRED` and `posted` is not 0 | a late clearing without its mark, or a mark without one |
| V28 | one table | `state = EXPIRED` implies `legs` bit 0 set, `response = APPROVED`, `hold = 0` and `NO_APPROVAL` clear | an end without a hold before it |
| V29 | two tables | An approval that is `OPEN` at a barrier and `EXPIRED` at a later one has at the later one a `settled_s` at least `HOLD_DAYS × 86,400` greater | a hold that ends too soon |
| V30 | two tables | An approval that is `OPEN` at two barriers has the same `settled_s` at both | a term that something renewed |

Without V30, a program that renews the term again and again satisfies the others: its holds end late by their own `settled_s`, which V26 and V29 trust.

A checker needs `HOLD_DAYS` beside the other run parameters. In a run with `R <= 3` it neither evaluates nor names V26 to V30. A checker without an earlier table evaluates neither V29 nor V30.

**What they do not show.** Some wrong programs satisfy all of them, in every run or in most. The comparison with the oracle finds these, and the examples named state the right values:

| Wrong program | Examples |
|---|---|
| A hold ends at a step that closes no day, once its term is over | L1, L25 |
| The term is compared with the end of the last closed day and not with the second of the step | L31 alone |
| Expiries are looked for before the step posts | L4, L6, L9 |
| An expiry writes the second at which the term ended into `settled_s` | L1, L3 |
| An expiry writes the midnight before the step into `settled_s`. V29 sees it only where that midnight lies before the end of the term | L10, L31 |
| A step ends one hold of an account and leaves the others. V26 sees it only where the step stands at midnight or a day is closed in between | L31 |
| A late clearing leaves `settled_s` | L5, L25 |
| A late clearing above the approval has no `OVER_CLEARED`. V11 says what the flag implies, not when it has to be set | L7, L27 |
| A late clearing is left out of `cycle_purchase_count`, or an expiry is counted there. No invariant reads the counts of purchases, at any version | L5, L1 |

For a stream in which every clearing stands after both legs of the approved request it names, for no more than its amount, and before any TICK that expires its approval, no approval has a flag set at any barrier. A well-formed stream (`rules-design.md` §9) is such a stream.

## 7. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Stand-in | Only an open approval has a hold and a term. An approval that waits for anything stays `PENDING` and does not expire. Bytes 32 to 39 and the response codes are untouched |
| The rest of the account | A late clearing is a purchase of the step that posts it. LEDGER, AUTH and STATEMENT gain no byte |
| Disputes | `AFTER_END` and `OVER_CLEARED` mark what a cardholder may contest. Version 4 leaves byte 51 to the area that `rules-design.md` §12 holds it for |
| A rule added to a running year | Version 4 leaves bytes 40 to 47 free. Version 5 uses 40 to 45 of an AUTH slot (`mid-year-rule-design.md` §3) |

## 8. House Rules and Sources

| Id | Rule | Value |
|---|---|---|
| HR-L1 | Term of a hold | 7 days, one for every approval and merchant; a run parameter |
| HR-L2 | Start and end of the term | it runs from the step that confirms. The hold ends at the first step that stands at or after the end of the term and closes a day |
| HR-L3 | Clearing after the end | posted in full, also above the credit limit, and flagged |

| Used for | Source | Grade |
|---|---|---|
| A final authorization is reported to have a period of 7 days, a preauthorization one of 30 | Transaction Processing Rules 2.7 and 2.8 | read as a summary |
| The period is reported to run from the approval, and the issuer to release the hold when it ends | Transaction Processing Rules 2.8 | read as a summary |
| The amount charged may exceed the amount held | comments 55(b)(3)-4.iii and 56(b)(2)-1.ii, Supplement I to 12 CFR Part 1026 | opened and verified |
| An issuer may pay a transaction above the credit limit without the cardholder's consent if it charges no fee for it | comment 56(b)(2)-1, the same | opened and verified |

The grades and the edition of the manual are those of `../card-year-design.md` §8. Every value above is the card year's own. The card year claims no conformance to the manual, and departs from what is reported of it in three ways: it has one term instead of one for each kind of authorization, and no message that extends it; a hold can outlast its term by up to a day, because it ends at a day boundary; and an approval recorded a window late has a term that starts late.

**Models.** `gym/card-year/third-model/approval-life/` holds two models of this area in Python, each written from the requirement lines and apart from the pipeline and the oracle. `python3 check.py examples` there holds both to every value of `approval-life-examples.md`; `check.py vectors` holds both to the 240 streams saved in `vectors.json`; `check.py compare` runs them against each other on seeded streams. They are a check on the text and belong to no gate.

## 9. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/approval-life.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file of the area | Sections of `rules-design.md` and the next free numbers of its facets | The area reads as one piece, and the base stays the text of what every version shares. |
| **Lines of the base that version 4 changes** | Bounded there to `R <= 3`, with a line here for 4 and higher | A table of replaced lines in this area's specs | A reader of one line sees for which versions it holds. |
| **Start of the term** | The step that confirms | The request's timestamp | A leg's timestamp decides nothing in these rules. |
| **When a step looks for expiries** | When it closes a day | At every step | A hold ends at a day's end like everything else that falls due by date, and a program has to look once a day and not once an hour. |
| **`HOLD_DAYS` range** | `1 ..= 3,660` | 0 as "never expires" | Version 3 is the run without expiry. The upper bound is that of `DAYS`. |
| **State of an expired approval that is then cleared** | Stays `EXPIRED`, with `AFTER_END` | `CLEARED` with the flag | A final state stays final, as for a clearing against a declined request. |
| **Order of post and expire** | Post first | Expire first | A clearing that arrived before the step is in time. Expiring first would flag it as late. |

## 10. Requirement Lines

The lines are in `approval-life-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-LIFE-…`.

| Section | Lines |
|---|---|
| §1, a run without an expiry equals one of version 3 | 006 |
| §3, the run parameter | 001 accepted range, 002 accepted parameters, 003 default, 004 a manifest without the line, 005 not read below version 4 |
| §4, the slot | 007 `state`, 008 `flags` |
| §5, order of the rules | 009, 010 |
| §5, *Expire* | 011 `state`, 012 `confirmed_holds`, 013 `hold`, 014 `settled_s`, 015 what stays |
| §5, when it does not apply | 016 a step that closes no day, 017 a term not over, 018 the confirming step, 019 another state |
| §5, open-to-buy | 020 |
| §5, the fourth case of *Post* | 021 amount, 022 `state`, 023 `flags`, 024 `confirmed_holds` |
| §4 and §5, what no rule touches | 025 `settled_s`, 026 LEDGER |
| §6, the invariants | 027 V11, 028 V18, 029 V26, 030 V27, 031 V28, 032 V29, 033 V30 |
| §6, the checker | 034 one table, 035 below version 4, 036 no earlier table |
| §6, streams without a flag | 037 |

## 11. Open Questions

1. Whether an approval should say if it is an estimate or a final amount, with a term for each.
2. Whether a day boundary is close enough to the end of the term, or every step should look for expiries.
