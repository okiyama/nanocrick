# Inspection of rules version 11 (disputes, the issuer's side), the text

**DO NOT MERGE.** Code lanes should not start from `78a76198` as it stands. Two findings block. Both have a small closing change, and the first change has been run.

Inspected: `0b46ff5a..78a76198` on `cc/v11-text`. Everything here is about that commit. The branch has since moved on (`408e82f0` and uncommitted changes, seen at 19:55 on 30 December), and I have not inspected that. My model was written from the text before I read the author's. Regulation Z was read in the eCFR issue of 2026-12-22. Paths below are under `docs/intent/gym/card-year/` unless they start otherwise. "S0" is the first statement: cut 2 January, due 24 January.

## Blocking

### B1. Money that is claimed again comes off twice

**Place.** `rules/disputes-specs.md`, `DISP-071` and `DISP-084` (through them 077, 086, 087 and 089), and `DISP-074` and `DISP-075` (through them 076, 078 and 083). Fault of the new text.

**What is wrong.** A first claim is denied or withdrawn after it counted for a statement. A second claim about the same money, for another reason, is opened after that statement's due day and is upheld. The first dispute then still holds the amount for the statement, and the second credits it, and both are subtracted from `T(i, t)`. `x` in `DISP-071` leaves the first dispute out only when the second one counts for the same statement, and here it does not. In the same way `W` removes days on which the amount was already set aside by the first dispute, and so was never in the sum.

**The case.** 73%, first fee 2,500. Purchases of 100,000 and 50,000 on 1 January, nothing is ever paid.

| Date | Event |
|---|---|
| 5 January | claim 0 on the 100,000, not as agreed |
| 5 February | claim 0 denied |
| 10 February | claim 1 on the same 100,000, unauthorized |
| 15 February | claim 1 upheld |

| At the end | Text | A year without the purchase |
|---|---|---|
| Balance | 50,000 | 55,640 |
| `grace` | 0 | 1 |
| `interest_sum` | 0 | 778,960 |
| S0 is judged as asking for | −50,000 | 50,000 |

The undisputed 50,000 were never paid, yet their late fee of 2,500 and their interest of 3,140 come back. With claim 0 withdrawn the result is the same. At 24.99% with 1,000,000 disputed beside 900,000 undisputed, a fee of 3,000 and interest of 19,118 come back, and about 8,838 of running interest is dropped.

**How it is known.** My model and both of the author's give the same wrong result, and the author's invariants are silent on it. DV4 and DV5 use the same arithmetic. The author's twins take every other dispute out of the stream, so this pair was never compared. It contradicts design §5.2 ("The marks `TAKEN_UP` and `AGAIN` prevent that"), and it is a seventh reason beside the six that §7.4 calls complete. It favours the cardholder, and anybody can repeat it.

**Smallest closing change.** Two parts, both needed. With only the first the case ends at 52,500, with only the second at 50,000.

1. In `DISP-071`, `held` is taken at a level `t`, and `x` also contains the `credited` that `DISP-084` takes off at that level for the other disputes about the same money that have `AGAIN` and do not count for the statement.
2. In `DISP-074` and `DISP-075`, `n` leaves out the days on which another dispute about the same money with `SET_ASIDE` had kept the amount out of the sum. Where that dispute was aside on the due day, this includes the days from the cut to the due day.

With both, the case gives the twin's numbers exactly, all 61 examples keep their values, and in 14 random streams of this kind none ends above its twin. `model/fix.py` has the change. Add this case and its withdrawn form as examples. The design should say from which field the last day of setting aside is read for a withdrawn dispute after a missing TICK (`verdict_s`).

### B2. Four earlier lines contradict version 11

This is the first inspection's finding on `WIRE-017`. It is not closed. The author's page says that no `[x]` line became untrue, and that is not so.

| Line | What it says at 11 | What version 11 does |
|---|---|---|
| `RULES-WIRE-017` `[x]`, no version bound | another timestamp in one accepted record changes nothing in the slots but `request_s` and `clearing_s` | `claim_s` and `verdict_s` change (`DISP-038`, `DISP-040`), and a verdict's day decides the ending. Shown by `model/wire17.py`: slot 6, byte 12 |
| `RULES-WIRE-016` `[x]`, no version bound | names all stored seconds: `request_s`, `clearing_s`, `settled_s` | adds two |
| `RULES-INTEREST-012`, "8 or higher" | an accepted data record changes only the bytes that `LIFE-070` names | claims and verdicts write bytes 0 to 27 of a DISPUTE slot |
| `RULES-INTEREST-055`, "8 or higher" | the minimum contains the statement's `late_fee` | the minimum contains the kept fee (`DISP-104`), which is less once part of the fee came back |

