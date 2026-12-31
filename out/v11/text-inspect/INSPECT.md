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

**Smallest closing change.** (The second look below corrects part 2: whole days are the wrong thing to leave out.) Two parts, both needed. With only the first the case ends at 52,500, with only the second at 50,000.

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
| Rust, `--lib --test proof-core --test proof-errors` | not run: still waiting for the machine lock (see the second look) |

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
- The Rust tests.

# Second look: `d68ac8cf`

**DO NOT MERGE.** The author's repair of B1 is right for claims that follow each other, and my own fix was wrong. It still fails when two earlier claims on one part were open at the same time. That is B1 again, for a narrower case. A second blocking point is one phrase in the new line `DISP-144`, which the statement text is about to copy. Both close with a change to one line each.

I put the new rule into my model from the text alone (`model/second/`). Everything below was run with it.

## 1. Money claimed again

### Who was right about my fix

The author. My fix left out whole days, and the right thing to leave out is an amount on each day. With 60,000 denied first and the whole 100,000 upheld afterwards (E65), 40,000 did bear interest in January. My fix gave nothing of it back and left 58,120. The year without the purchase owes 55,640, and the new rule gives that.

### What still fails

**Place.** `DISP-141`, through `DISP-076`. `Y` is the *greatest* value over the earlier disputes, and it takes off the `disputed` of a parallel claim whatever became of that claim. Both are wrong when two claims for different errors of one part were open together, which `DISP-112` allows as long as they fit into the part.

**Case one.** 73%, fees 3,000 and 4,100. Purchases of 160,000 and 50,000 on 1 January, nothing paid.

| Date | Event |
|---|---|
| 5 January | claims 0 and 1, 60,000 each on the 160,000: not as agreed, and unauthorized |
| 5 February | claim 0 withdrawn, claim 1 denied |
| 10 February | claim 2 on the whole 160,000, not as agreed |
| 19 February | claim 2 upheld |

| At the end | Text | Without the purchase |
|---|---|---|
| Balance | 52,500 | 55,640 |
| `interest_sum` | 765,000 | 1,001,520 |
| Interest given back | 5,620 | 2,480 would be right |

120,000 were set aside in January, 60,000 for each claim. `Y` finds 60,000, so the credit takes 100,000 a day out of a sum that held only 40,000 of that money. All the interest on the undisputed 50,000 comes back.

**Case two.** Claim 0 on 100,000 of the 160,000 is made on 5 January and withdrawn on 5 February. On 10 February claim 1 (60,000, unauthorized) and claim 2 (100,000, not as agreed) are opened. Claim 1 is denied and claim 2 upheld. The balance is 115,640. If claim 1 had never been made it is 119,360. A denied claim is worth 3,720 to the cardholder.

**How it is known.** My model and both of the author's give the same numbers, and the author's invariants are silent on both cases. The author's twins and stories have no such pair of claims. The design's sentence that what the first had set aside "is divided between them in the order of their places" describes the fault of case two.

**Smallest closing change, tested.** Replace `DISP-141` by: "`Y(e, q)` is the greater of 0 and the following: the sum, over the disputes `d` that `e` takes over from and that were set aside on `q`, of the greater of 0 and `disputed − credited` of `d` less the `disputed` of every other of these disputes that takes over from `d`; less what has been credited, before `e` in the order of `closed_cycle`, `credited_on` and `k`, of every other dispute that takes over from one of them." A sum in place of the greatest, and what was credited in place of what was claimed. With it case one gives 55,640 and 1,001,520, case two gives 119,360, all 72 stream examples keep their values, and the order in which two claims end no longer matters (`model/second/fix2.py`, `both.py`, `par.py`). Both cases should become examples, and the author's story generator should open two claims at once.

### What holds

- E62 to E69: I worked balance, grace, running sum and credits by hand from the records before reading the values. All eight agree with the text.
- 567 streams of my own in seven stories: denied then upheld, withdrawn then upheld, two parts, three claims, another kind of error, a part first and then the whole, and two claims at once and then the whole. My model and both of the author's agree on all, and the author's invariants are silent. In 544 of them the purchase was credited in full in the end. **None owes more than the year without the purchase**: 431 owe the same, 113 less.
- The closing change above differs from the text in 19 of the 567, all in the story with two claims at once, by up to 8,227 cents. In the other six stories it changes nothing. With it, too, none owes more.

