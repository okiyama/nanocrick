**Step 8 (interest) holds. Step 9 (merchant refunds) holds in its rules on money, but two older or shared requirement lines must be corrected before version 9 is built (findings 1 and 2). Step 10 (front of the path) holds.** No finding changes an amount in any example.

# Fresh reading of steps 8, 9 and 10

Read at commit `861e6f14`, in a clone of my own, from the three step pages, the differences of the requirement lines, and the design sections the task names. Nothing in a repository was changed and no Rust was run.

**Words.** *Version 6*, stand-in: the network approves a purchase when the issuer answers too late, and reports it afterwards by an *advice*. *Version 7*: a purchase can be cleared (charged) in parts or taken back by a *reversal*. *Version 8*: interest. *Version 9*: merchant refunds. *Version 10*: each authorization message (a *leg*) says how the card was presented, with a keyed value that is checked. *Ingress*: the stream of input records. *VI5*: the checker's rule that recounts the interest sum from the ingress. *Floor*: the situations that a named set of test settings must contain. Amounts are in cents. Line ids are given without the prefix `NC-GYM-CARD-`.

**How I know** is given with each finding: *read*, *by hand* or *by script*.

| Step | Verdict | Reason |
|---|---|---|
| 8 | holds | No two lines disagree at version 8. Hand cases a1 and a2 come out from the text alone. Finding 3 is one sentence |
| 9 | holds, with two lines to correct | `REFUND-086` and `-095` give the same result by the rule, by a recount and in the model (b1 to b3). `WIRE-017` is false from version 9 on, and `STANDIN-019` gives a wrong range |
| 10 | holds | Refund and reversal legs cannot fail the keyed check, and no line of versions 7 to 9 assumes that a refused leg reached the account |

## To settle before building

| Before building | Finding |
|---|---|
| version 8 | 3 |
| version 9 | 1, 2; and 4, before its checker tests are written |
| version 10 | none has to be; 5 and 6 are sentences |

## Findings, by weight

### 1. `RULES-WIRE-017` is false from version 9 on

- **Place:** the rules line `RULES-WIRE-017`, marked `[x]`, with no upper version.
- **What is wrong:** it says that two streams which differ only in the timestamp of one accepted data record give equal slots, except for `APPROVAL.request_s` and `APPROVAL.clearing_s`. From version 9 on, an accepted `REFUND` stores its timestamp in `REFUND.refund_s` (`REFUND-025`). So the two lines disagree for every accepted refund whose second changes.
- **How I know:** read. `refund_s` is the only field ending in `_s`, besides those two and `settled_s`, that the rules texts name.
- **Smallest change:** add `REFUND.refund_s` (`u32` at byte 12) to the exceptions. If an `[x]` line may not be touched, bound it to version 8 and add a new line for 9 and up.

### 2. `RULES-STANDIN-019` counts the refund slots as approvals

- **Place:** the rules line `RULES-STANDIN-019`, "6 or higher".
- **What is wrong:** it gives the approval slots as `1 + 2A + A × C ..= slot_count − 1`. From version 9 on, that range also holds the REFUND slots. `WIRE-072`, `WIRE-078` and `LIFE-048` were given the right upper end; this line was not.
- **Effect:** none on results. An advice addressed to a refund slot is still a dead letter with reason 11, through `STANDIN-021` and `-022`. But a builder who takes the range from this line has a wrong range.
- **How I know:** read.
- **Smallest change:** the same upper end as in `WIRE-072`.

### 3. Engine design §12.3: the reader of an opening's rate does not say how it knows the version

- **Place:** `engine-design.md` line 1177, `reserved_is_zero()` of `AccountOpenPayload`; also line 624.
- **What is wrong:** from version 8 on the function skips the two rate bytes and `card.edge` judges them. Today it takes no argument (`src/ops/edge.rs:48`, `src/world/check.rs:503`). At version 7 and lower `WIRE-076` still wants those bytes to be 0. A builder who only shortens the range would accept a rate at version 7.
- **How I know:** read. The offsets themselves are right.
- **Smallest change:** one sentence: the function takes the version, or `card.edge` and `world::check` also require a rate of 0 at version 7 and lower.

### 4. `PROOF-1649` narrowed to "no ingress" is right, but leaves a gap

