# Inspection A: the life of an approval (provisional rules versions 4 and 5)

Inspected: `claude/sk-approval-life` at `2495dcf`, files `docs/intent/gym/card-year/rules/approval-life-{design,specs,examples}.md`, against `rules-specs.md`, `rules-design.md`, `../decisions/approval-life.md`, `AGENTS.md`. Read 25 December 2026, 12:22 to 12:40 UTC. The worktree was not changed. The inspector saw nothing of the drafting; `FOR-INSPECTOR.md` and the author's `REPORT.md` were read, the author's `evidence/` scripts were not.

## Counts

- Requirement lines: 118 (`LIFE-001` to `LIFE-118`), ids unique and contiguous, all `[ ]`, all in house form with a source.
- **Blocking: 2.** Non-blocking: 14. Forks: 4.
- Examples recomputed: 51 of 52 with an independent model (1,622 values, 0 mismatches); X3 checked by hand (9 rows, all follow).
- Known-answer records `LIFE-028` to `LIFE-030`: bytes and CRC reproduced.

## BLOCKING

### B1. The replacement table misses `STMT-027`, which contradicts version 5 when parts fall in two cycles

- Where: the table at the top of `approval-life-specs.md`; `STMT-027` of `rules-specs.md`; `LIFE-075`, `LIFE-076`; `STMT-018`.
- `STMT-027` names no version, so by the preamble it holds at `R = 5`: a statement's `purchases` is "the sum of `APPROVAL.posted` over exactly those approvals of the account that were posted by settlement steps after the one that cut the account's previous statement". In version 5 `APPROVAL.posted` is cumulative over cycles.
- Input: example P13 with a second cycle close (cycle day 3, `DAYS` of 60). Part 0 (12,000) is posted before the first cut, part 1 (18,000) after it. `STMT-018` with `LIFE-076` gives the second statement `purchases` 18,000. `STMT-027` gives 30,000, the whole `posted` of an approval posted in that cycle. Two model writers build different statements. `INV-003` and `INV-004` together hold only with 18,000: after the close the balance of 30,000 must equal the previous 12,000 plus `purchases`.
- Smallest fix: add `STMT-027` to the table for `R = 5`, replaced by "the sum of the amounts that the post rule added to `posted` in those steps" (the `d` of `LIFE-074`). `STMT-025` ("every clearing that the step posts") can stay.

### B2. The departure from the draft has no row in "Provisional answers", and the first line of each file says otherwise

- Where: design §9; line 1 of all three files; draft §3.2 A (heading "from the last step that changed the approval"), §4 ("A posted part renews the term, because `settled_s` moves with it") and §5 item 3 (the invariant "with nothing posted").
- The text decides the opposite of the draft's recommended slice: `LIFE-066`, `LIFE-078` (clause "if `state` was other than 1"), `LIFE-091`, design §2 "Term", §7, HR-L2. It is recorded in Decisions & Alternatives, which is where a choice between readings goes. This is not a reading: it overrides a recommendation that is still before Julian, and a reader of §9 is not told he is being asked. The draft and the design, both in the tree, now state opposite rules.
- Fork 5 of `FOR-INSPECTOR.md` (a partial reversal does not renew the term) follows from the same choice and belongs in the same row.
- Smallest fix: a row 7 in §9, "Does a posting or a partial reversal renew the term? Draft: yes. Taken here: no", with what changes under the other answer: `LIFE-066`, `LIFE-078`, `LIFE-091`, `LIFE-101` (regains "with nothing posted"), examples P1, P4, P6, P7, P12, P13, R10, R11, R15, design §10 row "Interest". And a first line, or a sentence under it, that names the one point not built on the recommendation.

## NON-BLOCKING

