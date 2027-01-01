**Step 11 (disputes) holds with corrections: one line written at the join, `DISP-163`, gives wrong interest already for a purchase cleared in two parts, and the texts give two balances, 100,000 cents apart, for one purchase, depending on the day of a verdict. Step 13 (kinds of authorization) holds for version 13. From version 17 on two of its open questions must be settled first, because an extension for 0 and an extension answered by the network meet lines that were not written for them.** No finding changes a value in an existing example.

# Fresh reading of steps 11 and 13

Read at commit `9fa2e703` of `cc/line`, in a clone of my own. Step 11 is `19c2eed3`; the line before both is `f0302cba`. Nothing in a repository was changed, nothing committed, no Rust run.

**Words.** A *part* is one clearing of a purchase that clears in several. A *claim* is the cardholder's dispute, a *verdict* its outcome; *upheld* means for the cardholder. An *estimate* is a first approval whose amount can still grow; an *extending request* raises it or renews its term; it *joins* the open approval, the *bearer*, and its own amount becomes 0 (state 6, `SERVED`). A *late answer* is the issuer's answer after the network has already answered in its place (*stand-in*). A *block* is a run of days of stand-in.

**How I know** is given each time: *read*, *by hand*, *by script*. "On the model" means the lane's own Python model. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. Ids are short: `DISP-`, `LIFE-`, `STANDIN-`, `WIRE-`, `ENTRY-`, `TOKEN-`, `REFUND-` stand for `NC-GYM-CARD-RULES-…`, `OPS-`, `RUN-` for `NC-GYM-CARD-ENGINE-…`.

| Step | Verdict | Reason |
|---|---|---|
| 11 | holds with corrections | Findings 1 and 2 before version 11 is built. The repair of DV11 is sound. The other lines on refunds and disputes agree with my hand cases |
| 13 | holds with corrections | Nothing wrong at 13 itself. Findings 3 and 4 are due before version 17 is built; finding 5 is one false sentence |

## To settle before building

| Before building | What |
|---|---|
| version 11 | Finding 1 (correct the line). Finding 2 (a ruling about money). Question 11-5 (the owner should see it) |
| version 13 | Question 13-6 (what the evidence value covers), because it changes the test vectors |
| version 17 | Findings 3 and 4, which are questions 13-1 and 13-2 |
| version 20 | Questions 13-4 and 13-5, both small |

## Findings, by weight

### 1. `DISP-163` counts a part that came later; the limit in `DISP-166` is one part too high

- **Place:** `rules/disputes-specs.md:155` and `:136`; `rules/disputes-design.md:497`; question 1 of the step page.
- **What is wrong:** `DISP-163` says how much one day leaves out of the interest sum for a purchase with a refund. It starts from `posted` as it stands now, so a part posted in a later cycle raises the figure for days before it. `DISP-162` takes such a part out again (`last_cycle_posted`); `DISP-163` does not. The design says the table is exact "as long as at most one later cycle has posted to it", and `DISP-166` exempts only purchases with more than two parts. Two parts are enough to go wrong.
- **Smallest case** (rate 73%, so 500 cent-days are 1 cent; fees 2,500 and 3,500): on 1 January part 0 of 100,000 and another purchase of 500,000. Claim about part 0 on 26 January, refund of 100,000 on 30 January, upheld.

| Verdict | Part 1 of 100,000 | As the line has it | Right |
|---|---|---|---|
| 5 February | 10 February | Interest back 5,600. After the part, the interest of statement 1 is worked out as 30,440 and no longer 31,040: **DV5 reports a right table** | 5,600 and no report |
| 11 February | 10 February | Interest back 6,200 | 5,600 |

  The 600 are three days, 30 January to 1 February, of 100,000 each: 300,000 cent-days. They go to the cardholder.
- **How I know:** by hand, and on the model. In 150 random streams with one or two parts, one broke DV5. The joining agent's 600 random runs did not show it.
- **Smallest change:** in `DISP-163`, "its `posted`, less its `last_cycle_posted` where its `last_cycle` is above `j`, less what the refunds …". With this planted in a copy of the model, both cases give 5,600, the 17 runs of RD1 to RD11 stay right, and the same 150 streams break nothing. The sentence in §13.1 is then true. `DISP-166` can stay at "more than two".
- **What stays:** a part posted later *within* cycle `j` still counts for that cycle's earlier days. The table cannot tell it, and no invariant sees it. It favours the cardholder. §13.1 should say so.

