**`e2607b14` holds. `495191fe` holds with corrections, and none of them is about money. I found no case in which the joined text and the two models give different cents, and no seed on which the models differ. Version 19 sits rightly below 20 and 21. But the merge lost clauses that version 19's own text had: four old requirement lines now ask for the opposite of version 19, and one list lost its entry. B-119 names three streams that cannot be made; there are five.**

# Fresh reading of step 19 and of the housekeeping before it

Read at commit `495191fe` of `cc/line`, in a clone of my own. The line before the two commits is `7d935085`; the renumbered text of version 19 is `9c187223`. Nothing in a repository was changed, nothing committed. I read the joined texts and models before the author's page `19.md`.

**Words.** A *wrong bank* is a bank in a record that is not the bank of the merchant in the same record. The *unassigned bank* is owed a charge when nobody knows the merchant. A *take-back* is the merchant withdrawing a refund already credited. What *stays* is the part of such a refund that the cardholder keeps, because a dispute was won. A *position* is what a bank is owed so far; below 0 it owes.

**How I know** is given each time: *by hand*, *played* (on both joined models, equal tables), *by script*, *read*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. Short ids stand for `NC-GYM-CARD-…` and `NC-GYM-CARD-RULES-…`. My scripts are in `19-reader/`.

| Commit | Verdict | Reason |
|---|---|---|
| `e2607b14`, B-106 to B-116 and `SWITCH-032` | **holds** | The seeds fail and pass where the entries say. B-114 to B-116 are open at the head, as they say |
| `495191fe`, version 19 | **holds with corrections** | Findings 1 to 4: old lines that version 19 makes false. Finding 5: B-119 is too short. No cents in any of them |

## To correct, and when

| When | What |
|---|---|
| Before step 22 builds on it | Findings 1 and 2: four lines. A lane that reads "`R` is 9 or higher" will write a program that refuses every refund of version 19 |
| Before a program or generator of version 19 is written | Findings 3, 4 and 6 |
| Can wait | Findings 5, 7 and 8 |

## Findings, by weight

### 1. Two engine lines refuse, or forget, what version 19 writes into a refund

- **Place:** `engine/engine-specs.md:604` (`ENGINE-OPS-151`) and `:606` (`ENGINE-OPS-153`).
- **Hurts:** nobody's money in the models. A program built from line 604 would refuse every refund; for a refund of 4,000 the cardholder would miss 4,000.
- **What is wrong:** both begin "Where `R` is 9 or higher". The text of version 19 had changed both to "9 to 18" (`9c187223`). The join kept the old words. So at 19 both hold beside the new lines and contradict them:

| Old line | What it asks at 19 | New line |
|---|---|---|
| `OPS-151`: `REJECT` a refund that fails the checks of `refunds-design.md` §4 | There payload bytes 16 to 63 are zero. Every refund of version 19 has its bank in 36 and 37, and a bank is never 0 in a right one | `OPS-391`: `PASS` |
| `OPS-153`: change the slot "exactly as" `refunds-design.md` §6 | Byte 2 is not written | `OPS-393`: byte 2 is written |

- **Smallest case by hand:** `ACQUIRER-018`, a refund of 4,000 through bank 1. By `OPS-151` a dead letter, by `OPS-391` credited and marked.
- **Why no check speaks:** the checks of old lines (`old_lines_v18.py`, `old_lines_v19.py`) try the rules lines, not the engine lines. The author's list of changed lines does not name these two.
- **How I know:** by script (`lost43.py` lists the lines that version 19 changed and that stand in the merge as before; I read all 43), and read. Of the other 41, three are in findings 2 and 4 and one in finding 8. The rest end below 19 or say the same by another line.
- **Smallest correction:** "Where `R` is 9 to 18" in both, as the text had it.

### 2. Two world lines want the bank's bytes to be zero