**Smallest closing change.** End `WIRE-017`, `INTEREST-012` and `INTEREST-055` at 10 and give each a counterpart for 11, or name the exceptions in the line. Add the two seconds to `WIRE-016` for 11. `rules-specs.md` has an opening paragraph for each of versions 4, 5, 7 and 8 and needs one for 11.

## Not blocking

| Id | Place | What is wrong | Closing change |
|---|---|---|---|
| N1 | design §7.4, "The bound" | "The account never owes more than in a year without the purchase" is false when `LATE_FEE_REPEAT` is below `LATE_FEE_FIRST`, a setting that reason 6 of the same section allows. Fees 4,100 and 500; purchases 60,000 and 1,500; claim 5 Feb, 1,500 paid 10 Feb, upheld 26 Feb, 2,000 paid 10 Mar, 600,000 bought 5 July and not paid: the account ends 3,100 higher than its twin, because the twin's extra small fee makes the later miss a repeat (`model/worse.py`; the author's model agrees) | Refuse such a pair of fees at version 11, or limit the sentence to a repeat fee not below the first |
| N2 | design §12.1; `DISP-071` | In a stream that is not well formed, more can be held than was posted. Parts of 60,000 and 40,000 beside another 50,000: claim 0 on part 0 for 100,000, denied 8 Jan; claim 1 on part 1 for 40,000 on 9 Jan. 140,000 are held and S0 asks for 10,000 instead of 50,000. The text says such a claim "is bounded by the whole approval" | Bound what is held for a statement by what the approval has posted, or correct the sentence |
| N3 | design §12.1, table of 13 wrong programs | "Leave tables that satisfy every invariant" is true, but two cheap checks would catch nine of them (below) | Add the two checks |
| N4 | design §3, second table | (6) and (7) of 1026.13(a) are exchanged. (6) is the request for clarification or evidence, (7) the statement not sent to the last known address. §15 grades this "opened and verified" | Exchange them |
| N5 | `DISP-078` | cites comment "13(e)(1)-1"; the comment is 13(e)-1 | Correct |
| N6 | `decisions/interest.md:122`, `rules/interest-design.md:328` | say that no dispute exists | Bound to 8 to 10 |
| N7 | proof design §19.7, lines 2748 to 2752 | stray brackets: "E49)", "E50)", "E39)", "E51)", "E58)" | Remove |
| N8 | `engine/engine-specs.md`, line 7 | "holds for all seven": there are eight versions now. The same paragraph ties `REVERSAL` to version 7 only (fault of the base) | Correct |
| N9 | proof design §2, lines 103 and 154 | "only version 8 those of §18.1", against `PROOF-1375`, which now names 11; parts and reversals "for version 7 only" (fault of the base, wrong at 8 and 11) | Correct |
| N10 | `ENGINE-TICK-031` `[x]` | untrue from version 5 on (fault of the base) | Bound |
| N11 | design §12.1, second point | "The table cannot say": for an approval of one part, `clearing_s` and `posted` do let the claimed day and amount be checked | Say so, or add the check |
| N12 | `DISP-111`, `DISP-112`; `disputes_streams.py`, `regular` | A stream that the text calls well formed can have a refused claim, which `DISP-111` forbids. The author's own `compare` with default seeds reports it for "regular 52": two claims of different reasons about a posting of 1 cent, both between the same two TICKs. The second finds nothing left and gets state 11 (`model/regular52.py`). The author's page gives other seeds and 0 violations | Say in `DISP-112` that the claims about a part, those not yet taken in included, stay within its amount, and have `regular` count waiting claims |

## The eleven hard places

**1. Fee on a fee.** Rebuilt from the text. 2,299 values of E1 to E60 were right at the first try, also with a restart at every barrier. On 550 streams of my own my model and both of the author's agree everywhere. E61, version 8 beside version 11, is equal after each of its 250 records, with 21 and 37 slots.

**2. A credit never leaves an account worse off.** Broken for a repeat fee below the first (N1). For a repeat fee at or above the first I found no case in 316 twins, and there is an argument, not a full proof. Every fee kept is one that the twin has too. The minimum grows with the balance and the fee. The kept marks of grace are among the twin's. Removing an amount from a whole sum, clipped at 0, never leaves more than clipping each day. So each kept charge is at most the twin's, statement by statement.