### 2. The day of a verdict against a later part moves the balance by the whole part

- **Place:** `DISP-142`, `DISP-143`; `rules/disputes-design.md` §13.1, rules 1 and 3. Not named on the step page.
- **What is wrong:** what is left is counted for the purchase, not for the part. 100,000 and another 50,000 on 1 January; claim about part 0 on 3 January; part 0 refunded on 5 January; part 1 of 100,000 on 10 January.

| Verdict, upheld | Credited | Balance |
|---|---|---|
| 8 January, before part 1 | 0 | 150,000 |
| 12 January, after it | 100,000 | 50,000 |

  In the second row the cardholder gets the refund and the credit, and pays nothing for a part that nobody disputed. The two rows are the same purchase, the same claim and the same refund.
- **How I know:** by hand, and on the model; no invariant speaks.
- **Is it an error?** Not by the lines, which say exactly this. A refund names a purchase and not a part, so it is a question for the owner. I would cap the credit as it stood when the refund was credited: a refund that leaves less than is in dispute lowers what the dispute can still credit. That needs a place; bytes 36 to 39 of the DISPUTE slot are free. If it is left, §13.1 must name it.

### 3. A late answer of 0 is a dead letter (question 13-1)

- **Place:** `STANDIN-109` (`1 <= primary_value`), `WIRE-073`, `WORLD-1436`, `WORLD-1439`.
- **What is wrong:** `LIFE-217` lets the report of an extension for 0 in, and nothing lets its late answer in. `WORLD-1436` plans such an answer for every late request, with the request's amount. So a world of 17 or higher with estimates can hold a record that is dead-lettered. The named sets have no estimates, so none of them shows it.
- **How I know:** read. That `generate` then ends with exit 70 is the step page's word.
- **Smallest change:** a line beside `LIFE-217` for `LATE_ANSWER` from 17 on, and the exception in `WIRE-073`. Say also what `STANDIN-129` does: it refuses `y > open_to_buy − holds_window`, so a late 0 is refused on an account over its limit, where `LIFE-154` approves the same 0 in time.

### 4. `standin_breaks` rises on right tables (question 13-2)

- **Place:** `STANDIN-151`, `STANDIN-162`.
- **What is wrong:** both read `request_amount` as it stands at the end of the block. A join has set that of the extension to 0. Every extension for more than 0 that the network approves and that joins an approval outside its block gives one false break.
- **How I know:** by hand, and on the joined model in three streams of mine, one of them with a late yes and no report missing. Two of the three broke in this way. In the third the break was right: the block ended before its report came.
- **Smallest change:** compare the recorded amounts of the block's approvals, as `STANDIN-076` already does at 13 to 16. The engine needs a source for that amount: the joined slot no longer has it. Until then the count cannot be used as a sign of a lost report.

### 5. "A joined approval has no posting: state 8" is not always true

- **Place:** step 13, the row on version 11.
- **What is wrong:** a claim can be cleared under the joined number. Estimate 15,000 under number 0, extension 10,000 under number 1, clearings of 15,000 and 10,000 each under its own number: number 1 is `SERVED` with `posted` 10,000 and `flags` 6. A dispute about number 1 is then opened. Refunds and disputes meet by number, so a refund of 25,000 under number 0 and an upheld claim of 10,000 under number 1 are both credited in full, 35,000 for 25,000.
- **How I know:** the posting on the joined model; the dispute by reading, since no model has both.
- **Weight:** small. The source has every clearing carry the first number, and the generator does so (`WORLD-1060`). Correct the sentence and name the case in approval kinds design §7.

### 6. The lines on refunds and disputes rest on one program by their own author

`DISP-155` to `-166` are in `gym/card-year/third-model/disputes/disputes_refunds.py` alone. The second model, `disputes_b.py`, knows no refunds. The random runs are judged by DV4, DV5 and VI2, which use the same functions as the model, so a misreading in them stays silent. The step page says the invariant checker knows no refunds; it does not say that the model has no second. **Smallest change:** say it there, and have the second model written from the lines before version 11 is built.

### 7. Changes of meaning that the step pages do not name in their text

They stand only in the annexes, as word differences. I think each is right.

