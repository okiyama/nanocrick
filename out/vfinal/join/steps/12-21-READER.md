**Step 12 (tokens) holds; its vectors file does not. Step 17 (stand-in completed) holds, with one sentence to correct. Step 20 (entry limits) holds in its rules, with two proof lines to correct before version 20 is built. Step 21 (card numbers) does not hold as written: five older lines, still open at 21, say something else than the new ones, and tokens design §5.3 contradicts card-numbers design §5.3.** All of it can be repaired by changing words. No finding changes an amount in an example.

# Fresh reading of steps 12, 17, 20 and 21

Read at commit `19c16cfe` of `cc/line`, in a clone of my own: the four step pages, the differences of the requirement lines, and the design sections they name. Nothing in a repository was changed, and no Rust was run.

**Words.** A *leg* is one authorization message. A request is *claimed* when it carries no proof (typed number, card on file), *proven* when its keyed value was right. It is *late* when the issuer answers after the timer; then the network answers in its place (*stand-in*). A *block* is a run of days of stand-in. A *late yes* is the issuer's approval that arrives afterwards. `network_next` is the request number the network expects next on an account. A claimed request numbered `network_next + 16` or more is *out of reach* and is dropped.

**How I know** is given with each finding: *read*, *by hand* or *by script*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Line numbers are those of `19c16cfe`.

| Step | Verdict | Reason |
|---|---|---|
| 12 | holds | No two rules lines disagree at version 12. `tokens/vectors.json` was made without version 7 and is stale (finding 7) |
| 17 | holds, one sentence to correct | Mark, late answer and block limits agree in rules, engine and invariants. "Who is bound" leaves out the join's own line `STANDIN-179` (finding 9) |
| 20 | holds in the rules, two proof lines to correct | `ENTRY-029` to `-031` and `LIFE-074` to `-094` give one sum. `PROOF-1349` contradicts `ENTRY-051` (finding 5); `PROOF-1454` misses 20 and 21 (finding 6) |
| 21 | does not hold as written | Findings 1 to 4 |

## To settle before building

| Before building | Findings |
|---|---|
| version 12 | 7 (its vectors file), 10 |
| version 17 | 7, 9 |
| version 20 | 5, 6, 7, and open question 20-6 (no case has parts or reversals) |
| version 21 | 1, 2, 3, 4, 7, 11 |

Findings 8, 12 and 13 can wait. The owner should also see open question 20-2, because it is about money.

## Findings, by weight

### 1. `RULES-ENTRY-003` is false at version 21

- **Place:** `rules/entry-limits-specs.md:32`, "`R` is 20 or higher".
- **What is wrong:** it says the card year dead-letters exactly the records that it dead-letters at 17. At 21, `NUMBER-007` dead-letters an `ACCOUNT_OPEN` whose `secondary_value` is 0; at 17 that record is accepted. `NUMBER-010` does the same with a `CREDENTIAL` whose number has the wrong class or issuer. The paragraph "The resolved record" in the version 21 file speaks of legs, so it does not cover these two kinds. `ENTRY-003` is not in the table "Lines that end at version 20".
- **How I know:** read.
- **Smallest change:** "is 20", and a row in that table: `ENTRY-003` → `NUMBER-003`, `NUMBER-004`.

### 2. Late answers: `WORLD-1436` and `WORLD-1442` against `WORLD-1786`

- **Place:** `world/world-specs.md:1095`, `:1101` and `:1239`. The join added 21 to the lists of the first two.
- **What is wrong:** `WORLD-1436` plans a late answer for every late request whose issuer answers. `WORLD-1786` writes none for a request that finds no account. So the sum in `WORLD-1442` (written + beyond range + lost = late requests with an answer time) is false as soon as one such request is late. Neither line is among the exceptions in the version 21 table.
- **How I know:** read.
- **Smallest change:** in both lines, "late request" → "late request that, at version 21, finds its account".

### 3. Two more generator lines that version 21 contradicts

- **`WORLD-885`** (`world/world-specs.md:944`, 21 in its list): `requests_forged` is the number of forged requests written. **`WORLD-1793`** (`:1249`) leaves out those that find no account. Two figures for one manifest line.
- **`WORLD-1680`** (`:1164`, "20 or higher"): a stolen attempt has `secondary_value` 0 on both legs. **`WORLD-1784`** (`:1237`): both legs carry the class 0 number. The set `resolved` has no thieves, so it does not show this, but any stream of 21 with `stolen_permille` above 0 does.
- **How I know:** read. `WORLD-999` looked like a third case, but the table of version 21 names it as an exception.
- **Smallest change:** two rows in that table: `WORLD-885`, for what the two counts take → `WORLD-1793`; `WORLD-1680` → `WORLD-1784`.