- **Place:** `world/world-specs.md:647` (`WORLD-609`) and `:721` (`WORLD-667`).
- **Hurts:** nobody. 0 cents.
- **What is wrong:** `WORLD-609` says how a `CLEARING` and a `REVERSAL` are written at version 7 or higher: bytes 16 and 17, "and all others 0". The text had added "bytes 36 and 37 excepted where the rules version is 19 or higher". It is gone. Its sister for refunds, `WORLD-774`, kept the same words. So `WORLD-609` and `WORLD-1578` ask for different bytes in every charge of version 19. By `WORLD-609` every charge would carry bank 0 and be a dead letter.
- `WORLD-667` is the damage "a reversal with a byte that is not zero": byte `16 + below(48)`. The text had bounded it at 18, and `WORLD-1599` takes over from 19. The bound is gone; its sister `WORLD-826` kept it. By hand: with a draw of 20 or 21 the old line hits byte 36 or 37. The reversal then only comes from a wrong bank and takes effect (`ACQUIRER-027`), while `WORLD-673` wants one dead letter.
- **Why no check speaks:** the world scripts make the streams from the newer lines.
- **How I know:** by script and read, as finding 1.
- **Smallest correction:** the two clauses of `9c187223`.

### 3. Three more places that do not know of the bank

| Place | What is wrong | Correction |
|---|---|---|
| `rules/front-of-path-specs.md:65`, `FRONT-039`, "`R` is 10 or higher" | It lays out an APPROVAL slot with "reserved bytes 36 to 43". From 19 on 40 and 41 are `acquirer`. `REFUND-022` got the clause, this one not | "40 to 41 excepted where it is 19 or higher (`ACQUIRER-020`)" |
| `world/world-specs.md:936`, `WORLD-869`, "10 or higher" | "so zero in their payload bytes `18..64`", of charges, reversals, advices and refunds | The same exception |
| `engine/engine-design.md:1128` | The zero check of a charge looks at bytes 18 to 63 "from version 7 on", of a reversal at 16 to 63. §23 does not say that 36 and 37 are left out from 19 on | One bullet *Payload* in §23.4 |

Who is hurt: nobody, 0 cents. No check reads these lines. *Read.* The first two were never changed by the text of version 19, which did not have version 10 below it. So they are gaps of the join, and no script that compares with the two parents can show them.

### 4. The list of versions with at most 2,047 requests lost version 19

- **Place:** `proof/proof-specs.md:1454` (`PROOF-1454`).
- **What is wrong:** it lists the versions at which the command refuses more than 2,047 requests for each account with exit 64. The text had "or `--rules-version 19`". The joined list goes from 17 to 20. 18 and 16 are missing too, and that is older; `proof-design.md` cites the line for 18. `WORLD-597` has all versions, so the refusal itself is not in doubt. 0 cents. *By script.*
- **Smallest correction:** add 16, 18 and 19.

### 5. B-119 names three streams that cannot be made; there are five

- **Place:** `gym/card-year/BREAKS.md`, B-119; `proof/proof-specs.md`, `PROOF-1769` and `PROOF-1970`.
- **What is wrong:** `mutate` refuses a kind without a target. B-119 says so of `hostile-returns`, `hostile-offers` and `hostile-openings`. Two more lines name "every mutation kind" of their version over a set that lacks targets:
  - `hostile-credits` (version 14). `credits` is `refunds` with no dispute and no token (`WORLD-1141`). So the nine kinds about late requests, 54 to 61 and 63, have no target, and neither have those about disputes and numbers.
  - `hostile-disputes` (version 11). `disputes` is `interest` with disputes (`world-design.md` §19.1). `interest` has no late request (§16.5), so the same nine have no target.
- Nobody is hurt; 0 cents. The fixtures do not exist. *Read.*
- **Smallest correction:** name both in B-119, with their lines.

### 6. The damage "another merchant beside the evidence" now also makes the bank wrong, or not

- **Place:** `world/world-specs.md:984` (`WORLD-905`) and `world/world-design.md:2173` (kind 100).
- **What is wrong:** the kind gives a request the next merchant and keeps the rest. At 19 the next merchant has another bank whenever `Q` is above 1. No line says whether the bank in the record follows. If it does not, the stream breaks W39 as well, and the column "Breaks" does not say so. If it does, `WORLD-1598` has to say it. The request is a dead letter either way, for its evidence. 0 cents. *Read.*
- **Smallest correction:** "W39 from version 19 on" in the row.