## 2. The four lines without an upper bound

Closed. `WIRE-016`, `WIRE-017`, `INTEREST-012` and `INTEREST-055` are bounded or extended, and `rules-specs.md` has its paragraph. I made my own split of the rules lines with the author's word list (200 lines fall outside it by my count of bounds) and read 50 of them, drawn at random, against version 11. I found no contradiction.

**One of the counterparts is wrong.** `DISP-148` says that another timestamp in a claim or a verdict leaves "equal egress". It does not. A claim on 2 March is opened, and the same claim on 3 March is a day late and is refused. The credit of the first raises open-to-buy, and an authorization on 8 March is approved in one stream and declined in the other (`model/second/second.py`). Say "equal egress and dead letters up to the next effective TICK". Not blocking.

## 3. The new lines

| Line | One rule | Complete | Stated differently elsewhere |
|---|---|---|---|
| `DISP-142` | yes | yes for version 11 | no. `DISP-052`, 053 and 143 read it, and `DISP-126` agrees with it |
| `DISP-144` | yes | **no, blocking** | yes, by `DISP-090` |
| `DISP-145` | yes | no | no |

**`DISP-144` (blocking).** It starts judging "from the first that shows the amount". For a payment that was not credited, the claim names the statement *after* the one the payment was for (`DISP-070`, `DISP-085`). So the statement whose fee has to come back is left out. 50,000 are bought on 1 January and paid on 20 January, and the payment is lost. The claim names S1 and is upheld on 3 February. The fee of 2,500 for missing S0 and the interest of 3,140 come back by `DISP-090`, which goes over all cut statements. By `DISP-144` S0 is not judged at all. "Without the amount" is also wrong there, since the amount then counts as paid. The statement text will use this line for payments found late, which is this case. Smallest change: "from the first whose requirement the amount changes, which for a payment is the one before the statement that shows it" and "without the amount, or with it counted as paid". The same words stand in design §7.1.

**`DISP-145`.** The list of places is short. `DISP-102` also reads the `credited` of a missing payment. `DISP-127` and `DISP-128` compare the credits of disputes with everything the kept book gave back, so they report a violation as soon as another correction gives something back. `DISP-122` counts credits too. Add these four. Not blocking here, but it has to be done before the statement text cites the line.

**`DISP-143` and T4 of the refund examples** do not fit yet. When a refund has left nothing, `credited` is 0. `DISP-090` then does not run, and the kept book, which reads `credited`, gives no charges back. T4 and RD6 want the charges back. The merge of 9 and 11 needs the amount found wrong beside the amount credited. In version 11 alone nothing changes.

## 4. The surplus rule

**I agree with it, and I withdraw the lesser of the two.** My rule can break the comment it rests on. 60,000 are posted, a dispute over 30,000 is upheld, and the merchant then returns 30,000 for another fault of the same purchase. The lesser rule takes the 30,000 credit back, so the credit for the error is gone. Comment 13(c)(2)-2 allows a reversal only while the remaining credits cover the error. No record says what a refund was for, so the issuer cannot know that. The surplus rule never takes back more than what exceeds the purchase price, and it gives the same total in both orders.

Its price, for the specialist: when the merchant's 30,000 were for the *same* fault, the cardholder keeps 60,000 for an error of 30,000. The regulation would let the issuer take 30,000 back there. In the order "refund first" the issuer can still deny the claim because it sees the refund. In the other order nobody decides again. Both rules agree when the whole purchase was disputed.

## 5. RD3

**80,000 is right, and the surplus rule settles it.** Posted 100,000, claimed 30,000, refunded 40,000. After the refund 60,000 are left, so an upheld claim credits its full 30,000. In the other order refund and credit are 70,000 together, below the posting, and nothing is taken back. The balance is `150,000 − 40,000 − 30,000 = 80,000` both ways, so S0 must not ask for more than 80,000 while the claim is open. 110,000 is what the lesser rule would leave, and it falls with it. Section 11 of the refunds text has to change its sentence "only the rest of the disputed amount comes off as well" to "of the disputed amount no more comes off than what the statement still charges for the purchase".

## 6. The non-blocking findings