| Line | What changed |
|---|---|
| `LIFE-209` | The promise that `flags` stay 0 leaves out a clearing posted while the first approval still waits for its report |
| `LIFE-138` | "Equal to version 12" now excludes streams with an `ADVICE` of 0 |
| `WORLD-1431` | Request numbers are kept between 13 and 17 only without estimates |
| `WORLD-947`, `DISP-112` | A generated or well-formed claim is capped by what refunds have left |

### 8. Two lines carry several rules in one sentence

`DISP-163` has three cases and `DISP-165` two formulas with five terms. I get one reading from each, but only with the model beside me. Splitting them by case costs nothing now.

## What the joining agent wrote itself

| Lines | One reading? | From the texts, or new | Judgement |
|---|---|---|---|
| `DISP-155`, `-156`, `-158`, `-159` | yes | From T6, the refund text and HR-D15. New: the step takes the surplus back without an order. Other reading: the issuer orders it | sound |
| `DISP-157` | yes | Follows from `-156` | sound |
| `DISP-160` | yes | From T4. Other reading: only what was credited, so fees stay when the merchant refunds first | sound |
| `DISP-161` | yes | New. A refund after the due test does not reopen it (question 11-4) | sound |
| `DISP-162` | yes | New: the refund comes off first. Exact for one later cycle only (question 11-1) | sound within that limit |
| **`DISP-163`** | yes, hard to read | Meant as the daily form of `-162` | **wrong, finding 1** |
| `DISP-164` | yes | From `-156` and T1 | sound |
| `DISP-165` | yes, hard to read | From the refund text's oldest-first rule | sound |
| **`DISP-166`** | yes | New | right only after finding 1 is corrected |
| `WORLD-966` to `-975` | yes | The pattern of the older versions | sound (read) |
| `PROOF-1795` to `-1797` | yes | The pattern of the dispute streams | sound (read) |
| DV11: `DISP-152`, E95 to E97 | yes | The looser form was the other choice | sound. An accepted clearing sets its `parts` bit at once, and E97 shows what the looser form would miss |
| `OPS-247` | yes | The engine's side of `LIFE-217` | sound |
| `RUN-371` | yes | The pattern of the older versions | sound |
| `LIFE-217` | yes | New. The design says the network reports an extension for 0; the lines refused it. Other reading: dead letter, and the extension waits for good. It accepts a 0 for *any* approval. At 13 to 16 no report's amount was ever compared; from 17 on `STANDIN-136` drops a wrong one | sound |
| S42, the added paragraph | yes | Follows from `LIFE-217` and `STANDIN-136` | sound |
| `WORLD-1103` | yes | New: a mutated leg keeps a correct evidence value, so the fault planted is the only one | sound |
| `WORLD-1104` | yes | New. Other reading: a hotel extends without the card, so as card on file | sound. It means a single-use card is never extended (question 13-3) |
| `WORLD-1105` | yes | New. Keys cannot collide with those of an attempt | sound |
| `kinds_streams.py` | — | The generator now asks whether the extension can be sent before it counts on it | sound. My two comparisons of 350 streams raise no violation |

## Where the new versions meet the joined ones

| Meeting | Deciding line | Case |
|---|---|---|
| Dispute on a stand-in approval | `DISP-048` looks at the posting alone | Approved by the network, cleared at 20,000, claimed: opens. The late answer changes neither `posted` nor the dispute. By hand |
| Dispute, virtual card number | Tokens design §13; `DISP-028`, `NUMBER-011` want `secondary_value` 0 | Limit 50,000, purchase 20,000, upheld: account +20,000, `card_left` stays 30,000. By hand |
| Claim record and the limits | `ENTRY-014`; the request count takes `AUTH_DECIDE` alone | Limit of 2 requests: request, claim, request. Both are allowed. By hand |
| Estimate in stand-in, cleared in parts, interest, refund | `LIFE-163` to `-170`, `REFUND-030`, `-031`, `LIFE-190` | Below. By hand and on the joined model |
| Extension across the change of year | `SWITCH-057` allows 4 to 5 and 5 to 6 only. Approval kinds design §1 says a change into 13 is not offered | A marked record in a changed year is dead-lettered by both parts. Read |
| Refund that names a joined number | `REFUND-041` | 5,000 under number 1: credited in full, `NOT_POSTED`, balance 20,000. On the joined model |