### 7. Two small things on the author's page

- **Choice 3.** The page says a late answer "names no merchant, so no bank". The record has a merchant at byte 72 (`STANDIN-111`), and the rules ignore it. The result is right: the bank's bytes must be zero there (`STANDIN-104`), and nothing asks for a bank.
- **Choice 5** is priced at 0, since such a request can never be approved. But the other reading would spend points, and a later true purchase would miss them. With three points, a keyed purchase through the wrong bank and the same from the right one: taken, the second is approved; the other way it is refused, **10,000** not spent by the cardholder (by hand, H14; played on both models: the taken reading).

### 8. Older sentences that 19 makes stale

`rules/credit-balance-design.md:126` says that bytes 2 to 3 of a REFUND "stay free"; byte 2 is the mark from 19 on. `rules/acquirers-design.md` §11 has an empty line in the middle of its table, so the last rows are not shown as a table. `ENGINE-RUN-004` lists the run parameters that come from the manifest alone; the text had put `Q` in, and the join left it out, as it leaves out `PLACES` and `OFFERS`. *Read.*

## Question 1: lost, doubled, altered

By script (`ids.py`, `prose.py`, `lost43.py`).

| What | Count |
|---|---|
| Requirement lines before, and after | 6,221 and 6,402 |
| Lost from the line, or there twice | 0 and 0 |
| Of version 19's own 179 lines, missing | 2: `ACQUIRER-015`, `-022` |
| In neither parent | 4: `PROOF-2361`, `ACQUIRER-061` to `-063` |
| Box or file changed | 0 |
| Old lines with other words | 394. 282 of them, all of the world leaf, have almost always only 19 in a list. I read the rest word by word |
| Lines that version 19 had changed and that are as before in the merge | 43. 5 are losses (findings 1, 2 and 4) and `RUN-004` is a sixth, without weight. 37 are right |
| Paragraphs, tables and example rows of 88 files | None lost without an heir but those that version 19 replaces: sentences about areas that did not exist then. None doubled |

`ACQUIRER-015` and `-022` are rightly dropped. The first lists the record kinds without 7, 9, 10, 12, 14 to 17 and 20, and `STANDIN-105` has the right list. The second wants bits 2, 6 and 7 of `legs` to be zero, which versions 6 and 13 use.

## Question 2: below 20 and 21

- **The way of a request.** One order only: the number is resolved (21), the record is checked, the request limit counts, then the route with issuer and bank, then the entry limits (20). H9 and H10 try it by hand.
- **Bytes.** REFUND byte 2, APPROVAL 40 to 41, record bytes 100 to 101 and the PARTY slots stand in `ALLOCATION.md` for 19. I searched the texts of 22, 23 and 24 on their branches: no other claim.
- **Known bytes.** I wrote the CRC anew (`crcs.py`) and worked out five, not two: `ACQUIRER-016`, `-017`, `-018`, and both of `NUMBER-026`, `0x1F8F8764` and `0x8BB87F7C`. All five are as stated. The bank in the bytes is 3, and 77 mod 3 + 1 = 3. The evidence value does not cover the bank, so it did not have to change.
- **Dead letters.** At 20 and 21 a charge through the wrong bank is one, and a record for a bank's slot is one (H10).

## Question 3: the thirteen choices

I do not decide. *One thing?* says whether the text can be read in one way only.

| # | One thing? | Smallest case where the readings part |
|---|---|---|
| 1, take-back | Yes (`ACQUIRER-061`, `-062`, §7.2) | 60,000, worked below |
| 2, no record of the request | Yes (`ACQUIRER-031`, §7.2) | 20,000 between two banks, worked below |
| 3, late answer | Yes, for another reason than the page gives (finding 7) | 0 |
| 4, codes in VQ9 | Yes (`ACQUIRER-058`) | 0. A checker that knows code 1 alone misses approvals of the network |
| 5, points | Yes (`ACQUIRER-024`, `ENTRY-013`) | 10,000, not 0 (finding 7) |
| 6, clause or end | Not everywhere: findings 1 to 3 | 0 |
| 7, two lines dropped | Yes | 0 |
| 8 to 11, 13, sets and comparisons | Yes | 0 |
| 12, known bytes | Yes | The request of 15,000 is approved with bank 3, and refused with 0 |