| Id | State |
|---|---|
| N2 | **Accepted.** The stream is not well formed, the design now states the case with its numbers, and a bound would cost every due test a sum the table does not have |
| N1, N3 to N11 | Closed |
| Wrong programs that no example shows | Closed by E70 to E77 |
| N12 | Closed in the stream generator, half closed in the text. `DISP-112` counts open and ended disputes, not a claim that waits in the same step. Add "or waiting" |

## 7. The three reworded `[x]` lines

All three still say what their tests check.

- `WIRE-016`: the tests compute stored seconds at versions 1 to 4. The added words speak of version 11 only.
- `WIRE-017`: the tests run below version 11, inside the new bound.
- `ENGINE-TICK-031`: the tests settle at version 4. The line now also names the documents of later versions, which no test covers yet; `ENGINE-TICK-039` and 044 already said the same for 7 and 8.

## 8. What I ran

| Check | Result |
|---|---|
| The 77 examples | 72 streams with 2,979 values, each also restarted at every barrier; E57 to E60 with 87 values; E61 after each of its 250 records. 0 differences |
| Streams without claims against version 8 | 109 streams, 10,673 barriers: every slot, the egress and the dead letters are equal |
| Rust | not run. My run waits for the machine lock, and its clone now stands at `d68ac8cf`. No `.rs` or `.toml` file changed since `78a76198`. The part of `proof-design.md` that `proof-errors` reads and the whole of `world-specs.md`, which `proof-core` reads, are unchanged |

**Not verified:** the author's 1,397 twins and 76 misreadings were not run again; the other 150 lines outside the word list; any program that joins versions 9 and 11.

# Third look: `da318e69`

**DO NOT MERGE.** One finding blocks: `DISP-138` contradicts itself for claims that meet within one step, and the two readings end 3,000 cents apart in an ordinary stream with one TICK a day. Everything else that was open is closed. The figure of `DISP-141` itself is right, and my closing change of the second look was wrong on E88 and E91.

Inspected: `d68ac8cf..da318e69` on `cc/v11-text`. I changed my model to the text's rule from the lines alone, not to my fix.

## 1. `DISP-141`, E78 to E91

I worked all 14 by hand from their records before I read their values. Hand, model and text agree on each.

**E79, worked from the purchase and the statements.** 160,000 and 50,000 are bought on 1 January. 100,000 are claimed on 5 January and withdrawn on 5 February. On 10 February 60,000 (denied on the 15th) and 100,000 (upheld on the 19th) are claimed at once. In the end 100,000 were never owed, so the account is that of a year with 110,000 bought and nothing paid. S0 asks for 110,000, is missed, and 2,500 are charged. S1 is `110,000 × 23 + 112,500 × 8 = 3,430,000` cent-days, 6,860 cents. `110,000 + 2,500 + 6,860 = 119,360`. The text gives 119,360, and so does a stream in which only 110,000 are bought.

**Which rule is right where the two differ: the text's, both times.**

| Example | Text | My fix of the second look | Why the text is right |
|---|---|---|---|
| E88 | 60,000 | 61,500 | 60,000 and 60,000 were open on the due day of S0, so S0 did not ask for 120,000 (13(d)(1)). What was left was 1,500, which is credited too. Nothing was due, so the fee must come back. My fix left `DISP-071` alone, where both ended claims give way to the same later 60,000. S0 then seems to have asked for 60,000 |
| E91 | 55,640 | 52,500 | The whole 160,000 is credited, so the account is that of a year with 50,000 bought: `50,000 + 2,500 + 3,140`. My fix read the order of the two middle claims from marks that both carry, took one for the successor of the other, and gave 60,000 back twice |

## 2. Blocking: who takes over, when two claims meet in one step

**Place.** `DISP-138`, and through it 141, 139, 076, 096 and 122. Fault of the text.

**What is wrong.** The first sentence says that `e` takes over from `d` "exactly when" `d` has `TAKEN_UP`, `e` has `AGAIN`, and `d` ended before `e` was opened or on that day. The last sentence says that of two disputes that were open at one time neither takes over. A step takes in all claims before any verdict (`DISP-042`). So a claim made on the day on which another is denied finds that one still open. If an earlier claim gave `e` its `AGAIN` and a later one gives `d` its `TAKEN_UP`, the first sentence says yes and the last says no.

**This is a hole in the rule, not only in the prose.** No field tells the two apart, so a program that reads only the slots cannot follow the last sentence.