### 4. Tokens design §5.3 and card-numbers design §5.3 do not say one thing

- **Place:** `rules/tokens-design.md:195` to `:201`; `rules/card-numbers-design.md:140` and `:150`.
- **What is wrong:** the join corrected the sentence about device wallet tokens only. The table under it still says, without a version, that a claim with a virtual card "never issued, or ended" gets 9 in time and 7 late, and that a file or checkout token never issued gets 9. At 21 a number never issued gets no answer. The column joins two cases that differ there. So the reader is not told that at 21 a late 7 also shows that the card exists. Line `:191` has the same fault: a number never issued no longer uses a place under the request limit.
- **How I know:** read, and hand case d.
- **Smallest change:** head the column "Never issued (to version 20), or ended", and add one sentence: from 21 on a number never issued gets no answer, whatever its class, and costs the account nothing.

### 5. `PROOF-1349` calls a used byte reserved at version 20

- **Place:** `proof/proof-specs.md:1345`; also `proof/proof-design.md:1067`.
- **What is wrong:** the checker shall report V13 when AUTH byte 39 is not 0 in an image judged by any version above 5. At 20 and 21 byte 39 is `entry_points`. `ENTRY-051` and `PROOF-2427` release it. By the letter, every image with points used is reported as broken. The line is older than the join, but the step that brought in 20 left it open.
- **How I know:** read. No line names `PROOF-1349` as ended.
- **Smallest change:** "judged by rules version 6 to 19".

### 6. `PROOF-1454` was not extended to 20 and 21

- **Place:** `proof/proof-specs.md:1450`.
- **What is wrong:** the refusal of `approvals_per_account` above 2,047 is stated for `--rules-version` 7, 8, 9, 10, 12 and 17. The oracle's line `PROOF-1484` lists 20 and 21 as well. So the command may start what the oracle refuses. The header sentence of version 20 carries only lines that say "or higher".
- **How I know:** read; a search found no counterpart.
- **Smallest change:** add 20 and 21.

### 7. All five vectors files of versions 10 to 21 are from before the join, not only those of 20 and 21

- **What is wrong:** from version 7 on, a slot of a cleared approval has bit 3 of `legs` set and `parts` filled. These files hold slots with bit 1 and not bit 3. From version 10 on, a leg with `entry_mode` 0 is a dead letter; the file of 17 has such legs in every stream.

| File under `gym/card-year/third-model/` | Streams with slots that are wrong on the line | Does the file say so? |
|---|---|---|
| `front-of-path/vectors.json` (10) | 8 of 40 | only that it has no part, reversal, rate or refund |
| `tokens/vectors.json` (12) | 7 of 40 | no |
| `stand-in-complete/vectors.json` (17) | 73 of 100 by the slots, all 100 by `entry_mode` 0 | no |
| `entry-limits/vectors.json` (20) | 70 of 100 | yes |
| `card-numbers/vectors.json` (21) | 18 of 40 | yes |

- **How I know:** by script, a count over the slots and legs in the files. The models beside the files agree with them (0 differences), because the models have the same gap. That agreement proves nothing about the line.
- **Smallest change:** a sentence in the `about` text of the files of 12 and 17, and a clearer one in that of 10. No lane may use the five as expected values before they are made again. The places that ask for them are listed under "Stale artefacts".

### 8. "A cardholder is served whatever others try": the reason does not fit

- **Place:** `proof/proof-design.md:4075`, a row written by the join.
- **What is wrong:** it says False, because sixteen requests in a row without an account put "his next one" out of reach. But a dead letter moves nothing on the account (`rules/card-numbers-design.md:148`). What makes the gap is that the *cardholder's own* requests took numbers of the stream. A stranger's tries do it only if the stream gives them the cardholder's request numbers.
- **How I know:** read, and hand case c.
- **Smallest change:** claim "A cardholder is served after any number of failed requests of his own"; keep False and the reason.

### 9. `STANDIN-179` binds the wrong program

- **Place:** `rules/stand-in-complete-specs.md:5`. `STANDIN-158` to `-178` bind the checker; the join added invariant `-179` (VP2 with response 12) and left the range. By the letter it binds pipeline and oracle.
- **How I know:** read. **Smallest change:** "to `STANDIN-179`".

### 10. 57 compiled Python files are tracked