**Choice 1 by hand (BQ3).** 60,000 bought through bank 3. Refunded on the 5th, the dispute won on the 6th, the refund taken back on the 6th. 60,000 stay, so the cardholder owes 0. Then the merchant refunds again on the 12th; 60,000 of that are kept as a debit.

| | Issuer, taken | Bank 3, taken | Issuer, other reading | Bank 3, other reading |
|---|---|---|---|---|
| Purchase | −60,000 | +60,000 | −60,000 | +60,000 |
| Refund | 0 | 0 | 0 | 0 |
| Take-back | **−60,000** | **+60,000** | **0** | **0** |
| Second refund | 0 | 0 | +60,000 | −60,000 |

The models give the two columns "taken". The last row is new: under the other reading the merchant's bank pays twice, unless that reading also changes what a second refund books. Whoever takes the other answer has to settle this too. The invariants VQ3 and VQ4 would need `debit` and `stays` as well.

**Choice 2 by hand (H7, and BQ8).** 20,000 are approved by the network, the issuer is told by an advice, and the charge comes before the record. Unassigned +20,000, bank 3 nothing, issuer −20,000. Then the record comes, and a refund of 20,000. Now bank 3 stands at −20,000 and the unassigned bank at +20,000 for good. The cardholder is right in both readings. Played: the same.

**The case that no drawn stream had.** I wrote a generator for it (`stays.py`): wrong banks beside refunds that are taken back while a dispute of the same purchase is won. H6 is the smallest by hand: 60,000 bought, 45,000 claimed, 60,000 refunded through bank 1, the claim won, the refund taken back. 45,000 stay, the cardholder owes 15,000, bank 3 has its 60,000 again, bank 1 nothing, and the issuer stands at −60,000. Both models say so. Drawn: 2,000 runs from seed 900000, 2,914 take-backs with an amount that stays, 1,430 take-backs of marked refunds, 0 wrong. Among the first 600 of these runs, 186 hold a take-back of a marked refund where something stays, 3,910,000 cents in all. The first at version 19 is **seed 900003**: 60,000 taken back, 30,000 stay. So the case that the page says no drawn stream has is now drawn.

## Question 4: cases by hand, and misreadings

Sixteen cases, worked from `acquirers-specs.md` before a model ran (`hand19.py`). All are right on both models. Fifteen were so at their first play (H5b was written after the models had refused my first H5). H5 was wrong twice, both times by my slip (below).

| Case | What it asks |
|---|---|
| H1 | A charge refused for its bank, sent again a day later: the hold stands, 40,000 to bank 3 on the second day |
| H2 | Two parts in the name of two other merchants, then the true charge as a repeat: bank 3 is owed 30,000 |
| H3 | A day closed on time, and one closed late after a gap: no net stays open (VQ6) |
| H4 | Late answers to a request from the right bank (code 12) and to one from the wrong (stays 4) |
| H5, H5b | Bought through bank 3, given back by bank 1, sent by bank 2, taken back in time and too late |
| H6, H6b | Something stays, or the refund has a debit |
| H7, H8 | Network approval without a record; a refund of merchant 0 before the purchase |
| H9, H14 | Ceilings and points of version 20 |
| H10 | Numbers of version 21, a record for a bank's slot |
| H11 | At version 18 the two bytes are refused |
| H12, H13 | The request limit; three accounts, two issuers, one bank |

My first H5 had the take-back on the second day after the refund. Both models refused it, and they were right (`ACQUIRER-063`). It became H5b. My second H5 forgot that the TICK of the 6th closes the 5th, so that `last_net` of bank 1 is −30,000 (`ACQUIRER-040`). I had it right in H6. I changed my figure after the models differed from it, so H5 is weaker evidence than the others.

**My own misreadings**, eighteen, each in a copy of model A (`plants19.py`). Every one is noticed by at least one check of the repository. *Example* is an example of the acquirers folder, *case* one of BQ1 to BQ8, *streams* the drawn streams of the folder and of the join.