1. **`LIFE-073` names `SETTLE-048`, which the table says is replaced at `R = 4`.** `SETTLE-048` leaves `settled_s` unchanged when neither confirm nor post applies; `LIFE-060` sets it at expiry. Fix: "`SETTLE-032` to `SETTLE-047`".
2. **`R = 4`, states 2 and 4 with `posted` not 0: no line says "not posted again".** The table keeps `SETTLE-032` to `SETTLE-047` "for states 0, 1 and 3", so `SETTLE-046` is not stated for `CLEARED`, nor for an `EXPIRED` approval already posted (`LIFE-068` needs `posted = 0`). No line posts there either, so nothing is built wrong; say that `SETTLE-046` holds in every state.
3. **`LIFE-056`: "when a settlement step applies the confirm rule to an approval".** `LIFE-053` and `LIFE-054` apply the confirm rule to every approval reached. Read alone, `LIFE-056` then stamps `settled_s` on every approval at every step. `LIFE-097` forbids that reading. Fix: "when the confirm rule moves an approval from state 0 to 1 or 3".
4. **`LIFE-100` does not say "on exact integers".** For every approval confirmed after the last closed midnight the left side is negative. `LIFE-057` says it; `AGENTS.md` invariant 4 makes wrapping arithmetic the default.
5. **No invariant can see the departure.** A model in which a posting to an open approval moves `settled_s` (the draft's rule) passed every `LIFE` and `INV` predicate in 6,000 random streams; only examples catch it (P1, P4, P6, P7, P12, P13, R10, R15), and model writers do not get the examples. A two-table predicate would: an approval `OPEN` at two barriers has the same `settled_s` at both.
6. **`INV-019`, `INV-020`, `INV-021` are not extended.** No line says that `LIFE-107`, `LIFE-109` and `LIFE-112` are not reported at a barrier that is not clean or without the stream, which `LIFE` predicates a checker evaluates from one table, that `LIFE-101` and `LIFE-102` need an earlier table, or that a checker at `R = 4` names none of the `R = 5` predicates (as `INV-035` and `INV-038` do for their versions).
7. **World leaf: the `year` set has `N = 2,048`** (`world-design.md` line 987) and `LIFE-003` refuses it at `R = 5`. Design §3 gives "1,024 for a full year" with no requirement line, and §10 has no row for the world, engine or proof leaves. The need (a smaller `N`; purchases never cleared, split and reversed; refusing parameters under which an ordinary clearing is late, draft §4) is recorded nowhere for the lane that owns it.
8. **Terms defined in section prose, not in the line.** `stands` and `rest` (before `LIFE-085`; `LIFE-094` and `LIFE-118` use `stands` from another section), "these conditions" in `LIFE-095`, "clean" in `LIFE-107`, `LIFE-109`, `LIFE-112`. `LIFE-118` "cleared for more than it stands at" means the sum of its taken parts against `max(0, request_amount − reversed_amount)`; say so.
9. **"Ended" includes state 3 in the preamble, `AFTER_END` does not.** `LIFE-082` and `LIFE-113` are explicit (2, 4, 5), so there is one reading; design §5 glosses the flag as "posted after the approval had ended". A second posting to a `DECLINED` approval keeps `flags` 1.
10. **Source wording stronger than the source.** See "Sources" below: `LIFE-066` and the Decisions row "by 2.10.1.1 a part does not restart it"; `LIFE-091` "only".
11. **`LIFE-052`'s 60 minutes** hold only for streams whose TICKs are at most 3,600 seconds apart. The line says so; nothing in the rules bounds the spacing.
12. **`LIFE-093` "on its account"** reads as the cardholder's account; "on its behalf" is the phrase used elsewhere.
13. **Design §5, `settled_s`: "version 5"**. Expiry and a late posting set it in version 4 as well (`LIFE-060`, `LIFE-072`).
14. **A card network is named in a specs file** ("the public Mastercard manual", Sources paragraph). It is a source, not a party; `rules-specs.md` and `rules-design.md` name none. Check against the house form.

Also for the record, choices the draft left open outside its six questions, each with a Decisions row and no row in §9: the end state with nothing left to hold (fork 4), a posting to a `PENDING` approval (fork 6), `N <= 2,047` instead of a count that wraps (fork 10). I read these as readings under the standing answer, unlike B2.

## FORKS (both readings stated, no choice made)

| # | Where | Reading 1 | Reading 2 | Input on which they differ |
|---|---|---|---|---|
| F1 | `STMT-027` at `R = 5` (B1) | `purchases` is what the cycle's steps added | `purchases` is `posted` of the approvals posted in the cycle | P13 with a second statement: 18,000 or 30,000 |
| F2 | `LIFE-073` with `SETTLE-048` against `LIFE-060` | expiry stamps `settled_s` | `settled_s` stays, since neither confirm nor post applied | L1 at 9 Jan 00:00: 777,600 or 122,400 |
| F3 | `LIFE-100`, sign of the difference | exact integers | wrapped unsigned | any approval confirmed at 10:00, barrier the same day: holds or fails |
| F4 | Start of the term | the step that confirms (text) | the approval's own date (manual 2.8) | L13: expiry on 10 Jan or 9 Jan. Design §11 names it as a departure |

## The cases the dispatch asked about

Each has one outcome under the lines; values from my model.

| Case | Outcome | Lines | Example |
|---|---|---|---|
| Clearing after expiry, `R = 4` | posted in full, `EXPIRED` stays, `flags` 4, or 6 above the request, `settled_s` the posting step | `LIFE-068` to `LIFE-072` | L5, L7, L8, L12, L17 |
| Clearing after expiry, `R = 5` | the same; 35,000 against 30,000 gives `flags` 6 | `LIFE-074`, `LIFE-082`, `LIFE-094` | P4 (4 only); 6 not shown |
| Above the approved amount | posted in full; `OVER_CLEARED` once the approval has ended | `SETTLE-039`, `LIFE-094` | P6, P9, P11 |
| Twice, same part | second dropped whole, also with other amount or `more` | `LIFE-046` | L6, P7, P8 |
| Twice, two part numbers | both posted; second final sets `legs` bit 3 | `LIFE-044` | P9 |
| No approval | posted, `CLEARED`, `NO_APPROVAL`; later parts add `AFTER_END` | `LIFE-079`, `LIFE-081`, `LIFE-082` | P10 |
| Declined, two parts | both posted, state 3, `flags` 1 | `LIFE-080`, `LIFE-081` | not shown |
| Reversal after a part, rest left | hold falls to `stands − posted`, stays `OPEN`, term not renewed | `LIFE-085`, `LIFE-086`, `LIFE-091` | not shown (12,000 posted, total 10,000: hold 8,000) |
| Reversal after a part, nothing left | `CLEARED`; `OVER_CLEARED` if `posted > stands` | `LIFE-088`, `LIFE-094` | R10 (no flag); flag case not shown |
| Reversal after the last clearing or after expiry | no money back; `OVER_CLEARED` if `posted > stands`, in a later step | `LIFE-092` to `LIFE-094` | R5, R12, R15 |

**Counts of days.** The term is `HOLD_DAYS × 86,400` seconds on stored seconds, so no calendar enters it. Recomputed: L1 (10 hours short on 8 Jan, expires 9 Jan), L2 (equality, 604,800), L3, L13, L18 (22 Feb to 1 Mar 2028 across 29 Feb: 1,936,800 to 2,592,000), L19 (25 Dec to 1 Jan 2029: equality), L16 (cycle close in the same step), L20. `START_DAY` 21,215 is 1 Feb 2028 and 21,519 is 1 Dec 2028. Not shown: the TICK at `END_NS` as the expiring step (hold confirmed 24 Jan 10:00 expires at 1 Feb 00:00, `settled_s` 2,764,800).

## Examples

- 51 examples recomputed by `evidence/inspect-a/run_examples.py` over `model.py`, which I wrote from the two specs files before opening the examples: every state, amount, flag, `settled_s`, ledger value, `open_to_buy`, intake outcome, the two `recon_breaks` statements and four fields of each shown statement. **No example fails to follow from the lines.**
- Not recomputed by script: `minimum_due`, `cut_day`, `due_day`, `late_fee` of the three statements (checked by hand against `INV-006` and `INV-030`: they agree).
- Cases with no example: a late clearing above the request at `R = 5`; parts on a declined request; a reversal after a part that leaves a rest; a reversal after a part that over-reverses while open; expiry at `END_NS`. Values are in `evidence/inspect-a/extra.py`.

## Provisional answers

All six questions of draft §6 have a row in design §9, and each row says what changes under the other answer. Missing: B2.

## Sources: what I could and could not open

- **Mastercard Transaction Processing Rules, 9 June 2026.** Direct download refused: HTTP 403 at 12:31 UTC. Read only through a summarising reader, over a stored copy of 09:03 UTC: characters 0 to 300,000 of 1,039,226 in three windows. The base text of 2.8 to 2.11.2 lies in the second window. I saw a model's report, never the wording. Not opened: the rest of the document.
- What that reading supports: 2.8, seven days for a final purchase authorization, counted from the approval date; the issuer releases the hold by the end; a lapsed amount counts as zero (`LIFE-005`, `LIFE-057` to `LIFE-059`, `LIFE-082`). 2.9, a further preauthorization extends the period. 2.10.1.1, codes 1403 and 1404, nothing after the final one, the issuer lowers the hold by each part and releases the rest at the final one, and **all presentments must fall within the time frame of 2.8** (`LIFE-014`, `LIFE-015`, `LIFE-043`, `LIFE-085`, `LIFE-086`). 2.11 and 2.11.2, the reversal states the amount that remains; release within 60 minutes of matching (`LIFE-012`, `LIFE-052`).
- **On the departure.** My reading of 2.10.1.1 says nothing on whether a part restarts the period. "Does not restart" is an inference from "all within the period of 2.8", and a sound one. The earlier paraphrase (`sources/mastercard-rules.md` §2.10) has no time-frame sentence at all, so it supports the departure less than the design's table suggests; the two summarised readings differ in coverage and do not contradict. `LIFE-091` "only a further preauthorization extends": 2.9 says it extends, "only" is inferred.
- **Manual and card year count alike in the usual case.** Seven calendar days from the approval date end at the midnight where the card year expires, whenever the confirming step lies on the approval's day or at the midnight that ends it (L1 to L3, L18, L19). They differ by a day when the record leg crosses midnight (L13).
- **Regulation Z, eCFR as of 2026-12-22, opened as text.** § 1026.12(e)(2): three business days from receipt of a credit statement. § 1026.7(b)(2): identification of each transaction. Comment 56(b)(2)-1: an issuer may pay an over-the-limit transaction without consent if it charges no fee; 1.ii, the $1 fuel hold and $50 purchase. Comment 55(b)(3)-4.iii: the $1,000 hotel hold and $1,100 charge. Each supports its line (`LIFE-068`, `LIFE-074`, `LIFE-093`, design §7 and §11).
- The specs' "Sources" paragraph ("opened through a summarising reader and not as text") matches what I found. The draft's "could not be opened" (§1) is out of date, as the author's report says.

## What I checked and found right

- Order of rules (`LIFE-053`, `LIFE-054`): posting before expiry, release before over-clearing, expiry last. Over-clearing before expiry loses nothing: an approval that expires has `posted < stands`.
- `LIFE-008` (2,802 streams) and `LIFE-009` (3,000 streams): equal but for `parts` and `legs` bit 2.
- `LIFE-099`: 10,114 orderings of a request, two parts and a reversal, with one repeat, TICKs between and the term running out between legs: one value of `posted`, `clearing_amount`, `parts`, `reversed_amount`.
- `LIFE-118`: 4,000 regular streams, 5,484 ended approvals, no flag.
- `LIFE-100` to `LIFE-114` with `INV-001`, `INV-002`, `INV-008` to `INV-010`, `INV-014`, `INV-016`: no violation in 6,000 random streams with odd TICK times and gaps of several days. A model without expiry is caught by `LIFE-100` and by 20 examples.
- Bounds: `32 × 99,999,999` fits 32 bits; `32 × 2,047 = 65,504`; `3,660 × 86,400` and the greatest stored second fit 32 bits.
- Every application check of a `REVERSAL` has reason 11, so their order cannot show. `SETTLE-049` and `SETTLE-057` hold: settlement writes only bytes 48 to 50 and 52 to 63.
- The branch adds three files under `docs/`, no engine file, no third-party PDF, no manual text.

## Where I looked hardest, and what I did not check

- Hardest: the replacement table against every base line that names an approval field, a clearing or a statement's purchases (found B1); `settled_s` in every rule; the invariants under fuzz.
- Not checked: `rules-design.md` beyond the sections the lines cite; the world, engine and proof leaves beyond one grep; whether card-year code or the oracle can implement the lines (nothing was built or run, no cargo command). My model has one account and `N = 4`; payments, late fees and statement content beyond `purchases`, `purchase_count` and `new_balance` are not in it. The fuzz finds contradictions among the lines as I read them, not a second reading of a line.

Scripts and log: `/home/claude/nc/out/sk-approval-life/evidence/inspect-a/` (`model.py`, `run_examples.py`, `fuzz.py`, `perm.py`, `extra.py`, `kat.py`, `run.log`).