**The smallest case.** It takes four claims, not three: `AGAIN` on `e` needs a claim that ended before `e`, `TAKEN_UP` on `d` needs one opened after `d` ended, and since `d` was still open when `e` came these cannot be the same claim. In 400 random streams of three claims the sentences never part. Rate 7,300, `DAYS = 50`, one TICK a day; 160,000 and 50,000 bought on 1 January, nothing paid.

| Claim on the 160,000 | Opened | Ended |
|---|---|---|
| 0: 60,000, not as agreed | 5 January | 8 January, withdrawn |
| 1: 80,000, unauthorized | 10 January | 23 January, denied |
| 2: 60,000, not as agreed | 23 January | 27 January, withdrawn |
| 3: 160,000, not as agreed | 28 January | 2 February, upheld |

| At the end | First sentence | Last sentence | Year without the 160,000 |
|---|---|---|---|
| `posted_balance` | 52,640 | 55,640 | 55,640 |
| `interest_sum` | 947,520 | 1,001,520 | 1,001,520 |
| interest credited to claim 3 | 4,960 | 1,960 | |

By hand: claims 1 and 2 kept 140,000 out of the sum of S1, on 24 to 26 January and, by `DISP-075`, on the 22 days before the due day. The first sentence counts 80,000 for them. The credit then takes `60,000 × 25 = 1,500,000` cent-days too much off, which is 3,000 cents.

- **The last sentence is the right one.** It gives the twin's account.
- **The first breaks the text's own check.** At every barrier from the 28th on (claim 3 is open) the recount of `DISP-122` (VI5) differs from `interest_sum`. An engine that follows every rule line would fail the suite. With the last sentence the author's invariants are silent. No stream of the author's has the case.
- **All three models follow the first sentence**, so they agree with each other here.
- **It is not rare within its kind, and it parts both ways.** Of 430 drawn streams of this shape over 50 days 40 end at another balance, of 327 over 75 days 31, by up to 4,191 cents too little for the issuer in these draws, and in some 475 more than by the last sentence.
- **It is not bound to one day.** If no TICK comes from 21 to 24 January, claim 1 is denied on the 21st and claim 2 opened on the 23rd, one step takes in both, and the balances are again 52,640 and 55,640. The author's note names only one and the same day.
- Design §5.2 says that its table has every way in which claims can meet. This one is missing.

**Smallest closing change.** One more mark. When a dispute is opened while another about the same money is open, set bit 3 of its `marks` (`DISP-033`, `DISP-057`; at most one other can be open). `DISP-138` then ends: "a dispute with this mark does not take over from the one that was open, which is the one before it that ended last". I tried this in a copy of my model (`model/third/fix3/`): on 102 drawn streams the first sentence differs from the last on 10, the marked rule on none, and in the examples only `marks` values change. The exact wording is the author's. Add the case above as an example, and the kind to `overlap`.

A cheaper way is to delete the last sentence, accept the wrong amount and loosen `DISP-122`. I do not recommend it: the amount set aside on a closed day would change because a later claim comes in, and interest that is owed is given back.

## 3. `DISP-144` and the open notes

| Line | State |
|---|---|
| `DISP-144` | **Closed.** My case (50,000 bought, the payment of 20 January missing, the claim names S1) gives back the fee of 2,500 and the interest of 3,140, balance 0, in E90 and in my stream. The line starts at S0 for it, agrees with `DISP-090`, and says where the judging ends |
| `DISP-112` | **Closed.** Claims that no step has taken in now count |
| `DISP-148` | **Closed.** Equal egress is promised only up to the next TICK. My stream (a claim one day later gives another answer to a later request) fits it |
| `DISP-142` | **Closed.** It names the credited merchant refunds and starts from "left after refunds", the words of the refunds text |
| `DISP-145` | **Closed for what I asked** (both days of the payment, and 102, 122, 127 and 128), **but it promises too much**; see section 4. Not blocking |

T4 stays as it was: the slot needs the amount found wrong beside the amount credited when versions 9 and 11 meet. The refunds examples say so.

## 4. `DISP-145` and a payment that is moved

The second inspection of the statement text says that the line cannot carry a payment that entered on a wrong day and is moved to the right one. **That is correct.** I checked it by hand against `DISP-081` and `DISP-089`; I did not run a model that joins the texts.

