**Three of the four commits hold with corrections; the stated exception of `215c190d` does not hold as worded. The part of `19f04640` that deals with a payment that comes back to a disputed account is not ready to build. A late fee charged again at the return is counted twice and bears interest from before the return (52 cents in the smallest case, against the cardholder). Two more slips in the same place give wrong money in rare runs. `PAY-219` leaves out a second kind of case and covers one that it should not. With three small changes to the texts and to model A, the eight drawn runs that broke the rule come right. The open wrong with two refunds has a cure that needs no new byte.** No finding changes a value in an existing example.

# Fresh reading of steps 16 and 18, and of the corrections to 11, 14 and 15

Read at commit `215c190d` of `cc/line`, in a clone of my own. The line before the four commits is `442f1bf1`. Nothing in a repository was changed, nothing committed, no Rust run.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund already credited. *Won* means a dispute decided for the cardholder. A cycle is *charged* when interest runs in it, and *free* when it does not. A *cent-day* is one cent owed for one day. At a rate of 3,650 (36.5%), 1,000 cent-days are 1 cent.

**How I know** is given each time: *by hand*, *played* (on both joined models, equal tables), *by script*, *read*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. `PAY-`, `DISP-`, `PAYOUT-`, `OFFER-`, `OPEN-` stand for `NC-GYM-CARD-RULES-…`.

| Commit | Verdict | Reason |
|---|---|---|
| `fdccdfd1`, step 16 | **holds with corrections** | Nothing lost or doubled. Finding 7 (400 cents in a built case) and false sentences about bytes (finding 8) |
| `19f04640`, corrections to 11, 14, 15 | **holds with corrections**; the returned-payment part not ready to build | Every finding of the last reader and every ruling of call 40 is carried out. Findings 1 and 2 are errors in the new lines. The open wrong is real (finding 5) and has a twin (finding 6) |
| `edda259c`, step 18 | **holds with corrections** | One line is not told of the opening day (finding 9). No cents |
| `215c190d`, the stated exception | **does not hold as worded** | `PAY-219` is a value that can be computed, and its own case is right. It is too narrow (finding 4) and too wide (also 4). `PAY-201` is right in the text and wrong in both models (finding 3) |

## To settle before building

| Version | What |
|---|---|
| 15 | Findings 1, 2, 3 (corrections), finding 4 (one line anew; question 1) |
| 14 | Finding 5 (question 2), finding 6 (question 3) |
| 16 | Finding 7 (question 4) |
| 18 | Finding 9 (one clause) |

## Findings, by weight

### 1. A late fee charged again at a return counts twice, and bears interest from before the return (`19f04640`)

- **Place:** `rules/payments-specs.md:191` to `:193` (`PAY-198`, `-207`, `-208`); `gym/card-year/third-model/joined/joined_a.py:1065`; the same in model B.
- **Hurts:** the cardholder.
- **What is wrong:** `y(k)` is the change in interest *and fees*. It is added to every closed day of the cycle and to what was missing on the statement. So the new fee for missing a statement is put on the days before the return, and a second time on the statement itself. `PAY-213`, `payments-design.md` §8.6 and the author's own page say that the fee is owed from the day of the return on.
- **Smallest case**, the page's example PB10 with a rate of 3,650: 30,000 bought on 1 January; 2,000 paid on the 25th; 28,000 claimed on the 26th, won on the 27th; the payment comes back on the 28th, and a fee of 2,000 is charged again.

| | Sum after the return |
|---|---|
| By hand: 2,000 missing on 23 days to the due day, 2,000 on 3 days after it | 46,000 + 6,000 = **52,000** |
| Both models: 4,000 on the same 26 days | **104,000** |

  52 cents too much. Returned after the next cut, on 5 February: 124 cents of interest where 62 are right, and the balance is 4,124 instead of 4,062.
- **Why no check speaks:** PB10 has no rate in its opening row and names no sum on 28 January. The `without` check puts runs with another late fee aside (13 of 200).
- **How I know:** by hand and played; a copy of model A with the change gives the hand values.
- **Smallest correction:** in `PAY-198` take `y(k)` as the change of `J(h, k)` alone. The fee enters the balance by `PAY-209`, on the day of the return. Give PB10 a rate.

### 2. A statement that was cut late: a return charges the next cycle for a test that was never made (`19f04640`)