**The fourth case.** Version 17, 73%, limit 100,000. Estimate 15,000 on 1 January and extension 10,000 on 10 January, both answered by the network and reported. Parts of 10,000 on 12 January and 12,000 on 20 January, refund of 14,000 on 25 January. By hand: hold 25,000, then 15,000; the last part posts 22,000 in all and releases 3,000; the refund takes 10,000 old and 4,000 new; balance 8,000, no fee, no interest, statement 1 is 8,000. The model gives the same.

**What version 13 beside the later versions leaves unchecked.** One model has 13 with 8 to 10, 12, 17, 20 and 21, and nothing stands against it. No program has disputes together with 12 or any later version. The three cases I think most likely to be wrong:

1. **A stay cleared in two or more parts, refunded and disputed.** Estimates make parts common, and findings 1 and 2 need exactly these. Above two parts `DISP-166` switches the checks off.
2. **A stay cleared under two numbers, refunded under one and disputed under the other** (finding 5).
3. **One long step** in which an extension is confirmed, the estimate's term ends, a clearing is posted and a claim about it is taken in. `DISP-042` names the order; no program has run it.

## The open questions

Ranked by what must be settled first. Each is undecided by the texts, except where I say otherwise. These are my leanings, not rulings.

| # | Question | I would take | Why, and what it costs |
|---|---|---|---|
| 11-1 | A purchase over three cycles | First correct `DISP-163`; then keep the line | I get the step page's values: 0 and 6,200 before the third part, 2,500 and 7,740 after it. Exact values need a stored figure per dispute in bytes 36 to 39. Keeping the line costs the issuer 4,040 in that case, and the checks of such accounts |
| 13-1 | Late answer of 0 | Accept it | Finding 3. Costs one line, one exception and a case |
| 13-2 | End of a block after a join | Compare recorded amounts | Finding 4. Costs a place for the amount |
| 13-6 | What the evidence value covers | Cover `kind` and `first` from 13 on | A final request can be turned into an estimate on the way and still counts as proven. Cheap now: new vectors at 13 and above. Dear once built |
| 11-5 | Refund over two statements, the old part in dispute | The other value: the undisputed money first | As it stands, 30 keep bearing interest although the balance no longer has them, if the free period is lost. That is against the cardholder. Costs a change in `DISP-165` |
| 11-3 | Minimum after a refund of disputed money | Keep 15,000 | It is the refund text's rule for every refund. 5,000 is kinder and would need that rule changed too |
| 11-4 | Fee after a refund that came after the test | Keep the fee | The refund text decides it: a refund after the due test does not reopen it |
| 11-2 | Order of a refund and a verdict in one step | Keep the refund first | Same balance either way |
| 11-6 | `credited_day` in a long step | Keep the last day | No amount depends on it |
| 13-4 | Virtual card below 0, extended for 0 | Approve | `LIFE-154`'s reason holds for the card too. Costs one exception in the version 20 or token lines |
| 13-3 | Single-use card, extended | Keep the refusal | A single-use number that works twice is not one. Price: a stay booked with one cannot be renewed |
| 13-5 | An extension for 0 costs a point | Keep | The count is about unproven tries, not money |
| 13-7 | Lower bound in VS2 and VS7 | Keep one direction | A tighter bound needs a count of its own |

The owner has also not seen HR-D15 (the step takes the surplus back by itself). I would keep it.

## My hand cases

Worked from the lines, then played on `disputes_refunds.py`. 100,000 and 50,000 bought on 1 January, rate 0. All agree.

| Case | Result |
|---|---|
| Refund of 40,000 before a claim of 100,000 | 60,000 in dispute, 50,000 asked for; credited 60,000, balance 50,000 |
| Refund of 100,000 between claim and verdict | 50,000 asked for; credited 0, balance 50,000 |
| Credit of 30,000, then refund of 40,000 (RD3) | `debit` 0, **80,000** asked for, balance 80,000 |
| Credit of 100,000, then refund of 40,000 | `debit` 40,000, balance 50,000 |
| Verdict for the merchant, then refund of 100,000 | `debit` 0, balance 50,000 |
| Two claims on one part, 60,000 and 40,000, refund of 30,000 | 50,000 asked for; credited 60,000 and 10,000; balance 50,000 |
| Credit of 100,000, then two refunds of 100,000 | `debit` 100,000 and 0, the second marked over-refunded; balance −50,000 |
| Questions 11-3, 11-4, 11-5 | The values of the step page |