- **Place:** `gym/card-year/third-model/*/__pycache__/*.pyc`, brought in by the merges of steps 12 and 17.
- **How I know:** by script (`git ls-files`). **Smallest change:** remove them and ignore `__pycache__`.

### 11. `TOKEN-019` and `TOKEN-080` cite lines that end at 20

- **Place:** `rules/tokens-specs.md:53` and `:42`. `TOKEN-019` accepts a `CREDENTIAL` that "none of `TOKEN-013` to `-018`" rejects. At 21 `TOKEN-013` has ended and `NUMBER-010` rejects more. `TOKEN-080` leans on `TOKEN-009`, replaced by `NUMBER-023`.
- **How I know:** read. The table shows what is meant, so this is a matter of the letter.
- **Smallest change:** one sentence over the table in `card-numbers-specs.md`: a line that cites one of these means its counterpart at 21.

### 12. Two sentences of the proof design stop at version 20

- **Place:** `proof/proof-design.md:110` ("only version 20 the ten of the entry limits") and `:163` ("which it knows for version 20"). Version 21 has them too.
- **How I know:** read. **Smallest change:** "20 and 21" in both.

### 13. "With fifteen lost nobody notices anything" needs a condition

- **Place:** `rules/entry-limits-design.md:101`. True when the window starts at `network_next`. When requests were answered since the last step, the later request lies beyond the sixteen places of the log and gets no answer until the next step, with fewer than fifteen lost. Not made by the join.
- **How I know:** by hand. **Smallest change:** "at the start of a window".

## Open questions, reading taken

"Agree" means: it is the reading that changes least, and I would keep it.

| No. | Reading taken | Price, with a small case | Judgement |
|---|---|---|---|
| 17-1 | The network's own 9 does not mark the block | None for the cardholder. An outage lasts until a request really reaches the issuer | Agree. The issuer was not asked |
| 17-2 | Virtual card, late issuer: 7, no late yes | A cardholder with a fresh single-use number and enough credit is declined because his issuer is slow. No money is lost | Agree. A specialist may expect stand-in here, but the network lacks the lock and the amount left |
| 17-3 | A late answer names no number | Someone who reads the record alone cannot tell which number got the yes; the request says it | Agree |
| 17-4 | The advice names no number | The issuer learns of a late refusal but not of which token. A 9 in time is never reported to it at all | Agree. A specialist would expect the token in the report; worth a note |
| 17-5 | Late answers also for refused requests or bad tokens | A few records that no real issuer sends; they change nothing | Agree, though 21-8 decides a like case the other way |
| 20-1 | A refusal by the limits (11), in time, marks the block | A thief's typed purchase over the ceiling ends the block at midnight, and the next starts at the first day's sum. Any claimed purchase in time does the same, so he gains nothing new | Agree |
| 20-2 | A late yes uses no points and meets no ceiling | With a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle of 31 days: 31 days at 500 dollars, and the points beside it | Least change, yes. **A specialist would more likely expect** that late approvals count towards the points once the issuer knows of them. The author chose that the limits do not bind a late request (`decisions/entry-limits.md`, element 3). Whether the issuer's later yes should then use points was not put there. An owner should decide |
| 20-3 | A late request out of reach is dropped, without a trace | The shop waits and hears nothing; nobody can count it afterwards | Rule: agree. **I would add a count** for the operator |
| 20-4 | Manifest: the lines of 20 before those of 17 | None. Only the order of lines | Agree |
| 20-5 | Kinds 188 and 189 skip reversed or split requests | A few test targets less | Agree |
| 20-6 | W01 to W11 stay outside the suite | A program that gives a virtual card too much back after a reversal passes every case. The card can then be spent twice | **Other way.** Make them cases before 20 is built: `ENTRY-029` and `-030` were changed for just this |
| 21-1 | Dead letters count towards the sixteen | Sixteen failed tries of his own, and a cardholder who only types his number hears nothing until he uses a proof (case c) | Agree; the network cannot see them. A specialist would expect "invalid number" and no gap |
| 21-2 | A well-formed stream may hold such a gap | A generated stream can hold a request without an answer; a test that expects one answer for each request fails | Agree |
| 21-3 | Kind 18 on a claimed request stays | None; the case shows silence | Agree |
| 21-4 | The twin is of version 20 | None. A twin of 12 would switch off entry limits and stand-in for every resolved request | Agree; the other reading is wrong |
| 21-5 | Kinds 65 to 94, 164 to 173, 188 to 193 edit the resolved leg | If the reading is wrong for a kind, a test expects the wrong result. No model has played it | Agree, but an author must confirm (see below) |
| 21-6 | Manifest: the lines of 21 before those of 20 | None | Agree |
| 21-7 | `resolved` has no entry limits and no thieves | A fault that appears only when both meet, such as points taken for a number without an account, is seen by the cases alone | Agree for now; a second set later |
| 21-8 | No late answer and no advice without an account | None | Agree, but the older lines must say so (finding 2) |