- **Place:** the line `PROOF-1649`; `proof-design.md` line 2980 (§19.5), "The invariants notice every wrong due test: False, shown by the test of §19.4".
- **Why the narrowing is right:** with the ingress, VI5 recounts the sum, and a wrong split of a refund into new and old changes that sum. The old wording would have required silence where the checker should speak.
- **What is wrong:** the row in §19.5 is now shown only for a checker without the ingress and does not say so. And no line requires that the checker with the ingress reports anything for these programs. A VI5 that ignored refunds would pass this test.
- **How I know:** read. I expect VI5 to notice at least the wrong programs shown by RF2 (every refund counted as old) and RF17 (newest part first). I did not run that.
- **Smallest change:** add "without the ingress" to the row, as line 2783 does for interest. Add one line that names the wrong programs VI5 must report with the ingress.

### 5. The floors do not say which models counted them

- **Place:** `world-design.md` §18.2 (`presented`); `WORLD-782` to `-795` and `PROOF-1614` (`refunds`).
- **What is wrong:** §18.2 states 4,229 records, 1,500 requests, 224 forged, 165 refused and 330 dead letters as facts. They were counted on models that stand on version 6. The floors of `refunds` were counted without interest, although the set has the default interest rates. In the places I read, only the step pages say this.
- **Risk:** low. The floors are requirements on the oracle's result, so a wrong one fails a test and does not pass silently. For `presented`, versions 7 to 9 are set so that nothing of them happens, and the numbers should stay.
- **How I know:** read. The sums agree with each other: 224 − 165 = 59 forged requests that only claim, and 2 × 165 = 330.
- **Smallest change:** one sentence in each of the two sections, removed once the oracle has confirmed the numbers.

### 6. `hostile-presented` leaves nine mutation kinds out of every version 10 stream

- **Place:** `proof-design.md` §20.5.
- **What is wrong:** the set uses the kinds 1 to 64 and 95 to 105. No written promise is weakened: `PROOF-1690`, world §18.6 and proof §20.2 say it openly, and every reason for a dead letter is in 1 to 64. But the kinds 65 to 68, 70, 71 and 80 to 82 would have a target and run on no version 10 stream. The list of things not claimed does not mention it.
- **How I know:** read.
- **Smallest change:** one row in §20.5.

### 7. Small things

- `proof-design.md` line 2133 still says that §11.4 counts over "seven streams"; there are 13 now. Read.
- `front-of-path-design.md` lines 203 to 205 (reversal, interest, refunds) have "—" for an example. Case c below can fill the first and the third.
- `FRONT-004` can be derived from `FRONT-003`, `REFUND-004`, `INTEREST-003`, `LIFE-039` and `STANDIN-009`. It is right, and may stay.

## The judged points

- **The `interest` row in proof §11.4** (both kinds of step required): sound. The first effective TICK of a process is always a full scan (engine §4.1), and later daily steps have clearings outside their windows. The same holds for `refunds` and `presented`. Read, not measured.
- **`REFUND-086`:** holds. With `x` the amount posted in this step, `L` all that was posted in the cycle and `H` what refunds gave back of it, the rule's `min(x, L − H)` equals the recount `x − max(0, H − (L − x))`. It is the same on days before and after a close in one step.
- **`REFUND-095`:** I found nothing that disagrees with it.
- **`FRONT-003`, `FRONT-004`:** hold.
- **Response code 8:** a search of all card-year texts finds it only as "none for the code 8" (`PROOF-1684`), and in `STANDIN-063`, which says that no stream produces 8 to 14. The other hit, `ENGINE-RUN-277`, is record kind 8, the reversal.

## Hand cases

Common to all: rate 3,650, so 1,000 cent-days cost 1 cent; late fees 0; cycle day 1; the range starts on 1 January 2028.

| Statement | Closes | Cut | Due | Days from cut to due, both counted |
|---|---|---|---|---|
| S0 | 1 Jan | 2 Jan | 24 Jan | 23 |
| S1 | 1 Feb | 2 Feb | 24 Feb | 23 |
| S2 | 1 Mar | 2 Mar | 24 Mar | 23 |

"Sum" is `LEDGER.interest_sum` as kept on the statement. Flags: 1 `PAST_DUE`, 2 `NO_GRACE`.

### a1. Interest on a purchase approved in stand-in; the issuer's late answer agrees

`R = 8`, `DAYS = 60`.

| At | Event | What the text says | Lines |
|---|---|---|---|
| 1 Jan 09:30 | request of 20,000, answered too late, within the network's limits | response 6, emitted | `STANDIN-039`, `-047` |
| 1 Jan 12:20 | advice | approval open, 20,000 held | `STANDIN-058` to `-061` |
| 1 Jan 15:15 | cleared, 20,000 | posted, hold released | `LIFE-075` to `-077` |
| 24 Jan, closing the day | nothing paid | 20,000 × 23 = 460,000 | `INTEREST-032` |
| 25 Jan to 1 Feb | 8 days | 20,000 × 8 = 160,000 | `INTEREST-020` |