**3. Interest.** Exact. Of 316 twins 209 owe the same and 107 less, none more. I looked at a sample of the smaller ones, and each has one of the text's reasons. B1 is the exception and needs a second claim.

**4. The four weightiest forks and the refund merge.** Views are below. The refund cases were worked by hand and with a small script against `c9e66137`, not with a joined program. The merge needs three rules:

1. What is left of a purchase is what was posted, less credited refunds, less dispute amounts. It applies when a claim is taken in **and again at each ending** (`DISP-052`, 060 to 066). Without this RD1 ends at −50,000 instead of 50,000.
2. Refunds come off a due test first. A dispute then holds no more than what the statement still charges for that purchase, and the running sum loses the money once.
3. A refund that arrives after an issuer's credit takes back the lesser of the refund and that credit, not the fees and interest, in the same step. Without it RD5 ends at −50,000. Comment 13(c)(2)-2 allows this while the remaining credits cover the error.

The two texts contradict each other on RD3. Version 9 (§11) takes off "only the rest of the disputed amount", so S0 asks for 110,000. T2 here takes the whole 30,000, so S0 asks for 80,000. I recommend T2, because a refund of another part of the purchase does not end the dispute (13(d)(1)).

**5. Parts.** Right on well-formed streams. N2 is the exception.

**6. Deadlines.** Right. For every cycle day from 1 to 28 and five starts of the year I tried the 59th, 60th and 61st day of the notice, and a verdict one day before, on and after the last day, each also with TICKs missing across it. My expectation came from the regulation by calendar dates, not from the model. 2,940 runs, 0 differences.

**7. More claims than places.** Nothing is lost in silence. A claim beyond the places is dead-lettered with reason 11 (E58), and a manifest with a busier account is refused at the start (`DISP-009`, `ENGINE-RUN-246`, `PROOF-1432`). The manifest counts repeated claims too, which is on the safe side.

**8. The thirteen silent misreadings.** The list is right, and each has an example that shows it. Two checks of a barrier against the one before, needing no second program, catch nine on every example that shows them and stay silent on 14 right streams:

- A dispute opened by the one step between has `SET_ASIDE` exactly when `grace` was 0 at the earlier barrier.
- States 1, 9, 10 and 11 of a newly taken claim follow from the claim, the statements and the earlier disputes.

Four still need the comparison: the running sum that keeps the days of the credited amount, money set aside twice, interest on interest that came back, and a purchase credited in its own cycle.

**9. The network's side.** The missing line is: "Where `R` is 11 or higher, when a dispute with `reason` 1 or 3 ends by a `verdict` of 1 or lapses, the card year shall set `credited` to the lesser of what `DISP-061` or `DISP-063` gives and what is then left of the approval (`DISP-052` without the term of this dispute), and not below 0." `DISP-124` must then allow `credited` below `disputed` in states 2 and 5. In version 11 alone the line changes nothing. The other four needs are given, the last in part, as the design says.

**10. The statement text (`5d0c1a30`).** It can take the rule by line number, not as one sentence. For fees: `DISP-073`, 087 to 090 and 093. For grace: 077, 086, 091 and 092. `DISP-084` and the condition of 093 speak only of the `credited` of disputes, so another source of correction needs its own term there and in 081 and 085. The statement text's own §7.6 still counts payments only to the due test and does not judge grace again. It has to change.

**11. The merges.** See "Merge collisions".

## What I ran

| Check | Result |
|---|---|
| Examples E1 to E60, my model | 2,299 values, 0 differences |
| Own streams, my model beside both of the author's | 550, 0 differences |
| The author's generator, other seeds, my model | 150 streams (60 made, 60 stories, 30 regular; seeds from 70000), 0 differences |
| The author's 96 vectors, my model | 0 differences; no reserved byte is ever written |
| Repeat fee below the first | 150 streams, 83 twins, 0 worse. N1 came from a case built by hand |
| A payment that was not credited, beside the year in which it arrived | 36 cases, all the same balance |
| Claimed twice | 14 streams: 6 below the twin, 4 of them changed by the fix |
| The author's `examples`, `raised`, `vectors`, `disputes_prose.py` and its `mutants`, `disputes_world.py` | as the author's page says; every floor of the set `disputes` is met and its digest is the author's |
| The author's `compare`, `twins`, `planted`, `misreadings` | `compare` with its default seeds: 225 streams, 0 differences between the models, **1 violation** (N12). `twins`: 457, none owes more. `planted`: 22 of 22 as stated. `misreadings`: stopped by my limit of 50 minutes. The last 36 rows it printed all have a stream and an example |
| Requirement lines | 218 new, 168 reworded (73 `[x]`), equal to the author's list. No duplicate, none lost, no marker changed, every new line cited |
| Errors planted in the text | 18 planted, 1 noticed (three more could not be planted) |
| Errors planted in model A | 14 planted: 6 noticed by the examples, 4 more only by a sample of 53 of the author's streams, 4 by neither (table below) |
| Rust, `--lib --test proof-core --test proof-errors` | @RUST@ |