- *One cycle is not enough.* In the statement text's J1, 100,000 enter on 26 February (cycle 2) and are corrected on 5 March (cycle 3). S2 stands at 54,942 and the payment is already in it. The right kept balance is `54,942 − 2,500 − 2,442 = 50,000`. With cycle 3 as "the cycle in which it is credited", `DISP-081` takes the 100,000 off again: −50,000. With cycle 2 the fee and the interest count as gone before S2 was cut, and are not taken off: 54,942.
- *The payment counts twice.* `DISP-144` counts it as paid, and `P(i)` still holds it where it entered. 1,500 paid late where 2,500 were asked: `Q` falls to 1,000, `P` is 1,500, and the fee goes back though the minimum was never met.

**Whose fault: `DISP-145`'s, and only in what it promises.** The line binds every later text ("shall enter it by five values"), and design §5 names "a payment found late" as such a case and says "the rule stays as it is". For that case it is false. The mechanism itself is a matter for the join: version 11 has no such correction, and no example of the disputes text goes wrong, so it does not block.

**Smallest change on `cc/v11-text`: narrow the promise.** Do not build the mechanism there.

1. End `DISP-145` with: "This holds for an amount that had entered no balance as a credit or a payment before its correction. For a payment that had entered on a wrong day, the text that brings the correction states the lines."
2. In design §5, "a payment found late" becomes "a payment that was never entered".
3. Add `DISP-119` to the list. It asks `F(i)` to equal `U` and `V` at level `i + 1` "if no dispute was credited in cycle `i + 1`". Another correction credited in that cycle lowers `U` but not the fee charged, so the check would report an honest engine.

**At the join** the statement text then needs two cycles: the amount goes by the cycle of entry in `DISP-081`, what comes back of fees and interest by the cycle of the correction, and the payment leaves `P` where it entered. In J1 that gives `54,942 − 0 − 4,942 = 50,000`.

## 5. What I ran

| Check | Result |
|---|---|
| The 91 examples | 86 streams with 3,731 values, each also restarted at every barrier; E57 to E60 with 87 values; E61 after each of its 250 records. 0 differences |
| The author's streams at this head | 140 of `overlap` (each of the 14 kinds ten times) and 60 of `again`: my model equals both of theirs in slots after every record, egress and dead letters; their invariants are silent |
| Repeated claims, my seven stories | 560 new streams: my model equals both of theirs, invariants silent. 548 end with the part credited in full: 454 like the year without it, 94 owe less, 0 more. My old fix gives the same balances on all 548, as the author says; only E88 and E91 part the two |
| Streams without claims against version 8 | 60 streams, 5,753 barriers: every slot, the egress and the dead letters are equal |
| Mutation kinds 74 to 82 | My model does not have them. I ran the author's script (`disputes_world.py attacks`) on a copy: kind 74 on 3 targets, 75 to 82 on one each, not the default 5. Each breaks what `world-design.md` §17.5 says: W4 for 74 and 80, W3 with W25 for 75 and 76, W24 for 77 to 79, W25 for 81, nothing for 82 |
| Rust | The run of 31 December, 11:53 to 11:57, began after the suspend had ended (11:15), so it counts. At `d68ac8cf`: `--lib` 826 passed, `proof-core` 234, `proof-errors` 74, 0 failed, 4 ignored. This replaces "not run" in the two looks above. No new run for `da318e69`: no `.rs` or `.toml` file changed, `world-specs.md` did not, and the changes in `proof-design.md` start at line 2604, outside the part that `proof-errors` reads (lines 907 to 929) |

**Not verified:** the author's `twins` and `idle` runs and the reordered lists of misreadings in `proof-design.md` §19; `disputes-refunds-examples.md` beyond its changed lines; any program that joins versions 9 and 11. The new model is in `model/third/`.

# Fourth look: `df5829d6`

**MERGE.** Nothing blocks. Both holes that the author found are real, my mark left them open, and the two numbers in the slot close them. Three sentences can be mended when convenient: the range of `turn` (section 2), one reference (section 2), and a correction about money that is in dispute (section 6).

Inspected: `da318e69..df5829d6` on `cc/v11-text`, only what changed. My model was changed from the lines, not from the author's model.

## 1. The two holes

Both are real, and my mark of the third look closes neither. I built each at `da318e69` with my mark (`model/third/fix3/`), by hand first. 160,000 and 50,000 are bought on 1 January, rate 7,300, `DAYS = 50`.