| Statement | Purchases | Sum | Interest | New balance | Minimum | Flags |
|---|---|---|---|---|---|---|
| S0 | 20,000 | 0 | 0 | 20,000 | 2,500 | 0 |
| S1 | 0 | 620,000 | 620 | 20,620 | 2,500 | 3 |

**Where the text is silent:** no record carries the content of the issuer's late answer. That it "agrees" cannot be seen in the stream; only the advice can. Interest does not depend on it. I see no error in that.

### a2. The same, cleared in two parts, the first before the advice

`R = 8`, `DAYS = 60`.

| At | Event | What the text says | Lines |
|---|---|---|---|
| 1 Jan 12:00 | request of 20,000, answered too late | response 6 | `STANDIN-039` |
| 1 Jan 15:15 | part 0, 12,000, more to come | cleared, flag 1, no hold | `LIFE-080`, `-118` |
| 3 Jan 12:00 | advice | sets its own bit only | `STANDIN-066` |
| 10 Jan 15:15 | final part, 8,000 | flags 5 on the approval | `LIFE-082` |
| 10 to 24 Jan | 15 days | 8,000 × 15 = 120,000 | `INTEREST-021` |
| 24 Jan, closing the day | nothing paid | 12,000 × 23 = 276,000 | `INTEREST-032` |
| 25 Jan to 1 Feb | 8 days | 20,000 × 8 = 160,000 | `INTEREST-020` |

| Statement | Purchases | Sum | Interest | New balance | Minimum | Flags |
|---|---|---|---|---|---|---|
| S0 | 12,000 | 0 | 0 | 12,000 | 2,500 | 0 |
| S1 | 8,000 | 556,000 | 556 | 20,556 | 2,500 | 3 |

### b1. A refund posting before the close that charges interest

`R = 9`, `DAYS = 60`. Purchase of 60,000 cleared on 1 Jan; refund of 20,000 on 30 Jan 10:20; nothing paid. The purchase was posted in an earlier cycle, so the whole refund is old (`REFUND-039`), and it comes after the due test (`REFUND-044`).

| Days | Reckoning | Lines |
|---|---|---|
| test on 24 Jan | 60,000 × 23 = 1,380,000 | `INTEREST-032` |
| 25 to 29 Jan | 60,000 × 5 = 300,000 | `INTEREST-020` |
| 30 Jan to 1 Feb | 40,000 × 3 = 120,000 | `INTEREST-020`, `REFUND-086` |

| Statement | Purchases | Refunds | Sum | Interest | New balance | Minimum | Flags |
|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 20,000 | 1,800,000 | 1,800 | 41,800 | 2,500 | 3 |

### b2. The refund posting after that close

`R = 9`, `DAYS = 91`. The same purchase; refund of 20,000 on 10 Feb 10:20.

| Days | Reckoning | Lines |
|---|---|---|
| to 1 Feb | 1,380,000 + 60,000 × 8 = 1,860,000 | `INTEREST-032`, `-020` |
| 2 to 9 Feb | 61,860 × 8 = 494,880 | `INTEREST-020` |
| 10 Feb to 1 Mar | 41,860 × 21 = 879,060 | `INTEREST-020` |
| test on 24 Feb | 41,860 unpaid; the cycle is charged already, nothing is added | `INTEREST-033` |

| Statement | Purchases | Refunds | Sum | Interest | New balance | Minimum | Flags |
|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 0 | 1,860,000 | 1,860 | 61,860 | 2,500 | 3 |
| S2 | 0 | 20,000 | 1,373,940 | 1,373 | 43,233 | 2,500 | 3 |

Interest charged on S1 is not given back (`REFUND-092`).

### b3. One late step that posts a purchase, credits its refund and crosses a close

This is the example that page 9 says is missing. `R = 9`, `DAYS = 91`. No TICK after 30 Jan 12:00 and before 4 Feb 06:00. Purchase of 60,000 on 1 Jan; purchase of 20,000 cleared on 31 Jan 12:20; its refund of 20,000 on 3 Feb 15:20; nothing paid.

The step on 4 Feb closes 30 Jan to 3 Feb. What is left out of each day is `min(20,000, 20,000 − 20,000) = 0`, also on the two days after the close (`REFUND-086`).

| Days | Reckoning |
|---|---|
| to 1 Feb | 1,380,000 + 60,000 × 8 = 1,860,000 |
| 2 Feb to 1 Mar | 61,860 × 29 = 1,793,940 |