- **Place:** `rules/payments-specs.md:190` (`PAY-197`); `joined_a.py:295`; the same in model B.
- **Hurts:** the cardholder, and by far more than the payment is worth.
- **What is wrong:** a statement cut late can fall due after the next closing day. Its whole-balance test is then not made in that cycle (`payments-design.md:252` says so for the minimum). `PAY-197` has no such condition. It finds the statement unpaid and sets `NO_GRACE`, so the following cycle begins charged.
- **Case**, rate 3,650: an old claim of 1,000, denied. 100,000 bought on 9 February. No step between noon on 1 March and 4 March, so the statement of 1 March is cut on 3 March and falls due on 24 April. 1,000 paid on 10 March come back on 3 April. The whole 106,405 is paid on 21 April, in time.

| | `grace` after the return | Interest at the next close |
|---|---|---|
| without the 1,000 | 0 | 0 |
| as the line has it | 1 | 106,405 × 19 = 2,021,695 cent-days, **2,021 cents** |

- **How I know:** by hand and played. It is also the cause of two of the eight wrong runs (2924, 3340).
- **Smallest correction:** in `PAY-197`, after "`k > 0`", add "the `due_day` of `statement(a, k − 1)` is not after the `closing_day` of `statement(a, k)`". Add the case as an example.

### 3. Both models judge "the test ended otherwise" by the wrong figure (`215c190d`)

- **Place:** `joined_a.py:1074` and `joined_b.py:1160`. The text of `PAY-201` is right.
- **Hurts:** the issuer.
- **What is wrong:** `PAY-201` asks whether the return changes how the test ended. The models ask whether the missing amount went from 0 to above 0. The rest of a claim won in part can be unpaid, so that the test fails, while nothing of it is charged, so that the missing amount is 0.
- **Case**, rate 3,650 (drawn run 3248, made smaller): two purchases of 30,000 on 1 January; one claimed and won for 15,000, the other refunded; 30,000 more on 3 February; 40,000 paid on the 22nd, back on 2 April; the 30,000 claimed on 12 March; 40,000 paid on 14 March and kept. The return makes the cycle of March a charged one, so the claim has to count as found in a charged cycle. The models leave it set aside.

| Cycle of March | Cent-days | Cents |
|---|---|---|
| Right: 45,930 on 12 days, 5,930 on 19 days | 551,160 + 112,670 = 663,830 | 663 |
| Models: 45,930 on 10 days, 15,930 on 2, 0 on 19 | 459,300 + 31,860 = 491,160 | 491 |

  172 cents too little. In the drawn run itself 557.
- **How I know:** by hand, played, and a copy of model A with the change gives 663.
- **Smallest correction:** in both models compare whether the test failed before and after. Nothing in the text. Add the case: the two models share one misreading and no example shows it.

### 4. `PAY-219`: a second kind of case is not covered, and one is covered that should not be (`215c190d`)

- **Place:** `rules/payments-specs.md:206`, `payments-design.md` §19 item 5.
- **The stated case is right.** 100,000 bought, 60,000 claimed and won, 80,000 paid: 41,240 on 8 days are **329,920 cent-days, 329 cents**. The credit takes 61,860 × 18 = 1,113,480 from a sum of 1,055,800, which leaves 0. By hand and on both models. The value can be computed, and the joined check does judge and count these runs.
- **The second kind (cardholder).** `DISP-092` also drops the *whole* sum when the account was charged before the credit and is not after it. With the sum go the purchases of a free cycle whose due day is still to come. No day is below 0, so `PAY-219` does not speak, and `PAY-213` is broken.

  *Smallest case*, rate 3,650: 30,000 bought on 1 January, 30,000 on the 4th, 10,000 on 3 February; the first claimed on 7 February, won on the 9th. Nothing is paid by 24 February. A payment of 1,000 on 29 February comes back on 1 March.

| Sum on 1 March | Cent-days |
|---|---|
| Without the 1,000: 30,000 × 23 + 10,000 × 16 + 40,000 × 5 | 1,050,000 |
| As it is: 30,000 × 23 + 10,000 × 22 + 40,000 × 5 | 1,110,000 |

  **60 cents more.** The six days are 3 to 8 February. In drawn run 1431 it is 138 cents at the break and 140 at the end. In runs 2724 and 3729 the cycle stays free, and only the stored sum differs.