| Hole | Case | Old text with my mark | Right | Now |
|---|---|---|---|---|
| Two claims on one day, the second with the earlier time | E93 | 60,000: claim 0 seems to come second, neither takes over, S0 leaves out 160,000, and the payment of 50,000 seems to meet the rest | 63,720 | 63,720 |
| A withdrawal that arrives late | 60,000 claimed on 5 January, withdrawn on 3 February by a record that names 6 January; 160,000 claimed on 10 February, upheld on the 15th; nothing paid | 52,500: 60,000 × 31 = 1,860,000 cent-days too much come off, more than the 1,570,000 that S1 keeps | 55,640, as if never bought | 55,640 |

**Is the order decided by the text alone now? Yes.** `turn` is written when a claim is opened and `beside` in the same act, so no later record, time or restart can change what they say. I drew 400 streams with two to four claims on one part that meet on one day, with 1 to 5 TICKs on it, slot numbers and times in any order, withdrawals that name any day, and in three of ten one step over two days. The order was worked out from the steps alone, outside the model.

| 400 streams | |
|---|---|
| Pairs of claims | 1,350: 929 one after another, 421 open at once; 347 against the order of their times |
| `turn`, and who takes over from whom, against the steps | 0 wrong |
| My model against both of the author's, in every slot, egress and dead letters; their invariants | 0 differences, silent |
| A restart at every CHECKPOINT | changes nothing |
| All credited in the end, beside the year without the purchase | 200 the same, 200 owe less, 0 more. At the credit itself 354 are the same and 46 owe less. The author's `twins` finds a reason of design §7.4 for each of the 13 among the first 150. Of the 354, 154 part later. In the two that I followed, the claim had held back earlier charges, so the next fee was smaller (3,631 for 4,100), which is point 5 of §7.4 and not new |

## 2. The layout

- **Stated once.** `DISP-031` gives `turn` (`u16`, byte 32) and `beside` (`u16`, byte 34); `DISP-057` and `DISP-153` each write one of them, and nothing else does. `DISP-046`, `-069`, `-116`, `-131` and `ENGINE-TICK-054` bound the bytes to match.
- **The top of the range holds, but the text does not say so.** `turn` counts opened disputes, of which an account has at most `D <= 65,535`, so its largest value is exactly the largest `u16`; `beside` is at least one lower. Add one sentence to design §4 beside the one on `fee_credited`. Not blocking.
- **Older lines.** I searched the specs, designs, examples and models of this tree for `TAKEN_UP`, `AGAIN`, `32..40`, "32 to 39" and `27..32`. No line about a DISPUTE slot still has the old layout. `ENGINE-RUN-241` has `36..40`. `ENGINE-OPS-101` already forbade operators all of `27..64`.
- **One slip.** The table of lines in design §17 has "057 to 153, 059" for §5.2. It should be "057, 059, 138, 142, 153".

**For the join with `cc/cb-text` (listed only).** The old layout stands there in `DISP-031`, `-033`, `-057`, `-069`, `-116`, `-126`, `-131`; in `disputes-design.md` (the slot table, V13, DV3, "An ending is final", and what is left free); in `engine-design.md` §13 (masks and `dispute_marks`); in `ENGINE-TICK-054` and `ENGINE-RUN-241`; and in the row "No area; free for any" of `rules-design.md`. **Of these the author's list lacks** `disputes-design.md`, the masks of engine §13, and also: `chargebacks-design.md` ("Bytes 32 to 39 of the DISPUTE slot are not needed here. They are free for another use"), the older `DISP-071` and `-096`, and the code `chargebacks_invariants.py` and `chargebacks_old_lines.py`, which import or test the two marks. `CHARGEBACK-052` and `ENGINE-TICK-060` name bytes 32 to 39 of APPROVAL, which is no conflict. `CHARGEBACK-057` reads `credited_on` only for an order whose cause is a credit; that stays right, because a withdrawal has none.

## 3. `DISP-138`, `-153`, `-154` and the reworded lines