**What nothing notices.** A sentence without an equation, the wording and numbers of the requirement lines, and the head of an example (its rate, fees and dates in prose) are guarded by no script. Among the errors planted there: "the greater of" in place of "the lesser of" before `r + 90`, `i − 5` in place of `i − 6`, "due on 25 January", 6,920 in place of 6,820 in the design's own table.

**Wrong programs that no example shows.** Seven of the errors planted in model A leave all 61 examples right:

| Planted error | Streams of a sample of 53 that notice it |
|---|---|
| a repeat fee looks seven statements back | 0 |
| a repeat fee looks five statements back | 0 |
| the days that come back leave out the unpaid part (`DISP-079`) | 0 |
| what comes back goes to the last credited dispute (`DISP-093`) | 0 |
| a claim on the due day does not count | 1 |
| the day of the claim still costs interest | 4 |
| a purchase posted on the cut day is not on the statement | 2 |

`IN_DISPUTE` set for any dispute opened in the cycle is an eighth (1 stream). A builder's program with one of these would pass the examples. Add an example for each. `model/window.py` has one for the seven statements: the text gives back 17,500 of fees and the wrong program 16,400.

**The two models.** They share no code and are written in two different ways, but they have one author, and B1 is in both. The invariants use the arithmetic of the first.

## Silent or double places

- Which day ends the setting aside of a withdrawn dispute after a missing TICK is found only by way of `verdict_s` (B1).
- Whether `x` in `DISP-071` may contain amounts that do not count for the statement: the design says the money is held once, the line does not do it (B1).
- What a joined version 9 and 11 does with a refund beside an open dispute has two answers (RD3).

## Outside sources

- **Confirmed:** the 60 days, 30 days, and two complete cycles with at most 90 days; 13(d)(1) and comment -3 ($300, $2, $298); 13(d)(2); 13(d)(4); 13(e)(1); 13(g)(1) to (4) and comment 13(g)(2)-1; 13(h); comment 13(b)-1 on withdrawal; comments 13(c)(2)-1 and -2; 12(b)(2)-1; 12(b)(3)-3; 53-3; 54(b)(1); 7(b)(3); comment 7(b)(6)-5; comment 52(b)(1)(ii)-1.i.
- **Contradicted:** the labels of 13(a)(6) and (7) (N4); the number of the comment in `DISP-078` (N5).
- **Silent in the regulation:** forks 1, 4, 6 and 8.

## The first inspection's findings

Closed: fee on a fee (E1 to E5); the division of an ending into complete steps (`DISP-043`, E13, E14); a verdict in time in a step across the last day (`DISP-060`); the stored day of the credit; the acknowledgement; the words beside the printed minimum (`DISP-107` to 109); a withheld fee that had already come back (tried: purchases of 600,000 and 100, S1 asks for 2,000 as it should). **Not closed:** `WIRE-017` (B2).

## View on each fork