- **Too wide (cardholder, if built by the text).** A return forms anew only the cycles from the one of the payment's credit on. `PAY-219` speaks of any earlier cycle with a day below 0. The stated case, with 1,000 paid on 5 March and back on the 10th: both models give −38,760, the same as without the payment. `PAY-219` read by the letter asks for −38,431, 329 cents more. The check does not notice, because it accepts "the same as without" first. With two such credits, one in a cycle formed anew and one not, neither line describes what the models do.
- **The check** asks besides for a dispute whose `credited` is above 0. Two of the eight runs (1852 and 3477; 8 and 7 cents) end up under "wrong" for that alone. In 1852 only interest had gone back.
- **The sentence** is also broken: "is applied on which the credit of a dispute had left" has no clear subject.
- **Smallest correction**, one wording for all of it: *For the credit of a dispute given in a cycle that the step forms anew, the compared account has as `interest_sum` the sum formed from the closed days of that cycle, each at least 0, wherever `DISP-092` gave another value.*
- **Tried:** with this wording in the check, and findings 1 to 3 changed in model A, all eight wrong runs come right: **3,000 runs (seeds 1000 to 3999), 0 wrong**, where the commit itself has 8 wrong. Nine runs then go by the value, 1,850 are the same as without the payment.

### 5. The open wrong of `14-15-FIXES.md`, item 2: confirmed (`19f04640`)

- **Place:** `PAYOUT-142`, `-147`, `-150`; `credit-balance-design.md` §17 item 11. **Hurts:** the cardholder.
- **By hand:** 200,000 posted, 50,000 of it claimed, two refunds of 100,000. After both nothing is left, so `refunded` is 50,000, all of it raised by the second. The first is taken back. 100,000 of the purchase stand, the claim is about 50,000 of them, so 50,000 should be credited and 50,000 owed. Both models credit **0** and leave **100,000** owed. If the claim was won between the refunds and the take-back, it is the same. If the *second* refund is taken back, both give the right 50,000.
- **How often:** I drew runs on one purchase with one claim and with refunds taken back. Those with a `debit` are left to finding 6. Of the others, 33 of 527 (one part) and 51 of 688 (several parts) end with a wrong balance. The draw is dense on purpose, so this is no rate of a real year.

**What the cure needs.** The rule must know what `refunded` would be if the refund had never come. For that it needs, for each refund, what was posted to the purchase when the refund was credited.

| Cure | Bytes | Wrong left, purchase in one part | In several parts | Price |
|---|---|---|---|---|
| As it is | none | 33 of 527 | 51 of 688 | 50,000 against the cardholder in the smallest case |
| (a) Count `refunded` again from the refunds that stand, where the purchase has one part | none | 0 | 33 | Two rules side by side; the case of several parts stays wrong |
| **(b) Keep "posted when credited" and count again** | a `u32` in the REFUND slot | **0** | **0** | `PAYOUT-142` and `-148` say something else; `-140`, `-146`, `-147` read the counted value; `-150` goes |

- **Which bytes for (b):** REFUND `32..36`, the place of `raised`. Once the value is counted again, nobody reads `raised`. So it costs **no new byte**. If you want to keep `raised`, `40..44` is free by `ALLOCATION.md`.
- **The rule:** `refunded` without refund `r` is the greatest, over the other refunds that stand, of `disputed` less what was left right after that refund. Their difference, less what already stays of refunds taken back earlier, is the amount that `r` raised.
- **With two claims on one purchase** (b) leaves 7 of 438 (one part) and 7 of 599 (several) wrong. Now it is 31 of 435 and 51 of 598. I did not look for the cause.
- **Beside it:** in the 200 runs of `joined_payouts.py` that I drew, at 15 and at 21, "something stays" counts 0. So those random runs never reached `PAYOUT-143`. Examples CD7 and CD10 carry it alone.
- **How I know:** by hand, played, and by script on model A (`cure.py 1000`). Not tried on model B.

### 6. The twin of finding 5: the claim was won *before* the refunds came (`19f04640`, and version 11)

- **Place:** `DISP-156` (`disputes-specs.md:131`), `PAYOUT-140`, `-147`. Not named on any page that I read.
- **What is wrong:** the later refund has a `debit`, because the purchase was already used up. When the earlier refund goes, that `debit` stays.

| 200,000 posted, or 100,000 | As it is | Without the refund taken back | Hurts |
|---|---|---|---|
| 50,000 won; refunds of 100,000 and 100,000, the second with a debit of 50,000; the first taken back | 100,000 owed | 50,000 owed | cardholder, 50,000 |
| 100,000 won, all of it; refunds of 100,000 and 100,000, the first with a debit of 100,000; the first taken back | 100,000 in credit | 0 | issuer, 100,000 |

- **How often:** of the same drawn runs on a purchase in one part, 230 have a debit, and 53 of these differ. Cure (b) alone does not help.
- **How I know:** by hand and played.