| Line | Behaviours | Readings | Edges looked at |
|---|---|---|---|
| `DISP-138` | one | one | The last clause repeats the condition and does not add to it. Any lower `turn` that is not `beside` had ended, since at most one other can be open. A dispute credited in full changes nothing either way |
| `DISP-057` | one | one | Refused claims do not count. Two claims in one step go by `k` (`DISP-042`, `-043`) |
| `DISP-153` | one | one | At most one can be open: one of each reason 1 and 3, and one for a payment (`DISP-049`). An open dispute whose verdict waits in the same step still counts as open |
| `DISP-154` | one | one | "The day of its verdict in the step" is the term of the head of the file: its stored second, held inside the step. A verdict that came before its claim gets a day of the step that ends the dispute. A withdrawal on `START_DAY` leaves 0, which `DISP-124` allows in state 6. On the day of the claim, or before it in a long step, no day is set aside |
| `DISP-140`, `-141` | one | one | `turn` never ties, so the sum has one order |
| `DISP-125` | one | one | `closed_cycle` is taken before the step closes a day and `credited_on` lies inside the step, so a step over a cut fits |
| `DISP-126` | one | one | It cannot see a wrong 0 in `beside`; the text says so (planted image of E92), and `DISP-152` sees it at the step |

## 4. Examples and streams

- **E92 by hand from the text:** `turn` 1, 2, 3, 4 and `beside` 0, 0, 2, 0. S1 is `70,000 × 23 + 72,500 × 2 + 132,500 × 6 = 2,550,000`; the credit takes off `20,000 × 25 + 80,000 × 6 = 980,000`; 1,570,000 stay, 3,140 cents. 1,960 come back, and the account ends at 55,640. The text has the same. This is my four-claim case.
- **E94** agreed by hand at 119,360. **E93 did not at first:** I had 65,520. I charged the 50,000 that were paid on 20 January for the 18 days before. `DISP-102` counts the payments of the cycle from its first day when grace is lost on the due day, so S1 is `60,000 × 31 = 1,860,000`, 3,720 cents, and 63,720 is right. The slip was mine.
- **All 94 examples:** 89 streams with 4,192 values, each also restarted at every barrier; E57 to E60 with 87 values; E61 after each of its 250 records. 0 differences.
- **630 streams:** the author's pool of 440 (`compare 100 4000`) and 190 more of `overlap`, ten of each kind. My model equals both of theirs; 208 of them restarted at every barrier. 0 differences.
- **The stated counts are right.** On the pool my model counts 123,958 records, 385 claims on money claimed before and 145 opened beside another, as the author says. Each of the 19 kinds comes equally often.

## 5. Misreadings

**Can the other 67 be affected? By the rule hardly, by the check yes, so I ran all 82.** The new lines change three places of the model in which misreadings are planted: the order of two claims, the day of a withdrawal, and what is written when a claim is opened. The 15 that the author reran are the ones about the order of claims. For the rest the rule gives the same money as before. But `overlap` went from 14 kinds to 19, so the drawn streams on which every misreading is tried are other ones, and DV3, DV7, DV8 and DV11 read new bytes. The old run does not carry over by itself.

| `disputes_check.py misreadings 40`, two halves, on a copy | |
|---|---|
| Shown by a stream and by an example | 82 of 82 |
| Pass every invariant | 3, the number that the author gave at `da318e69`: "the running sum keeps the days of the credited amount", "the days that come back leave out the unpaid part", "what a payment brings back goes to the last credited dispute" |
| Shown by the very example that its row in `proof-design.md` §19 names | 82 of 82 (`rows.py`) |

Three are rare in drawn streams, with one hit in about 1,500: the repeat fee seven statements back, and the last two in the row above. Their examples E71, E72 and E73 carry them.

## 6. `DISP-145`

**It now promises only what it does for a payment.** A payment that had entered is left to the later text, "a payment that was never entered" stands in design §7.1, and `DISP-119` is on the list.

One case is still open, and only the author's page to me says so. The line sends a correction to every line that uses the sets of `DISP-071`, so to `DISP-141`, which now orders by `turn`. A correction that is no dispute has no `turn`. Where it is a money of its own this does not matter. Where it is about the money of a dispute, `H` has no answer. Add to `DISP-145`: "Such a correction is a money of its own in `DISP-141`; a text that brings one about the money of a dispute states where it stands in the order." Not blocking: version 11 has none.

## 7. What was not run

Rust: no new run. No `.rs` or `.toml` file changed, `world-specs.md` did not, and the changes in `proof-design.md` start at line 2604, outside the part that `proof-errors` reads. The run at `d68ac8cf` stands. The mutation kinds were not repeated, since no record changed. Not looked at: any program that joins versions 9, 11, 22 or 23. The new model is in `model/fourth/`.