1. **Late payments restore grace: keep, but Julian should see the price.** At 24.99%, 100,000 disputed beside 50,000, and the 50,000 paid six days late. All 3,094 of interest come back and only the 2,500 fee stays. Without the purchase the cardholder would have paid 972 of interest and then a second fee of 3,472. The late payer gains from having had a dispute. The table has one payment total for a cycle, and doubt goes to the cardholder, so it can be defended. It is more than 13(e)(1) asks.
2. **No interest on the disputed amount if the account had grace: keep.** It follows comments 13(d)(1)-3 and 13(g)(2)-1. The cost is real: 100,000 claimed on 5 January, denied on 31 March and paid on 24 April costs the cardholder nothing, about 7,805 of interest forgone. The same person without a claim would owe 19,165 more in fees and interest.
3. **Free to the next due day after a denial, also for who does not pay: keep.** 13(g)(2) gives the time without a condition.
4. **What was withheld is never charged later: keep.** With 60,000 disputed beside 1,500, the account ends at 1,500, and without the purchase at 4,000. A credit that raises a charge would be harder to explain than one that is generous.
5. **A record has the day of its timestamp: keep.** The alternatives turn a missing TICK into a lost deadline. That a backdated verdict cannot be seen is stated.
6. **Two equal payments of one day: change when a record is next touched.** The second claim is refused although the money is missing. It is rare, and two bytes for an ordinal are free. It does not hold this version up.
7. **A withdrawn claim still counts for the open statement: keep.** Nobody should be late because of withdrawing. It is one of the ways into B1.
8. **Money claimed again takes the first dispute's place: right idea, incomplete.** It works only when both claims count for the same statement (B1).
9. **8 places, refused claims included: keep.** It is a setting, and too small a value is refused at the start.
10. **The past-due mark stays: keep for now, as ruled (D13).** A mark can stand beside a balance of 0. It must not reach any report before the statement text corrects it, because 13(d)(2) forbids that report.
11. **Refunds: decide at the merge.** I recommend the three rules under hard place 4. A part credit of 60,000 of 100,000 brings back 3,720 of interest and leaves the fee, as T4 intends.

## Merge collisions

| Other text | Same new ids | Lines reworded by both |
|---|---|---|
| `c9e66137` (version 9) | `ENGINE-RUN` 240–243, `ENGINE-SETTLE` 098–099, `PROOF` 1427–1429, `WORLD` 604–623 | 113 |
| `57f830b2` (rate) | `ENGINE-OPS` 097–102, `ENGINE-RUN` 240–246, `ENGINE-SETTLE` 098–099, `ENGINE-TICK` 053–058, `PROOF` 1427–1460, `WORLD` 604–628 | 140 |
| `5d0c1a30` (statement) | `ENGINE-OPS` 097–102, `ENGINE-RUN` 240–245, `ENGINE-SETTLE` 098–099, `ENGINE-TICK` 053–056, `PROOF` 1427–1460, `WORLD` 604–628 | 27 |

Also taken twice: engine §13, world §17 and proof §19; world invariants W24 and W25; mutation kinds 73 to 82; draw concerns 19 to 21. Version 9 also collides with version 8's own new numbers.

Untrue once 9 and 10 stand under this text:

- the bounds "8 to 10" and the version lists that leave out 6, 9 and 10;
- the slot order and `slot_count`: `DISP-010`, `DISP-011`, `WIRE-007`, `WIRE-072`, `WIRE-078`, `LIFE-048`, `ENGINE-RUN-243`;
- "as at 8" for every other record kind: `DISP-007`, `ENGINE-RUN-234`, `ENGINE-RUN-240`, `ENGINE-OPS-102`, `ENGINE-TICK-053`, 054 and 057, since kind 11 is a refund;
- "no payment and no refund" in `DISP-068`, "no refund" in the scope of the rules design, and the head of `disputes-refunds-examples.md`;
- version 9 keeps REFUND bytes 28 to 32 for disputes, which this text does not use.

## Rust places

The code on this branch knows versions 1 to 4 only.

- `gym/card-year/tests/run-start.rs:1513` uses 9 as an unknown version. It fails when version 9 is built, not 11.
- `gym/card-year/tests/world-check.rs:575` and `:1114` use 9 as an unknown kind, and so does the helper at `:1075`, which the author's list lacks. All run at rules version 1, where kind 9 stays unknown under `WORLD-223` and `WORLD-225`. They need no change if `RecordKind::from_code` stays bound to the version, but another number would be clearer.
- Places that do change: `src/wire/record.rs:43` (`from_code`), `src/wire/plan.rs:93` (`SlotKind`) with its loops at `src/proof/check.rs:502` and `tests/wire.rs:675`, 1637, 1647, 1705 and 1729, and `src/world/params.rs:547`, 613 and 780 (known versions, `slot_count`).
- `tests/proof-core/versions.rs:108` uses 12 as an unknown version. That holds until version 12.

## Not verified

- No program joins versions 9 and 11. The refund cases rest on hand work.
- The argument under hard place 2 is not a full proof.
- Run times of the new suites and how many kills they reach.
- Whether a real issuer would take each fork.
@NV@