| # | Misreading | Line | Example | Case | Streams | `stays.py` | My cases |
|---|---|---|---|---|---|---|---|
| P1 | A repeat from the wrong bank sets the mark | 028 | RQ17 | – | both | yes | – |
| P2 | The last acquirer is booked for the unassigned bank | 035 | RQ13 | BQ8 | both | yes | H7 |
| P3 | One issuer owes for all | 034 | RQ2 | – | both | yes | H13 |
| P4 | `last_day` is the day of the TICK | 040 | RQ1 | BQ2 | both | yes | H1, H3 |
| P5 | A quiet day leaves `last_net` | 040 | RQ1 | BQ4 | both | yes | – |
| P6 | A refund is booked to the bank of its purchase | 037 | RQ19 | – | both | yes | H5, H5b |
| **P7** | **A take-back is booked to the bank of the purchase** | 062 | **–** | **–** | **join only, stream 26** | yes | H5 |
| P8 | A take-back takes the mark away | 062 | – | BQ2 | join | yes | H5, H6, H6b |
| **P9** | **A take-back books what the cardholder gives back** | 061 | – | BQ3 | **–** | yes | H6, H6b |
| P10 | The bank is kept in one byte | 020 | RQ42 | – | folder | – | – |
| P11 | The bank in the record is read as one byte | 009 | RQ31 | – | both | – | – |
| P12 | A request from the wrong bank uses no place of the limit | 023 | RQ4 | – | both | – | H12 |
| P13 | The network answers a late request whatever its bank | 024 | – | BQ1 | join | – | H4 |
| **P14** | **A claimed request from the wrong bank uses points** | 024 | – | BQ6 | **–** | – | H14 |
| P15 | An `AUTH_RECORD` from the wrong bank is a dead letter | 026 | RQ3 | BQ1 | both | – | H4, H9, H10, H12, H14 |
| P16 | A request from the wrong bank leaves its number free | 024 | – | – | both | – | – |
| P17 | A take-back of a marked refund moves no position | 062 | – | BQ2 | join | yes | H5, H6, H6b |
| P18 | At 18 the bank's bytes are let through | 008 | RQ35 | – | – | – | H11 |

P18 and the bold rows hang on one check of the repository each. P7 is the weak one: no example in the text has a refund in the name of another merchant than the purchase that is then taken back. H5 is such a case and can be taken as it stands: bought at merchant 77 (bank 3), refunded by 78 (bank 1) through bank 2, 30,000; after the take-back bank 1 stands at 0, bank 3 at +30,000, the issuer at −30,000.

**All 147 misreadings of model A**, 1 to 137 among them, with the author's own runner. Three are noticed by nothing, all of version 16: the minimum kept as printed after a refund (`OFFER-122`), the order in which a new part comes off (`OFFER-124`), and a refund that names an unposted purchase of the offer (*Words*). `16.md` says the same of the same three, so this is known, not new, and still so at the head. The other 144 are each noticed by one check or more; 25 of them by one joined case alone. The nine of version 19 gave what the page says.

## Question 5: fresh seeds

All at the head, by both models, every table compared after every TICK, through `light.sh`. Seeds nobody used before.

| Script | Versions | First seed | Runs | Wrong |
|---|---|---|---|---|
| `joined_acquirers.py` (the judge works from the records) | 19 to 21 | 610000 | 2,400 | 0 |
| `stays.py`, mine, with the same judge | 19 to 21 | 900000 | 2,000 | 0 |
| `b123.py`, mine, an offer and steps that close several cycles | 16 to 21 | 940000 | 1,200 | 0 |
| `joined_payouts.py` | 18 | 620000 | 500 | 0 |
| `joined_payouts.py` | 19 | 621000 | 400 | 0 |
| `joined_payouts.py` | 20 | 626000 | 400 | 0 |
| `joined_payouts.py` | 21 | 627000 | 400 | 0 |
| `joined_rate.py runs` | 18 | 622000 | 400 | 0 |
| `joined_rate.py runs` | 20 | 625000 | 300 | 0 |
| `joined_openings.py` | 18 (400), 20 (199), 21 (201) | 623000 | 800 | 0 |
| `joined_acquirers.py below`, 18 beside 19 | 18, 19 | 624000 | 400 | 0 |
| **Together** | | | **9,200**, 8,800 of them at 18 to 21 | **0** |