**A refund taken back:** no record of version 11 does this. A credited refund never changes (`REFUND-045`), and a second record for its slot is ignored (`REFUND-026`). I took the credit that a refund takes back (`debit`) as the nearest case.

## The samples of changed lines

By script I compared each line with its text branch (own lines) or with the line before the step (older ones), and sorted by how many words other than version numbers changed. I read the differences from the top, so these are not random samples: they are where a change of meaning is likeliest. My script counts older lines whose version list alone grew; the step pages list those apart.

| | Changed | Only numbers and bounds | Read |
|---|---|---|---|
| Step 11, own lines | 81 | 14 | 40 |
| Step 11, older lines | 292 | 236 | 40 |
| Step 13, own lines | 109 | 64 | 40 |
| Step 13, older lines | 336 | 257 | 45 |

What is required changed in the lines of finding 7, and in those the step pages do name: the lines that now say "found wrong" (`DISP-160`), `STANDIN-076`, `STANDIN-158` (question 13-7), `ENTRY-029` and `-030`. The rest bound, renumber or name a further version.

## Ids

By script, over all specs files: 5,666 ids, none twice; 5,077 of them requirement lines of the card year, as the step page says. `PROOF-676` to `-699`: none defined, none cited. The five moved ids of version 13 are right: each cited line in the copy `6a2269c8` is the one the text meant; on the line `WORLD-1075` and `-1076` still cite theirs, and `-1068` and `-1072` no longer do. The four CRC vectors of `LIFE-146`, `-147`, `DISP-029` and `-030` are right.

## Checks repeated

Python only, at most two processes at a time, in a copy of my clone, apart from three overlaps of some minutes in which a third short script ran.

| Check | Result |
|---|---|
| `disputes_check.py examples`, `planted`, `raised`, `vectors`; `disputes_prose.py`; `disputes_refunds.py` | as the step page says |
| `disputes_check.py compare 400` from stream 951 on | 810 streams, 0 differences, 0 violations. The joining agent had stopped after about 950, so the pool holds about 1,760 streams and not 1,400 |
| `disputes_check.py compare 30`, from seed 70,000; `disputes_refunds.py runs 600` | 123 streams, 0 differences, 0 violations; 600 runs, 0 broken |
| `kinds_check.py compare 200`, from seed 0 and from seed 50,000 | 350 streams each, 0 differences, 0 violations |
| `kinds_check.py examples`, `planted`, `vectors`, `seven`; `kinds_joined.py`; `kinds_prose.py`; `kinds_lines.py` | as the step page says |
| `lines` and `facts` of tokens, front of path, stand-in, stand-in complete, entry limits, card numbers, year change; the prose scripts of interest, refunds and parts | exit 0 |
| Examples of tokens, stand-in complete, entry limits and card numbers; `joined/joined_check.py` | exit 0 |
| `joined_check.py --landed 1,…,13,17,20,21` of the notes | no errors; 66 lists and 7 sentences to read, the numbers of step 13 |
| **`numbers_check.py older`** | `KeyError: 'older'`. There is no such command. The function `older()` is called by the command `twelve`, which runs: 34 examples of version 12 at version 21, 8 come out otherwise. Nothing is broken; the step pages use a wrong name |

## Not verified

- No Rust, so nothing about the built programs. Nothing of 11 or 13 is built.
- Disputes together with 12, 13, 17, 20 or 21: by reading and by hand only. No program exists.
- The 27 own and 16 older changed lines of step 11, and 5 and 34 of step 13, that the script ranked lowest but not as numbers only: I did not read their differences.
- I stopped a longer random search for finding 1 (400 streams each way) before it ended. The figures given are those of 150 streams each way.
- I did not run `misreadings`, `mutants`, `twins`, `idle`, `kinds_world.py`, the scripts under `checks/` (only `questions_v13.py`'s code, as a driver) or the mutation kinds.
- `WORLD` and `PROOF` lines were judged by reading. The claim that `generate` ends with exit 70 was not traced.
- Of the two earlier inspections I read the last look at version 11 and the opening of that of version 13.
- The seven sentences and 66 lists that `joined_check.py` prints were counted, not read again.
- The corrected `DISP-163` was tried on the joining agent's model only.

## Clock

Begun 31 December about 20:14; page written 20:40.