| Statement | Purchases | Refunds | Sum | Interest | New balance | Minimum | Flags |
|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 20,000 | 20,000 | 1,860,000 | 1,860 | 61,860 | 2,500 | 3 |
| S2 | 0 | 0 | 1,793,940 | 1,793 | 63,653 | 2,500 | 0 |

S1 is cut on 4 Feb and due on 24 Mar, so S2 closes before S1 is tested and has flags 0. A program that leaves the 20,000 out although it came back gets 1,800,000 for S1 and 1,752,200 for S2. The example therefore catches the mistake on both sides of the close (by script).

### c. A refused request, then a reversal, a refund and a clearing that name it

`R = 10`. The request is for 5,000 by chip, with a wrong keyed value.

| Event | What the text says | Balance | Lines |
|---|---|---|---|
| both legs of the request | dead letters, reason 11; no slot byte changes | 0 | `FRONT-025`, `-030` |
| the window passes over its number | response 15, `legs` 0 | 0 | `FRONT-047` |
| reversal | accepted; its bit in `legs` and `reversed_amount` are set, nothing is released | 0 | `LIFE-067`, `-068`, `-089` |
| refund of 5,000 | credited in full, marked `NOT_POSTED`, `new_part` 0 | −5,000 | `REFUND-035`, `-039`, `-041` |
| clearing of 5,000 | posted, flag `NO_APPROVAL`; the refund slot stays as it was | 0 | `LIFE-080`, `REFUND-045` |

**The question asked:** no line of versions 7 to 9 assumes that a leg failing the keyed check reached the account.

- `FRONT-005` to `-025` check records of the categories 2 and 3 alone, which are the two legs of a request. A reversal or refund has no keyed value to fail.
- Bytes other than 0 in the place of a presentation make the other legs malformed, with reason 11: `REFUND-015`, `LIFE-047` (reversal), `LIFE-046` (clearing), `STANDIN-017` (advice).
- The lines of versions 7 to 9 speak of *accepted* records.

### How far the cases were checked

- **b1, b2, b3:** by hand, then replayed in `refunds_interest.py` with the values above as the expectation: 64 values, none different. That model has no `PAST_DUE`, so bit 0 of the flags is by hand only.
- **a1, a2:** by hand. The clearings were then replayed in the interest model as ordinary purchases, which has no stand-in: both statements agree. The stand-in half is by hand only.
- **c:** by hand only. No model in the tree has version 10 on version 9.

## Checks repeated

By script, in my clone, Python only.

| Check | Result | Agrees with the pages |
|---|---|---|
| requirement lines at each step | 3,165, 3,373, 3,627, 3,812; none lost, no marker changed | yes |
| `joined_check.py`, versions 1 to 10 | no errors; to be read: 33 lists of versions, 7 sentences | page 10 has 34 lists, one of which it says was wrong; that one was probably corrected, I did not check |
| `standin_docs.py`, `front_docs.py` (`lines`, `facts`, `planted`), `change_docs.py` (`lines`, `facts`) | ok | yes |
| `interest_check.py` `examples`, `vectors` | 69 of 69, 2,391 values; 110 vectors, 0 differences | yes for the examples |
| `refunds_check.py` `examples`, `vectors` | 67 of 67, 2,639 values; 130 vectors, 0 differences | yes for the examples |
| `front_check.py` `examples`, `vectors`, `hash` | 35 of 35, 1,105 values; 40 vectors; 0 differences | yes for the examples |
| `parts_check.py examples` | 47 of 47, 2,927 values, without P24 and B19 | yes |
| `refunds_interest.py` | 12 examples, 208 values, 0 wrong | yes |
| `interest_prose.py`, `parts_prose.py`, `refunds_prose.py` | 441, 693, 392 raised numbers, all noticed | yes |

## Not verified

- Anything in Rust. No `cargo` was run.
- The joined models under `join/model-task/`; I did not look into them.
- The floors, record counts and digests of the named sets, and that `presented` gives the same stream on version 9 as on version 6.
- Which mutation kinds find a target; I only added up the table.
- Whether VI5 reports the wrong programs of finding 4.
- That the tests of proof §11.4 meet both kinds of step.
- Older lines without an upper version: I read those that a filter on field names found, each cut at about 520 characters. The SWITCH lines and `LIFE-040` and up were outside that filter. Changed lines longer than 900 characters were partly cut too.
- Changed design sentences: I read those in the sections the task names. Most of the others, chiefly in the world and proof designs, I know only from the step pages.
- Changed WORLD lines whose only difference is a list of versions: not read one by one.
- `engine-design.md` §13 and most of §14, and `world-design.md` §17: not read in full.
- `MERGE-ORDER.md` and `7-RULING-NEEDED.md`: not opened.