### 7. `OFFER-129` gives back too little when a refund beside an offer is taken back (`fdccdfd1`)

- **Place:** `rules/second-rate-specs.md:132`. **Hurts:** the cardholder, a little.
- **What is wrong:** the line lowers the charge by what the refund took off *its own* part of the statement. It does not see that the payment, divided again, then paid more of the *other* part on that day.
- **Case**, a deferred offer in its last two cycles: 500,000 in the offer part and 500,000 in the standard part, 400,000 paid on 5 June. A refund of 500,000 on the offer purchase on 10 June is taken back on the 11th. On 10 June only 100,000 of the standard part were open. The charge takes 500,000: 11,500,000 cent-days and not 11,100,000, **400 cents**.
- **How I know:** by hand and played.
- **Beside it:** the prose of example RO2 says that the standard part "was no lower on that day". RO1 shows 6,500 on it. The sentence is wrong, the figures are right.

### 8. Sentences about free bytes that are no longer true (`fdccdfd1`, `edda259c`)

| Place | It says | In truth |
|---|---|---|
| `rules/rules-design.md:1240` | LEDGER has eight free, `28..32` and `60..64` | `28..30` belongs to version 17, `30..32` to 18. Four are free |
| `rules/rules-design.md` §12 | WORLD `32..64` is free | `32..36` is `standin_breaks` |
| `rules/disputes-design.md:25` | bytes 36 to 39 are kept free | they are `refunded` |
| `rules/stand-in-complete-design.md:80` | LEDGER `30..32` stays reserved | only below version 18 |

**The twelve PAYMENT bytes** that step 16 had counted on: `16.md`, `ALLOCATION.md` and `STATE.md` say truly that they are taken, and no text of the repository that I searched calls them free. `second-rate-design.md` §12 does not say that a return beside an offer now has no place. One clause would do.

### 9. An opening in the year: a claim counts days before the account was open (`edda259c`)

- **Place:** `rules/disputes-specs.md:153` (`DISP-074`); the list at `OPEN-033` (`account-openings-specs.md:41`) does not name it.
- **Case:** 10,000 cleared on 1 January, the account opens on the 5th, 20,000 bought on the 5th. The 10,000 are claimed on the 6th and won on the 9th. The sum is 40,000 cent-days; 20,000 × 4 = **80,000** is right, and comes out when the 10,000 are cleared on the 5th.
- **Hurts** nobody in cents: the first cycle is never charged. The stored sum is wrong, and a payment that comes back then breaks `PAY-213`.
- **Smallest correction:** in `DISP-074`, cycle 0 begins at the later of `START_DAY` and the opening day.
- **How I know:** by hand and played.

## What holds

**Examples worked by hand** (the second five after the models had run):

| Subject | Example | Value |
|---|---|---|
| Two refunds on different days (`DISP-168`) | RD17 | 10,137,260 cent-days; 8,359 given back; 568,027 |
| Returned payment on a disputed account, interest | PB9 | 52,000 |
| The same, late fee | PB10 | balance 4,000, then 0 |
| Refund taken back after a won claim, in part | CD10 | 30,000 stays |
| The same, in whole | CD7 | 60,000 stays, 0 owed |
| The second refund goes, the first stays | CD12 | 240,000, then 200,000 |
| Stand-in sum in the room of a payout | CD13 | 10,000 + 30,000 − 20,000 = 20,000 paid, 10,000 owed |
| Return first, then a won claim | PB12 | 298,990, then 687,677 |
| A claim keeps what it found | PB14 | 1,020,000, then 1,110,000 |

Read, not worked: PB11 and PB13. All examples agree with both models.

**Versions meeting, by hand and played:**

| Case | Value |
|---|---|
| 15 and 18: a payment before the opening that comes back | 30,000 |
| 8 and 18: opened on 20 January with cycle day 15, unpaid | 1,200,000 cent-days, fee 2,500, balance 53,962 |
| 9 and 16: a standard purchase refunded beside an offer | 1,265,000 cent-days, 319 cents, offer part 55,000 |
| 14 and 16: the same refund taken back | 143,000 |

**The join of `cc/rate-text` and `cc/openings-text`.** I compared the ids, and read every changed word of their lines. Nothing was lost and nothing stands twice. Ids went from 6,348 to 6,809; no number is given twice, every id cited is defined. Two are gone, both declared: `OFFER-032` and `PAY-193`. Bytes and bits agree with `ALLOCATION.md`.

## Open questions for the coordinator