No difference, so no seed to name. In the first two rows: 1,190, 620 and 590 runs at 19, 20 and 21, then 667, 667 and 666.

## Question 6: B-123

The correction is right. What a refund of the running cycle takes off a purchase is one figure for the whole step (`OFFER-055`). Model B worked it out anew on every day, and after a second close in the same step it lost the refund. By hand: 20,000 bought and refunded in one step leave nothing that is new, so the sum is 0. Model A forms the figure once at the start and never had the slip. At `6a00c67e` and `7d935085` the seed 3208 gives 0 in A and 20,000 in B at versions 16, 18 and 21; at the head it gives no difference there and at 19 (*played*). My own generator finds the old fault at once: at `7d935085` 372 of 1,000 runs from seed 940000 differ (versions 16, 17, 18, 20, 21), the first at **seed 940000**, 0 in A and 360,000 in B. At the head 0 of 1,200 from the same seed, with 1,540 steps that close two cycles or more. (A first set of 1,200 from 930000 had no offer that took hold, by a fault of mine, and counts for nothing here.) No example rests on it: `joined_rows.py` passes at the head with the corrected model, and the line changed no stated value of an offer (*read*).

## Question 7: the eighteen entries

| Entry | At `6a00c67e` | At `7d935085` | At the head |
|---|---|---|---|
| B-109, seed 81636 | wrong by 50,000 and 15,000 | right | right |
| B-110, seed 40075 | A and B differ | right | right |
| B-111, seed 210325 | A and B differ | right | right |
| B-112, seed 405207 | V2 fails | right | right |
| B-113, seed 202480 | right, since the faulty check was never committed, as the entry says | right | right |
| B-114, seed 110034 | no take-back of that kind is wrong there | **100,000 wrong** | **100,000 wrong**: open |
| B-115, seed 222546 | counted as wrong | 257, counted as named | the same: open |
| B-116, `f1c.py` | | runs | prints the same as at `7d935085`: open. I did not work its 70 cents again; the reader of call 42 did |
| B-123, seed 3208 | A and B differ | A and B differ | right |

The format of `proof/proof-design.md` §12.1 is kept in the main: nine fields each, in order, no gap in the numbers. Two small gaps: some *Found by* fields name no revision, which §12.1 asks for. And corrected entries stand as `mitigated`, which §12.1 keeps for a cause that still stands in part, with a word on what is open; they say nothing of that. §12.1 has no status for "corrected, and no guard was seen to fail". The three open entries are really open. B-119 is open and too short (finding 5). The entries B-117 to B-123 say "corrected with version 19" and name no commit; `495191fe` can be put in now.

## Question 9: the findings of `call-42-READER.md`

None is changed, and none gets worse. Version 19 takes bytes that the play again does not read, and a take-back books the whole refund, whatever is found to stay. So the wrong `stays` of findings 1 to 3 there (50,000, 100,000 and 50,000) moves no position. That also means that no VQ invariant can see it: the whole error lies between the issuer and the cardholder. Under the other reading of choice 1 it would be passed on to the merchant's bank. Finding 5 there (two invariants call a right table wrong) holds at 19 as well: in H6b a refund that was taken back keeps a `debit` of 50,000. *Read, and by hand.*

## Question 10: the rule documents

Checked against Mastercard's *Transaction Processing Rules*, 9 June 2026, sections 2.11.2, 2.13.1, 2.13.2, 2.18.1, 2.20 and 3.15.1, and the *Mastercard Rules*, 1 December 2026, sections 5.4.1, 5.13, 8.2, 8.2.3 and 8.3. `acquirers-design.md` §12 contradicts none of them, and says itself that a claim by a wrong bank is covered by no source. One thing is left out: section 2.13.2 lets an issuer hold the money of a refund for a while when the history of the account gives cause. The design posts at once, which is allowed. 12 CFR 1026.12(e)(1) and (e)(2) and comment 12(e)(2)-1 (eCFR, issue of 30 December 2026) say what `refunds-design.md` §12 and `acquirers-design.md` §12 say of them.