## The joining agent's own acts

| Act | Judgement |
|---|---|
| `WORLD-1805` added without source or check | **Needed**: without it 46 kinds have no meaning at 21. It is new meaning. An author should confirm it, and a model should play each kind once before a test relies on it |
| `number_use_permille` of `limited` 900 → 700 | Test data only, but it changes what the set shows. Needed, since three rows of its floor were empty. The oracle must confirm the floor: it was counted without late answers |
| `early_number_permille` of `resolved` 300 → 500 | The same. Needed because the draws moved |
| `PROOF-1644` limited | Needed and harmless: versions 10 and 12 give V13 forms of their own (`PROOF-1722`, `-1847`) |
| Manifest order: 21, 20, 17, then 7 to 12 | Harmless. Reader and writer lines agree with each other |

## Hand cases

Amounts in cents. "Account" means one open account with enough credit unless said otherwise.

### a. Step 17: bad token in time; virtual card with a late issuer

A block is open on its first day and has no mark (`standin_block` 1).

| No. | Event | Answer | State after | Lines |
|---|---|---|---|---|
| 1 | Purchase with an ended wallet token, in time | 9 | block stays 1, no mark | `TOKEN-033`, `STANDIN-125` |
| 2 | Purchase with a virtual card, late, 5,000 | 7 | log entry 7, no hold; block stays 1 | `TOKEN-040`, `STANDIN-123` |
| 3 | The issuer's late yes to no. 2 | none | nothing changes: the entry is 7, not 6 | `STANDIN-127` |
| 4 | Purchase with the plain card, in time | the issuer's | block becomes 5: marked | `STANDIN-124`, `ENGINE-OPS-355` |

The text gives one result for each row. If row 1 marked the block, it would end at the next midnight although the issuer had not been heard.

### b. Step 20: late yes, points and reach

The ceiling for typed numbers is 10,000, and all points of the cycle are used. `network_next` is 5, and the window starts at 5.

| No. | Event | Answer | State after | Lines |
|---|---|---|---|---|
| 1 | Request 5, typed, in time, 40,000 | 11 | points unchanged | `ENTRY-013` |
| 2 | Request 6, typed, late, 40,000, within the stand-in limits | 6 (approved) | stand-in sum + 40,000; points unchanged; `network_next` 7 | `ENTRY-015`, `ENTRY-013`, `STANDIN-121`, `-122` |
| 3 | The issuer's late yes to request 6 | none | entry 6 becomes 12, `holds_window` + 40,000; points unchanged | `STANDIN-130`, `-131` |
| 4 | Request 23, typed, late (7 + 16) | none | no byte changes with the decision leg, no egress, no dead letter; no block opens. The record leg is kept, and the step declines it with 15 | `ENTRY-058` |
| 5 | A late yes to request 23 | none | nothing changes (its place is beyond the log) | `STANDIN-127` |

Rows 1 and 2 show the price of 20-2: the same purchase is refused when the issuer is quick and approved when it is slow.

### c. Step 21: sixteen dead letters in a row

An honest cardholder types his number. Requests 1 to 4 were answered; after the step `network_next` and the start of the window are both 5.

| No. | Event | Answer | State after | Lines |
|---|---|---|---|---|
| 1 | Requests 5 to 20: the number is not bound yet, or the value was damaged | none (dead letters) | `network_next` stays 5 | `NUMBER-022`, `NUMBER-050`, `FRONT-030` |
| 2 | Request 21, typed, good number | **none** | 21 ≥ 5 + 16: dropped, no dead letter | `ENTRY-058` |
| 3 | Request 22, typed | none | the same, and so for every typed one after it | `ENTRY-058` |
| 4 | Request 23, with the chip | none | proven, so applied; its place in the window is 18, beyond the log; `network_next` 24 | `ENTRY-059`, `ENTRY-023` |
| 5 | More requests before the next step | none | beyond the log | `AUTH-010`, `ENTRY-023` |
| 6 | The next TICK that takes effect | | the window starts at 24. The approvals of requests 21 to 23 whose record leg arrived are declined with code 15 | `SETTLE-014`, `-021` |
| 7 | Request 24, typed | as usual | | `ENTRY-059` |