1. **The second kind of `PAY-219`.** (i) State it as a value, with the one wording of finding 4. Price: an account loses at a return what version 11 had given it, 60 cents in the smallest case, 140 in the worst drawn run of this kind. (ii) Let `DISP-092` keep the days of purchases in a free cycle. Price: version 11 changes against the cardholder for everybody, by the same cents. **My leaning: (i).** It is what you ruled in call 41 for the first kind.
2. **The cure of finding 5.** **My leaning: (b) in `32..36`.** Price: three lines read another value, two are reworded, one goes; both models change; CD7, CD10 and CD12 are played again. It is cheap now and dear once version 14 is built.
3. **The debit that stays (finding 6).** (i) Name it as a limit. Price: 50,000 against the cardholder, or 100,000 against the issuer, in the built cases. (ii) Form the debits of the standing refunds again at a take-back. Price: a take-back then changes slots of other refunds and posts a second amount; the number that (b) keeps is what it needs. **My leaning: (ii), together with (b), but try it first.** I have not.
4. **`OFFER-129`.** (i) Lower the addition by both parts. Price: the division is made again for each day on which the refund stood. (ii) Name the limit. Price: 400 cents in a case with a refund as large as the offer. **My leaning: (ii).** It needs an offer, a large refund and a take-back one day later.

## Checks run by me

Python only, low priority. Every check ran on my clone at `215c190d` unless the table says otherwise.

| Check | Result |
|---|---|
| `joined_check.py examples` | exit 0, all pages on both models |
| `joined_rows.py` | exit 0, 0 differ |
| `joined_check.py cases`; `joined_hand.py` | exit 0; exit 0 |
| `joined_check.py compare 20` (fewer streams than the page names) | exit 0 |
| `joined_payouts.py 200 200 15` (new seeds) | exit 0, 0 wrong |
| `joined_payouts.py 200 200 21` | exit 0, 0 wrong |
| **`joined_payouts.py without 3000 1000 15`** (new seeds) | **fails: 8 wrong** (1431, 1852, 2724, 2924, 3248, 3340, 3477, 3729) |
| `joined_payouts.py without 200 0 15 3000` (late fee) | exit 0; 13 runs put aside for other fees |
| `joined_rate.py runs 200 200 16`; `lane` | exit 0; exit 0 |
| `joined_openings.py 200`; `below 200` | exit 0; exit 0 |
| `joined_vectors.py check` | exit 0, 0 wrong |
| `rate_check.py examples`, `compare 200` | exit 0; exit 0 |
| `openings_check.py examples`, `planted`, `compare 200` | exit 0 each |
| `pay_check.py examples`; `credit_check.py examples` | exit 0; exit 0 |
| `disputes_refunds.py`, and `runs 200` | exit 0; 0 broken |
| `rate_prose`, `openings_prose`, `pay_prose`, `credit_prose`, `disputes_prose` | exit 0 each; `pay_prose` leaves 5 numbers unnoticed, as its page says |
| *On my changed copy of model A:* `joined_check.py examples`, `joined_rows.py` | exit 0, no value changes |
| *The same:* `without 3000 1000 15` with the wording of finding 4; `without 200 0 15 3000` | 0 wrong; 0 wrong, the same 13 put aside |

**Not run:** `joined_check.py later`; `joined_misread.py`; the `misreadings`, `raised`, `split` and `vectors` parts of the folder checks; `disputes_check.py`; `compare` for the folders of 14 and 15; `joined_payouts.py` at 14, 17 and 20; the `_docs` scripts; `old_lines_v*.py`; anything in Rust.

## Not verified

- **Model B was not patched.** Findings 1 to 3 are shown wrong on both models; the corrections were tried on a copy of model A alone.
- **Runs with a late fee** are judged by nobody where the fee differs. I worked four such cases by hand and no more.
- PB11 and PB13 were read, not worked.
- Of 3,000 runs of the `without` check 10 have another answer to a take-back or a claim without the payment. Nobody judges them.
- No Rust, no generator, no binary. The world and proof documents were read only where the changed lines cite them.
- The legal and network sources behind the lines were not opened.
- For some minutes three of my Python processes ran at once, where two were allowed. They were small (about 30 MB each).

**Scripts** for a successor: `checks/reader-16-18/` beside this page. `joined_a.diff` holds the changes of findings 1 to 3, `joined_payouts.diff` the wording of finding 4 in the check, `cure.py` the cures of finding 5, the `t….py` files the cases. `h.py` needs the folder of the joined models in the variable `JOINED`.