## Checks run

At `495191fe`, in my clone, Python through `light.sh`. I ran 59 of the 77 commands that the page lists and one in a shorter form, and compared exit code and last line by script (the first 120 to 150 characters).

| What | Exit, page | Exit, mine | Last line |
|---|---|---|---|
| `joined_check.py` `cases`, `compare`, `examples`, `raised`, `beside 60 0 19`; `joined_hand.py`; `joined_rows.py` and its `raised`; `joined_least.py`; `joined_kills.py lives 6`; `joined_vectors.py check`; `joined_acquirers.py below 200`; `joined_rate.py lane` | 0 | 0 | the same |
| `joined_misread.py A 138 147` | 0 | 0 | the same |
| `acquirers_check.py` `examples`, `beside 300`, `raised`, `planted`, `clauses`, `vectors`, `compare 400` | 0 | 0 | the same |
| `acquirers_check.py dropped` | **1** | **1** | the same: the two rows of RQ37 |
| `acquirers_world.py`, `judged`, `attacks`; `acquirers_prose.py` | 0 | 0 | the same, with the same SHA-256 |
| The document checks of the other folders: prose, lines and facts | 0 | 0 | the same |
| `openings_check.py` `examples`, `planted`, `compare 200`; `openings_world.py attacks` | 0 | 0 | the same |
| `checks/old_lines_v18.py`, `old_lines_v19.py` | 0 | 0 | faults: 0 |
| `joined_check.py later`; `joined_world.py`; `acquirers_check.py misreadings` | 0 | 0 | the same |
| `joined_misread.py B 25 29`, the four of version 19 (the page ran all of B) | 0 | 0 | as the page's last line |

Not run: all of `joined_misread.py B`, and the 17 series from old seeds, in whose place I ran the fresh ones above. `pay_prose.py` ends with "277 not noticed 5" on the page as well.

**Rust.** Under the exclusive lock, once, at `495191fe`, in a new target directory, `CARGO_BUILD_JOBS=4`: `proof-core` 234 passed, 0 failed; `proof-errors` 74 passed, 0 failed, 2 ignored. The page has the same, at `e996d56f`. The clock log before the run (23:21:57) says back 0, load 58; after it (23:29:58) back 0, load 33. The light queue ran beside it, so no time of this run means anything. `proof-evidence breaks_md`, which reads `BREAKS.md`: 3 passed, 0 failed.

`acquirers_check.py dropped` names two rows of RQ37. The author's reason is right. By hand: with 65,441 accounts, 60 days and the parameters of the page the table of version 19 has 1 + 65,441 × 65,631 + 4 + `Q` + 1 slots, which is 4,294,967,295 at `Q` = 9,018, exactly the most there can be. The folder's own models have the smaller table of version 9, so for them both rows are accepted.

## Not verified

- The author's runs at `e996d56f`: that commit is in no repository I can read. So I cannot say that the head differs from it in two files only. The checks above were therefore made at the head itself.
- One author wrote version 19 into both models. My cases by hand and the judge of `joined_acquirers.py`, which goes by the records, are the only guard against a misreading that both share. No specialist has seen the choices.
- Of the 282 world lines that got 19 in a list I read the script's word differences, not each line against the program it asks for.
- Engine, world and proof lines are read. No model plays them.
- The older figures of B-106 to B-108 (600 runs each) were not counted again.
- A first trial of 30 runs of `stays.py` ran outside the light queue, for a few seconds. Its streams were faulty (evidence made for another merchant) and count for nothing.

## Scripts (`19-reader/`)

`ids.py`, `wd.py`, `lost43.py` (requirement lines over the three commits), `prose.py` (everything else), `crcs.py` (known bytes), `hand19.py` (cases by hand), `stays.py` (wrong banks and what stays), `plants19.py` (my misreadings), `b123.py` (steps that close two cycles).