**What he sees next:** nothing at the shop, again and again, until he uses the chip or another proof. Even that purchase gets no answer. After the next step all is as before. An account that never gives a proof stays silent for the rest of the run. With fifteen dead letters (5 to 19), request 20 is 20 ≤ 5 + 15 and is answered.

### d. Steps 12 and 21: what a claim tells a sender without the key

| He claims with | Version 12 to 20 | Version 21 | Lines |
|---|---|---|---|
| a wallet token never issued | 9 | no answer | `TOKEN-033`; `NUMBER-022` |
| a wallet token that was issued | 9 | 9 | `TOKEN-033`, `NUMBER-023` |
| a virtual card never issued, in time | 9 | no answer | `TOKEN-034`; `NUMBER-022` |
| a virtual card ended, in time | 9 | 9 | `TOKEN-034` |
| a virtual card that is good, in time | 1, or 10 | 1, or 10 | tokens design §5.3 |
| a virtual card never issued, late | 7 | no answer | `TOKEN-040`; `NUMBER-022` |
| a virtual card issued, good or ended, late | 7 | 7 | `TOKEN-040` |

**Answer:** up to version 20 he cannot learn that a wallet token exists; for a virtual card in time, a 1 or a 10 tells him that it is good. At 21 he learns of both that they exist, at any hour, by whether an answer comes. A wrong guess costs nothing and is counted nowhere on an account. He still cannot use the wallet token. The two texts do not yet say one thing (finding 4).

## Stale artefacts

Places that still ask for, or state, results from before the join:

- **The vectors as expected values:** `PROOF-1835` (`proof/proof-specs.md:1797`) and `proof/proof-design.md:3358` for 12; `PROOF-2415` (`:1916`) and `proof-design.md:3741` for 20; `PROOF-2482` (`:1979`) and `proof-design.md:3954`, the fixture `numbers-aimed`, for 21; `PROOF-2497` (`:1997`) for 21. No proof line asks for the file of 17.
- **The checks beside them:** `tokens_check.py`, `complete_check.py`, `entry_check.py`, `numbers_check.py` and `front_check.py` with `vectors`. They pass, and that shows only that file and model agree.
- **`limited`, `world/world-design.md:2499`:** 4,203 records, 1,656 requests, 218 with code 11. The text says that they were counted without late answers.
- **`limited`, `world/world-design.md:2566`:** 433 targets of which 14, and 1,656 of which 909. Here nothing says so.
- **`resolved`, `world/world-design.md:2617`:** 3,909 records, 1,497 requests, and the counts after them. The text says so.
- The figures of `credentialed` (`:2209`) and `standin-days` (`:2356`) were counted again in steps 12 and 17. I found nothing against them.

## Checks repeated

In my clone, one at a time. All ended with exit code 0.

| Directory | Run | Result |
|---|---|---|
| `tokens` | `lines`, `facts`, `planted`; `examples`, `vectors` | 4,584 lines, 192 of version 12; 599 numbers, each change noticed; 40 of 40; 0 differences |
| `stand-in-complete` | the same | 232 lines; 152 numbers; 55 of 55; 0 differences |
| `entry-limits` | the same, `mutants`, `entry_waiting.py` | 168 lines; 965 numbers; 46 of 46; 0 differences; 70 misreadings; W01 to W11: 149 values, 0 differ |
| `card-numbers` | `lines`, `facts`, `planted`; `examples`, `vectors`, `bits` | 179 lines; 140 numbers; 23 of 23; 0 differences; 768 bits |
| `front-of-path`, `stand-in`, `year-change` | document checks; `examples` of the first two | lines ok; 35 of 35; 72 of 72 |
| `refunds`, `approval-parts`, `interest` | the prose checks | nothing wrong reported |

None of these checks found findings 1 to 6. They test numbers, names and version bounds, not whether two lines agree.

## Not verified

- No Rust was built or run, so nothing is said about code.
- The checkers in the notes folder (`joined_check.py`, `checks/old_lines_*.py`) and the world models (`*_world.py`) were not run. The counts of the named sets are taken from the pages.
- `WORLD-1805` was not played for any kind.
- No corrected vectors were made. My counts in finding 7 are lower limits: they look for two signs only.
- I read the engine and proof lines of 12 to 21 mostly from the differences. Older open lines were searched by field name and version, not read one by one. There may be more of the kind of findings 1 to 5.
- The worked examples were run by the checkers and not read in full.
- What a payments specialist would expect is my judgement. I looked up no outside source.
