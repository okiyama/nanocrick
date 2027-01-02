# Step 19: version 19, the banks on the merchants' side

Worktree `~/projects/nanocrick-line`, branch `cc/line`, not pushed.

| | Commit |
|---|---|
| Head before | `7d935085` (corrections after the reading of 16 and 18, call 42) |
| Housekeeping: `SWITCH-032`, B-106 to B-116 | `e2607b14` |
| The text's head | `aabfb6c0` on `cc/acq-text` |
| Renumbered copy | `9c187223` |
| **The merge, and head after** | **`@MERGE@`** |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle` differs from the head before. `BREAKS.md` differs by B-106 to B-123. This lane took the numbers **B-106 to B-123**; the lane that joins the line with the build renumbers them.

The text was written on version 9. Here it stands on 18, and 20 and 21 stand on it.

## Where I had to choose

Each row has the reading I took, which is the one that is cheaper to reverse, and the other one. Cents are those of the smallest case.

| # | Question | Taken | The other reading | Smallest case, cents |
|---|---|---|---|---|
| 1 | **A refund that is taken back, of which something stays with the cardholder** (14, 11). By how much do the banks book back? | By the whole refund (`ACQUIRER-061`, `-062`). `credit-balance-design.md` says already that the merchant's bank gets its amount again | By what the cardholder gives back, `refund_amount − debit − stays` | BQ3: 60,000 of 60,000. Taken: the issuer bears them. Other: the merchant's bank does. Also in the section for the owner |
| 2 | **A purchase that the network approved and whose record never comes** (6, 17), charged all the same. Which bank is owed? | The unassigned bank, as for every charge without a record (`ACQUIRER-031`, HR-Q7) | The bank that the charge names | The whole charge, between two banks; 0 for the cardholder |
| 3 | **What "routed" asks of a `LATE_ANSWER`** (6, 17) | Nothing: the record names no merchant, so no bank | It needs the bank in its bytes | 0 |
| 4 | **Code 1 in VQ9** (`ACQUIRER-058`): the text knew one code of approval | Codes 1, 6 and 12, and requests that 20 puts out of reach are left out | Code 1 alone; the network's approvals would go unchecked | 0 |
| 5 | **A request through the wrong bank under 20** | Uses no points: the entry test is made of a request that is routed (BQ6) | Uses points as a request by the right bank | 0. Such a request can never be approved |
| 6 | **Old lines that 19 makes false** | A clause for 19 in the old line (31 lines of the rules leaf), not an end at 18 with a counterpart. `PAY-008` and `OFFER-008` (`slot_count`) end at 18, and `ACQUIRER-007` takes over | Every one ends at 18 | 0. Fewer lines to read beside each other |
| 7 | **`ACQUIRER-015` and `-022`** of the text say what 17 and 9 say already, and are false above 19 | Dropped; the numbers stay unused | Kept with a bound | 0 |
| 8 | **What the world set `acquirers` has of versions 10 to 18** | Nothing: its stream is that of `refunds` with bank numbers | Some of each | 0. `joined_acquirers.py` draws the mixtures |
| 9 | **Kinds in `hostile-acquirers`** | Those with a target in that set: 1 to 53, 62, 64 to 94, 178 to 187, named one by one | Every kind, which `mutate` refuses (B-119) | 0 |
| 10 | **Place of the line `acquirers` in a manifest** | Directly after `opening_edge_permille`. 195 lines at 19, 206 at 20, 208 at 21 | After `refund_days_max`, as in the text; there 10 has its lines | 0 |
| 11 | **Streams of 20 and 21** | `limited` and `resolved` get three banks, and every record comes from the right one. So do all examples of 20 and 21, but BQ6 and BQ7 | Wrong banks there too | 0 |
| 12 | **The known bytes of N22** (`NUMBER-026`) | Bank 3, that of merchant 77, in bytes 100 and 101, with new CRCs: with 0 there the request is not approved, as the page says it is | Bytes as they were, and another outcome | 0 |
| 13 | **What 19 is compared with** | 18 (the text: 9), and 20 with 19 | | 0 |

**Carried as the text has it, not decided again:** its forks 1 to 8 (`out/acquirers/text/FOR-INSPECTOR.md`).

## For the owner and his specialist

1. **Who bears what stays with the cardholder?** A purchase of 600 dollars is disputed and refunded, and the dispute is won while the refund stands. Then the merchant takes the refund back. The cardholder keeps the 600. Taken: the merchant's bank has its money again, and the issuer has paid twice for nothing until chargebacks (23) exist. The other answer: the merchant's bank gets nothing back, since the cardholder was right. One line of settlement.
2. **A charge whose approval only the network has** is owed to no bank by name, though the charge itself names the shop. That is fork 6 of the text, and versions 6 and 17 make the case more frequent: a lost record while the issuer is silent is enough.
3. The forks 2, 3 and 4 of the text (who is owed a charge by another shop; a charge and a refund through the wrong bank) were marked there for a specialist and still wait.

## What was joined, and the conflicts

`start.sh` left 194 conflicts in 15 files. They were settled by scripts (`steps/work/19/`, run by `mk19.sh`), each of which stops when a text it replaces is not there exactly once:

| Kind | How |
|---|---|
| Lists of versions, of kinds and of sections; counts | The line's list with 19 in it (`lists19.py`, 443 lines; the counts one by one) |
| Bounds "is 9 or higher", "9 and 19" | The line's bound; 19 gets a clause or a counterpart (row 6) |
| Comparisons with version 9 | With 18 |
| Sections of the text in the engine, world and proof documents | Put in whole as engine §23, world §27, proof §29, on their new base |
| Bytes | PARTY is the last kind of slot, from `PARTIES` on, behind OFFER_STATEMENT. APPROVAL `40..42`, REFUND byte 2 and record bytes 100 and 101 were free |
| Two texts about one sentence | The line's sentence, with what the text adds; no case was left where the two disagree on a rule but those above |

## What the fresh reader should look at first

1. **`ACQUIRER-061` to `-063`**, the rules that are new here: a take-back (14) books both banks back. BQ2, BQ3.
2. **The 31 clauses for 19 in old lines** (Annex 1). Is a line missing that says "zero bytes", "routed" or "the same table" of a record or slot with a bank?
3. **`STANDIN-138`, `-157`, `PAYOUT-076`**, what each version allows in bytes that a lower one wants zero.
4. **20 stands on 19**: `ENTRY-001` to `-005`, `-039`, `-041`, `-054`, `WORLD-1671` to `-1683`, `PROOF-2416` to `-2427`.
5. **`ACQUIRER-053`**: nothing is owed to the unassigned bank in a well-formed stream. With a silent issuer a record can be lost; the line asks for the record before the charge and so leaves that out.

## Settled as the brief or STATE asked

- `SETTLE-051` to `-055`, `STMT-033`, `-034`: they say which bank a request comes from, from 19 on.
- `WORLD-007`, `-100` and `TICK-031` have the line's repairs, and not the text's.
- `SWITCH-032` and `mid-year-rule-design.md` §12 have the words of `5306eee0`.
- Rows that said `R` = 19 is refused say 22 or 0 now (S119 of `stand-in-complete`, `entry-limits`, `card-numbers`, `account-openings`). S119 was missed at first; `joined_check.py examples` found it.
- No year changes into 19, since `slot_count` differs.

## Examples and wrong readings

- RQ1 to RQ45 give their values on the two models of the text (1,091) and on both joined models (1,093, with the two rows of RQ37 at the bound of the table, which the folder's models cannot judge).
- **BQ1 to BQ8** in `versions-together-examples.md`, which has 106 examples now. I worked them from the lines before the models ran; both models gave every value at the first run. The one correction was of slot numbers (PARTY 187 to 194, and not 193 to 200: I had taken the page's number of places wrongly).
- Nine new wrong readings in model A (138 to 146) and four in model B.
- `joined_acquirers.py` is new: it draws wrong banks, take-backs, disputes, silent issuers, offers and late openings together at 19, 20 and 21, and judges the positions from the records alone. `below` compares 18 with 19 where every bank is right.
- Vectors: `acquirers` is new (100), `entry-limits` and `card-numbers` are written again for the bank.

## Errors found

| Entry | Seed or place | Status |
|---|---|---|
| B-106 two claims, one money | `dense.py 50000 600`; rerun with 200 | corrected in `7d935085` |
| B-107 too much left without a refund | as B-106 | same |
| B-108 one number for two claims | as B-106 | same |
| B-109 a claim later on the day of a refund | 81636 | same |
| B-110 model A, bound of a day | 40075, version 15 | same |
| B-111 model B, a refund that is gone | 210325, version 15, fee 3,000 | same |
| B-112 V2, V3, V4, VC9 and a fee charged again | 405207, version 21 | same |
| B-113 the check `without` | 202480 | same |
| B-114 a verdict and a refund of one day (CD20) | 110000 to 112999; 110034 | open |
| B-115 a claim before the credit (PB20) | 222546 | open |
| B-116 a fee charged again on an old statement | none, `f1c.py` | open |
| B-117 record kind 18 in two lists | none, `edda259c` | corrected here |
| B-118 `WORLD-1220`, "14 or higher" | none | corrected here |
| B-119 three hostile sets with kinds without a target | none | open |
| B-120 §26.1 missing in the lists of settings | none | corrected here |
| B-121 version 18 missing in two rows of proof §13 | none | corrected here |
| B-122 `WORLD-1773` against `-1772` | none | corrected here |
| B-123 model B, an offer, a refunded purchase new again after a second close in one step | 12834 of `joined_acquirers.py`; `joined_rate.py runs 1 3208 16`, 18, 21 at `7d935085` | corrected here |

**Seeds of call 42, run again** at `6a00c67e` and `7d935085`: 81636, 40075, 210325, 405207 fail at the first and pass at the second; 222546 is "wrong" at the first and counted as PB19 or PB20 at the second (257 cents); 202480 passes at both, since the faulty check was never committed. `dense.py` with 200 seeds from 50000 and from 110000: 71 and 83 runs wrong at the first, 1 and 1 at the second (50189, 110034).

**Left out of BREAKS.md:** PB19 and RO9, known before call 42; findings 1 to 3 of the reader of 16 and 18, which are in that page; CD19, an error of a model that was never committed. `entry-limits-examples.md` had one refused row twice (`R` = 25); the second says 22 now.

**How the format was kept:** a `fixed` entry needs a Rust test as its guard. There is none for texts, so the corrected ones are `mitigated`, with the commit in brackets.

## Numbers moved

ACQUIRER 1 to 60 stay, 15 and 22 unused, 61 to 63 new (next free 64). The rest as in `ID-PLAN.md`; `PROOF-2361` is new (BQ1 to BQ8). Kinds 178 to 187; engine §23, world §27, proof §29. 6,221 lines before, 6,402 after: 181 new, each with one `shall`, no duplicate, none lost. 21 rules versions, 202 mutation kinds.
