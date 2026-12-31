# Rules version 18, accounts opened during the year: for the inspector

Branch `cc/openings-text`, base `cc/v7-text` at `8836746e`, head `10ed4274` (first round `752a3bb9`, fix round `26567cd3`, second round `a2570ddc`), not pushed. **Read "Second round" and "Leftovers" first:** it changes the working reading of the main choice, and where an older section says otherwise, "Second round" holds. Worktree `/home/julian/Projects/nanocrick-openings-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/openings/`. Source: `decisions/account-openings.md` on `cc/sk-account-changes` at `d54a2d63`.

Read in this order: `rules/account-openings-design.md`, `rules/account-openings-examples.md` (F1 and F2, C3, C4, C8, C14 and C15, R1 to R6, X2 and X3), `rules/account-openings-specs.md`, `decisions/account-openings.md`; then engine §12, world §16, proof §18.

## Where the text differs from my prompt, the rulings page or the draft

1. **What a stored 0 means.** My prompt says "opened before the year". In the text 0 means "no settlement step has found the account open yet", and an account that opened before the year holds 1. If 0 meant "before the year", the step could not tell such an account from one that opened a minute earlier (design §3). The draft has it this way too.
2. **A change into the version in mid-year is refused.** The table has the right size, but an earlier table holds 0 for accounts that have been open for months. The first step would call its own day their opening day, and a statement that is owed would be lost (X2 against X3; design §9).
3. **The old fault costs more than a wrong statement.** The draft says of its case O3 that the wrong statement is never tested. With other days it is: in F1 the account pays a late fee of 2,500 on a statement for the day before it opened. F3 cuts two such statements at once. F5 sets the count of a request limit back, so a request is approved that the limit forbids.
4. **When versions 7 and 18 agree** is stated exactly (`OPEN-015`). The draft's condition (all accounts open before the first TICK, no TICK missing) is sufficient but not necessary.
5. **Two departures from Regulation Z that the draft does not name.** Where the message is read after a midnight TICK that it was stamped before, or is dated ahead in a gap, a cycle that ends with a balance can go without its statement (1026.5(b)(2)(i)), and the time from the real opening to the first statement can pass a quarter of a year (1026.2(a)(4)). Design §13.2.
6. **The generator does not promise an opening on each hard day** in every world, as the draft does. A setting sends a share of the late openings to hard days, and the set `openings` has a floor that requires each of them (world §16.1). A promise would make one account's opening depend on the others.
7. **Due days.** The draft gives 23 to 26 days from the closing day to the due day. The text gives 22 to 25 from the cut; it is the same count, and the regulation counts from the sending of the statement.

## What was run

All commands were run in `gym/card-year/third-model/openings/`, with Python 3 and the standard library only.

| Command | Result |
|---|---|
| `openings_check.py examples` | Both models equal all 37 examples, 1,576 values each. The examples were written by hand first; the first run found no mismatch, and no value was changed after it |
| `openings_check.py fault` | The records of F1 under each version: two cycles closed at versions 1 to 7, the first for 10 January, the day before the opening; a minimum of 2,500 from version 2, a late fee of 2,500 from version 3. One cycle at version 18, for 10 February, no fee |
| `openings_check.py compare 300 1000` | 375 streams (345 of them at version 18), 116,661 records, 21,831 barriers, 8,262 restarts: 0 differences, 0 violations. 663 accounts found, 60 of them on their own cycle day, 152 by a step that closes two days or more; 137 openings where version 7 cuts a statement that version 18 does not. The premise of `OPEN-015` holds in 232 streams, which agree with version 7, and fails in 113, which do not |
| `openings_check.py pairs` | 10,276 pairs of opening day and cycle day on both models, 0 wrong |
| `openings_check.py misreadings 48` | 37 of 37 shown by a stream and by an example, on 60 streams. Four pass every invariant; design §11 names them |
| `openings_check.py raised` | 1,356 numbers of the examples raised by one, 0 not noticed |
| `openings_check.py planted` | 8 planted images: the invariant of the row and no other reports each |
| `openings_check.py write`, `vectors` | 160 vectors, 80,716 records; both models equal each |
| `openings_prose.py` | Equations, day numbers, tables and counts in sentences right; 328 numbers raised by one, 0 not noticed |
| `openings_world.py` | The world `openings`: 9,237 records, 38 of 48 accounts opened after the first TICK; every floor situation occurs, the rarest twice. `parts` at version 18 gives the 8,210 records of version 7 |
| `w.attacks(...)` of `openings_world.py` | Kind 69 on all 38 targets, kinds 70 to 72 on 12 targets each, spread over 34, 34 and 30: as world §16.5 says |

Unchanged checks of the versions below: `approval-life/check.py examples` (34 of 34), `mid-year-rule/limit_check.py examples` (49 of 49), `approval-parts/parts_check.py examples` (47 of 47) and `parts_prose.py` (right, 268 raised, 0 not noticed).

Line checks by script (`lines_check.py`, `sections_check.py` beside this page): 135 new lines, all `[ ]`, one "shall" each, each cited by a design document; no id twice, none lost, no marker changed; 166 section references resolve. 130 lines of the base are reworded, 69 of them `[x]`; they are listed at the end.

**A weak place in my streams, closed.** In the first run of the misreadings "an ignored TICK finds accounts" showed on no stream, and "a request declined before the opening is decided again" on one. The streams now put an ignored TICK behind some openings and one request on both sides of some. The numbers above are from after that change, except those of `raised`, `pairs`, `fault` and `planted`, which read no stream.

## Claims to check

1. **The step that finds an account closes its cycles on the days after the opening day** (`OPEN-013`), one or several (C14, C20), and on no earlier day.
2. **Equality of versions 7 and 18** (`OPEN-015`), and that the two differ whenever the premise fails. The second half was seen in the streams and is not a requirement line.
3. **The first cycle**: 1 to 31 days, first due day 22 to 25 days after the cut with a TICK at every midnight; the counts over 10,276 pairs in design §5.3.
4. **VO2 is exact**: it fixes how many statements an account has and their closing days. Design §8 says that no invariant of version 7 rejects a table from which a close and all later ones are missing. I planted that at `R = 7`: 36 of 48 streams ended with another table, and none of 2,843 barriers had a violation.
5. **Intake is that of version 7 but for the two bytes of the stated day** (`OPEN-004`, `OPEN-027`, `OPS-090`, `OPS-092`). A request from before the opening stays declined, a clearing and a payment are booked.
6. **What no check can see** (design §11): whether the date of the message is right, and so whether a statement is missing or too early because of it.
7. **The epochs of `R5-aimed`**, survivors 11, 11, 12, 42: read from the CHECKPOINTs of the example.

## Needs of versions that are not under this text (design §12)

- **Interest** (`cc/v8-text`; the same lines are on `cc/v11-text`, `cc/rate-text` and `cc/statement-text`). These say that every day of the step counts, and have to change from this version on:
  - `interest-design.md` §6.2, the bullet "An account opened in a window whose step closes several days is open on all of them, as it is for the cycle close (E49)". Needed: **"From rules version 18 on, an account is open on a closed day `d` when `d >= D`, for the opening day `D` of `LEDGER.opening_day`; earlier days of the step that finds it add nothing (E49)."**
  - `INTEREST-030` ("`R` is 8 or higher", every one of those days): needs "and 17 or lower", and a line for 18 with `d >= D`.
  - Example E49: under 18 the opening day is 5 January, so one day counts and `interest_sum` after the TICK of 6 January is 1,000, not 3,000. The statement stays as it is, since the first cycle is free.
  - The row "Days that a step closes before the opening it contains" of the design's decisions, whose reason is that the cycle close counts them too, and the row of its proof section that names E49.
- **Credit balance**: six statements are not six months. With a first cycle of one day the sixth statement of an account opened on 9 January is cut for 10 June. An issuer may refund earlier (comment 11(a)-1), so counting statements stays on the safe side. No statement can predate the opening.
- **Second rate**: an offer for an account that is not open has its outcome in that draft; a window that begins with the next cycle can begin on the day after the opening.
- **Stand-in**: the network's counters for an account it has not seen start at 0; neither the opening nor the finding step touches them. An advice for an account that is not open gives an `OPEN` approval with its hold (`cc/v6-text`, S25), as design §12 now says.
- **Statement completeness**: the disclosures of 1026.6 are a stated omission (design §13.2).

## Numbers taken

`RULES-OPEN` 001 to 032; `ENGINE-OPS` 090 to 094; `ENGINE-TICK` 044 to 050; `ENGINE-SETTLE` 095, 096; `ENGINE-RUN` 236 to 238; `WORLD` 549 to 601; `PROOF` 1374 to 1418. LEDGER bytes 30 and 31, AUTH bytes 46 and 47 (both granted in `ALLOCATION.md`); VO1 to VO7; HR-O1 to HR-O7; world property W23, draw concern 16, mutation kinds 69 to 72; engine §12, world §16, proof §18. No record kind, slot kind, response code, flag, run parameter or stream rank. The ids outside `RULES-OPEN` are the next free on this base and collide with every other text written on it; `ALLOCATION.md` says who moves.

LEDGER `30..32` belongs to openings alone, as `ALLOCATION.md` was settled after the first round.

## Forks taken, for Julian

Each is written for a specialist who does not know the project. A *settlement step* is the hourly job that posts purchases; at midnight it also cuts statements. The *cycle day* is the day of the month on which an account's statement is cut.

1. **From which day does a new account count as open?** The working reading is the day that the opening message states, held inside the hour, or the gap between two runs of the hourly job, in which the message was read. The coordinator chose it; the owner has not seen it.
   - *When it matters.* Only when a run of the job is missing or a message comes late or with a wrong date. In a well-formed year the three readings never differ. *Case:* opened 9 January at 23:20, cycle day 10, buys for $100 at 23:30; only the run of midnight is missing. As taken, the first statement is that of 10 January, $25 due on 5 February (example C16). By the second reading it is that of 10 February, $25 due on 5 March.

   | Reading, in this order | First statement lost, of 2,219 accounts in hostile streams | Of these owed (more than $1) | Latest first statement after the message | What speaks against it |
   |---|---|---|---|---|
   | **1. The message's day, held inside its window** (taken) | 5 | 5 | 32 days | In a gap a date too early by mistake is believed, and nobody notices: it bills a day before the account could be used (C19), or the day of the opening itself. Its costs are in the table below |
   | 2. The last day of that window (taken until now) | 154 | 150 | 63 days | One missing midnight run loses an owed statement. It never bills too early |
   | 3. The message's day, wherever the window lies | none by definition; 256 accounts dated ahead get it later than by reading 1 | not counted | not counted | A wrong date does harm over months, also with every run in place |

   **What reading 1 costs against reading 2.** The first three rows are counts of the same 2,219 accounts, of which 149 get a first statement that reading 2 would not give. In each case the cycle day is 10 and the purchase $100.

   | Cost of reading 1 | How often | Smallest case |
   |---|---|---|
   | **A date only hours early is enough** to bill the day of the opening itself, when it crosses a midnight in a gap. A sender whose clock is behind, or who stamps in local time, is early for every account | 16 of the 148 added statements in the mixed streams | Read on 10 January at 00:30, stamped 9 January 23:30; only the run of midnight is missing. Reading 1: statement of 10 January, $25 due on 5 February. Reading 2: statement of 10 February, $25 due on 5 March |
   | **More late fees** | 12 accounts pay more, none fewer | Opened on 9 January at 23:20; only the run of midnight is missing; the $100 are paid on 1 March. Reading 1: a late fee of $25 on 6 February. Reading 2: none |
   | **"Owed" says a little too much.** The first statement carries the purchases of the whole gap, so its balance need not have stood at the end of its cycle | 3 of the 145 owed statements that reading 1 keeps had $1 or less on the account by the closing day | Opened on 9 January at 23:20, bought on 11 January; no run from the midnight after the 9th until the one that begins the 12th. Reading 1: statement of 10 January with the $100 on it, $25 due on 5 February. Reading 2: statement of 10 February, $25 due on 5 March |
   | **A wrong date stays.** A second opening message does not correct it | always | C19 followed by a second message with the right date: the statement of 10 January stays (R12). Reading 3 has this cost too; for reading 2 the date does not matter |

   - *How often.* If the next hourly run after an opening is missing, reading 2 loses a statement for 0.14 % of such accounts; with the next 24 missing 3.28 %; with the next 72 missing 9.84 %. Readings 1 and 3 lose none.
   - *With dates made wrong on purpose* (479 accounts, two openings of three misdated, gaps of 45 days): a statement that the right date would not give: 32, 0, 65 accounts for readings 1, 2, 3; a statement left out that it would give: 6, 69, 30.
   - *The regulation.* It wants a statement for each cycle that ends with more than $1 (1026.5(b)(2)(i)). For first-year fees and rates an account counts as open no earlier than the day it can first be used (1026.52(a)(1), comments 52(a)(1)-4 and 55(b)(3)-7), here the day on which the message is read. Reading 1 goes below that only with a wrong or late date in a gap.
   - *Question for a specialist.* After an outage, is it worse to leave out a statement that is owed, or to believe a date that nobody can check? *To reverse:* moderate; reading 2 drops the two AUTH bytes again.
2. **Can the first statement be cut on the day of the opening?** Taken: no. *Case:* opened 10 January at 14:00 with cycle day 10, buys for $100. As taken: statement of 10 February after 31 days, $25 due on 5 March. Otherwise: statement of 10 January for ten hours, $25 due on 5 February. *Rests on:* the regulation leaves the length of the first cycle open. *To reverse:* cheap, one comparison.
3. **Is there a least length of the first cycle?** Taken: no; one day is enough. *Case:* opened 9 January with cycle day 10, buys for $100: statement on the 10th, $25 due on 5 February, 25 days after it was cut. With a least length of seven days the first statement would be that of 10 February. *Rests on:* no source names a length. *To reverse:* cheap. A specialist may say that real issuers avoid such statements.
4. **Does a short first cycle lower the first minimum payment or the first late fee?** Taken: no. The due day is as far away as after any statement. *To reverse:* cheap, but a second formula.
5. **A purchase that was requested before the account opened stays declined**, and a charge or a payment that arrives before the opening is booked and shown on the first statement. The alternative for the second is to refuse such messages; then a claim could be lost because two messages changed places. *To reverse:* cheap.
6. **Earlier versions keep the fault.** A year run under versions 1 to 7 still gives a statement for a day before the opening when steps are missing. Only streams made for the purpose show it: the generator opens all accounts before the year there. *Rests on:* recorded results never change.
7. **No change into this version during a running year.** To allow it, the change would have to read the messages before it again, or each new account would need a mark in its AUTH slot. *To reverse:* a design of its own.
8. **What is left out**: the check of the ability to pay (1026.51(a)), the disclosures at the opening (1026.6), the limit on first-year fees (1026.52(a); late fees are exempt from it), an account that is closed or opened again. *To reverse:* each is an addition.
9. **Test world**: one account in ten opens during the year, evenly spread, and one in ten of these on or beside a hard day. Invented defaults, not market figures. *To reverse:* a setting.

## Shared-file changes to revisit at the merges

- **Version lists** "1, 2, 3, 4, 5, 7 and 18" and their tails in engine, world and proof (specs and designs), in `rules-design.md` §1, §2.1, HR-18, HR-24 and in `WIRE-124`, `WIRE-013`: every version between belongs in them. The refusal of 6 and of 8 to 17 (`RUN-231`, X1, engine §12, world §16, proof §18) shrinks with each.
- **"7 or 18"** in world and engine lines (`WORLD-503`, `-504`, `-507`, `-508`, `-510` to `-520`, `-524`, `-526`, `-527`, `-548`, `-470` to `-472`; `RUN-228`, `-229`, `-234`, `-235`): "7 or higher" once the gap is closed. `RUN-234` calls code 7 and `LIFE-051` every other code unknown, which other areas change.
- **"7 or higher" taken from "is 7"**: `LIFE-051`, `-056`, `-070`, `TICK-040`. Versions 8 to 17 take record kinds, bits of `legs` and bytes that these three `LIFE` lines call unused.
- **"17 or lower"**, the number in one place each: `STMT-005`, `STMT-008`, `TICK-047`, `WORLD-028`, `-029`, `-120`, `-151`, `-202`, `PROOF-1377`, `-1407`, `-1408`, `OPEN-024`.
- `WIRE-104` and `INV-013`: bytes 28 and 29 stay reserved here and are given to stand-in completed.
- `LIMIT-042`, `LIFE-096`: one exception more each.
- `TICK-041` ("7 or lower", byte 51 of APPROVAL) is unchanged. At version 18 on this base `TICK-046` covers it.
- `WORLD-285` (the payment before the first closing day) no longer names 18; `-585` has the form for 18. `WORLD-287` said "none for any other value but 5", which was already untrue at 7; it now names 5, 7 and 18.
- `rules-design.md` §12: the free bytes of LEDGER are 15, and interest's `u32` can no longer stand at `28..32`.
- `card-year-design.md`: the row on openings in §5, the paragraph on area 3 in §6, hashes of 1026.6 and 1026.51 in §8.2, one decision.
- World §10: the row "Full year" no longer promises openings.

## For the builders

Rust tests that read a file this branch changes: `tests/proof-errors.rs:164` (the table under "The suite must be able to fail" of `proof-design.md`) and `tests/proof-core/versions.rs:606` (the lines of `world-specs.md` with "scale `release`"). By script both read the same as at the base. **No Rust test was run.**

Places that will need changing: `src/wire/consts.rs:6` (`RULES_VERSIONS` is a range and becomes a list); `src/run/inputs.rs:49` to `:72` (prints the range); the layout tables behind `fields`, `field`, `reserved` and `byte_name` with `tests/wire.rs`; the cycle close in `src/settle/` with `tests/settle.rs`; `src/world/` (`Rules`, the writer and reader of the manifest, `check`, `mutate`) with `tests/world-params.rs`, `world-gen.rs`, `world-check.rs` and `world-mutate.rs`, which count mutation kinds and compare their "Breaks"; the oracle's record of rules versions; `tests/proof-core/versions.rs`; `mutants.txt`.

## Fix round

Head `26567cd3`. The inspection is `../text-inspect/INSPECT.md`; its numbers are used here. The counts under "What was run" above are those of the first round; the ones below replace them. No rule and no stated value of the first round changed.

**1. `OPEN-015`.** Taken. The line now says: no account has a cycle day that is the day of the month of a closed day of the step that finds it, or of its opening day where a step of the run closes that day. `premise` in `openings_check.py` evaluates these words one by one. On 1,150 streams at version 18 (`openings_streams.py`, seeds from 5000), on both models: the line holds on 726 and the tables of versions 7 and 18 are equal on all of them; it fails on 424 and they differ on all of them. The first words, with "no closed day" read as satisfied, promise an equality that fails on 71. None of these streams has an opening day that is a cycle day and is never closed, so I made 186 for that clause (accounts open before a range that starts on the day after their cycle day, and runs that end before the opening day is closed): the line holds and the tables are equal on all. Finding 8 is met by the same words, and design §1 now has them.

**2. The price of the main choice.** Taken. Both streams are examples now, C16 (one TICK missing) and C17 (none missing), and the decision page, design §5.4 and §13.2, the proof section and fork 1 above say so. `openings_check.py price 1000` gives the figures:

| On 2,219 accounts found in 1,000 mixed and 250 regular streams, those of versions below 18 left out | Stored day (taken) | Day of the message |
|---|---|---|
| First statement later than by the other reading | 154 | 256, all with a message that is read before the day it states |
| ... of accounts whose message is not dated ahead (1,815) | 154 | 0 |
| ... and more than $1 on the account at that cycle's end, so owed by the regulation | **150** (this page first said 25; see "Second round") | not counted |
| ... with no midnight TICK missing | 4 | not counted |
| Statement for a day that was over when the message was read | 0 | 0; the streams date no message back by more than three hours |

The message's day held inside its window leaves out 13. The latest first closing day under the taken reading is 63 days after the day of the message; without a bound on the gap there is none: it is at most the gap and 31 days.

The streams are made to be hostile, so these are no rates of a real year. The shares for missing TICKs (0.14, 3.28, 9.84 %) are counted over every minute of 2028 and every cycle day, and agree with the inspector's. The stored day differs only after a missing midnight TICK or a late message, always in the cardholder's favour, and never in a well-formed stream; but where it differs, nearly every statement that is left out was owed (150 of 154). The reading that comes closest to the regulation is the message's day held inside the window; the decision page now lists it with its cost.

**3. The start of an approval's term.** Not repaired here. The examples that rest on the missing line: P1 (it states `settled_s` 1,036,800 and the expiry on 19 January), and R2 and P4, whose `open_to_buy` of 21 January and later needs the hold to have run out. Found by a model that never lets a confirmed hold expire.

**4. 12 CFR 1026.52(a)(1).** Taken; read with comments 52(a)(1)-4 and 55(b)(3)-7. Design §13.1 and the decision name it, and §13.2 has the fee limit as an omission. One remark on "nearer to the message than to the finding step": the clause is a floor, the day on which the account can first be used, and here that is the day on which the message is *read*. After an outage that speaks for the message's day. In C17 it speaks against it, since the account could not be used on the 9th.

**5. The other findings.**

| Finding | |
|---|---|
| 5, stand-in | Fixed in design §12 after `cc/v6-text`, S25 |
| 6, interest | Fixed: the exact sentence, `INTEREST-030`, E49 and two rows are under "Needs" above |
| 7, "2 to 32 such days" | Fixed: 1 to 31 for an account opened before the range |
| 9, "the last day that the step closes" | Fixed in engine §12.2 and proof §18.5 |
| 10, wrong programs that pass | Fixed: "among them", and the five new ones are rows with values, planted in `openings_check.py` and mutants in proof §18.7 |
| 11, missing combinations | Fixed: R10 (wrong issuer before and after the opening) and R11 (request limit, purchase, second opening, requests above and at what is left). The streams now have wrong issuers behind openings and a request for one cent more than an earlier clearing leaves |
| 12, version 7 named alone | Fixed at the places named, and in engine §11's sentence on the payload of a `CLEARING` |
| 13, sentences hardly protected | Partly. `openings_prose.py` now evaluates the formulas of `OPEN-003`, `-005`, `-011`, `-012`, `-017`, and checks the count of openings streams, the survivors of `R5-aimed`, "10 June", and the dates and shares of C16. I planted 13 errors there, all noticed. Most other sentences are still checked by reading only |
| Hard place 2, the mark | Taken into the sixth question of the decision |
| LEDGER `28..30` in `rules-design.md` §12 | **Refused here.** On this base no text gives the two bytes to stand-in completed; the row changes with the merge that brings it |
| Collisions, sentences that later versions make untrue | Nothing renumbered. The inspector's lists stand beside mine |
| Forks 2 to 9 | He agrees with 2, 4, 6, 7, 9. On 3 he adds that issuers would usually carry a first cycle of a few days into the next one; I leave one day, since no source names a length. On 5 he adds that a real issuer would hold a clearing without an account in suspense and return a payment; the text books both. On 8 the fee limit is added |

**6. A change of version in mid-year.** Design §9 named the pair 4 to 5 as the only one. It now agrees with `cc/year-change-text` (`14d2f2ed`, `year-change-design.md` §3): the change into 18 is not merely "not offered", it is not possible, by its condition 3, because a 0 says "not yet found" and no rule of the change can fill it from the slot. No pair is named any more, so the sentence stays true when that text lands. `SWITCH-037` is still cited, and that text changes it. The same sentence about version 7 (`approval-parts-design.md` §1, "the one change of version inside a run ... is that from 4 to 5") is not mine and becomes untrue in the same way.

**7. Rust tests that read a changed passage:** none. `tests/proof-errors.rs` reads the table under "The suite must be able to fail" and `tests/proof-core/versions.rs` the lines with "scale `release`"; neither is touched. No Rust was run. For the builders: the openings cases are now 39 streams, and there are four more mutants.

**What was run**

| Command | Result |
|---|---|
| `examples` | 41 of 41 on both models, 1,717 values each; the four new ones were worked by hand and matched at the first run |
| `compare 300 1000` | 375 streams, 117,260 records, 21,831 barriers, 8,262 restarts: 0 differences, 0 violations |
| `compare 700 2000` | 875 further streams: 0 differences, 0 violations; 276,656 records, 19,290 restarts |
| `misreadings 48` | 42 of 42 shown by a stream and by an example, on 60 streams; 9 pass every invariant, and design §11 has a row for each |
| `pairs`, `fault`, `planted` | 10,276 pairs, 0 wrong; F1 as before; 8 of 8 |
| `raised` | 1,467 numbers, 0 not noticed |
| `write`, `vectors` | 160 vectors, 85,690 records, 0 differences. Written again, because the streams changed |
| `openings_prose.py` | right; 348 numbers raised, 0 not noticed |
| `openings_world.py` | unchanged: 9,237 records, W18 and W23 hold, same digest |
| Older checks | 34, 49 and 47 examples; `parts_prose.py` 268 raised, 0 not noticed |
| `lines_check.py`, `sections_check.py` | 135 new lines, all `[ ]`, none added, lost or renumbered; 198 references, 0 to check |

Not run again: the mutation kinds of the world (`attacks`), since neither the models nor the generator changed. In one intermediate run a misreading (a request judged by the full limit) showed on no stream; the streams were extended and everything that reads them was run after that.

## Second round

Head `a2570ddc`; the figure alone is commit `92cec72b`. The counts here replace those of the older sections.

**1. The wrong figure.** Of the 154 accounts that lose their first statement by the last day of the window, **150 were owed it, not 25**. My script took the balance from a model that finds the account after it has closed the days of the finding step, and so saw no balance on 128 statements that the step itself leaves out. It now takes it from a model that knows the day before the step. That gives your 154, 150 and 137. Corrected above, in design §5.4 and on the decision page.

**2. The third reading is the rule.** `D = min(last, max(stated day, first))` (design §5.1, HR-O2). A new field `AUTH.stated_day` (bytes 46 and 47) keeps the day of the message; `card.limit` owns the bytes and writes them, so no mask changes. The step that finds an account can now close its first cycle.

| Of 2,219 accounts | Held day (taken) | Last day of the window |
|---|---|---|
| First statement left out | 5 | 154 |
| ... owed | 5 | 150 |
| ... with no midnight TICK missing | 4 | 4 |
| Latest first closing day after the day of the message | 32 days | 63 days |

- All 5 are of messages stamped before a midnight and read after its TICK. The held day keeps **145 of the 150**. You counted 137 kept and 13 lost: your first window begins on `START_DAY`. Mine has no lower bound, since no TICK stands before it; otherwise an account opened on the day before the range loses a statement when the first TICKs are missing (C14). That is the difference of 8.
- **An honest account** (dated right, read in its window) loses no statement and gets none too early, whatever TICKs are missing. Checked in the streams: 0 of each.
- **Did I look for a case where it is worse than the stored day?** Yes. The held day is never later than the last day, so it never loses a statement that the last day keeps. It is worse in one way, which was known: it can bill for a day before the account could be used, with a wrong or late date in a gap. So I did not stop. Three effects neither page had named:
  - *A date only hours early is enough.* Of 148 statements in the mixed streams that the held day adds, compared with the place of the opening in the stream, 132 are right and 16 are for the very day of the real opening (message stamped up to three hours early, across a midnight, in a gap). None is for an earlier day. In the dated streams 32 of 479 accounts get a statement that the right date does not give.
  - *More late fees.* 12 of the 2,219 accounts pay more late fees than by the last day, none fewer: the extra statement asks for a minimum that nobody paid.
  - *Purchases of the gap* stand on the first statement also when they are from after its closing day, and the count of a request limit begins again in the finding step (C19, R13). Both are as for every older account.

**Bytes.** AUTH `46..48` (`stated_day`) is granted to this version in `ALLOCATION.md`, last section but one. LEDGER `30..32` stays. Lines elsewhere that count AUTH 46 and 47 as reserved need a bound at the join: `ENTRY-051` (`cc/entry-text`) and `TOKEN-073` (`cc/v12-text`).

**Examples.** 46 now. Changed: C14, C16 and R8 (values), and the stated days of C8, C12, C14, C17, C18, R3, R5, R7, R12, X2. New: C18 (dated ahead), C19 (date too early in a gap), C20 (two statements in the finding step), R12 (second opening with an earlier day), R13 (request limit across the finding step). All were worked by hand before the models were changed, and both models agreed at the first run. **Not blind:** C14 (I knew the values of C15, its twin) and C16 (I had both outcomes from the decision table); C20 resembles F3. Later I moved C18 from 14:00 to 23:20 and its step to 00:00, because no example noticed a window that ends at midnight being given to the new day; no stated value of it changed. The stated day in C12 was added then too.

**Needs of others that change.** Interest: `d >= D` stays the right sentence, and `D` is now the held day, so an account opened in a gap is charged for the days since its opening. For E49 the stated day of its message now decides; the figures under "Needs" are for the last day of the window and have to be worked again.

**3. Minor.** World §7.1 and §15.5 name 7 and 18 now.
- **P2 rests on `LIFE-117`** (the term of an approval), which is not on this branch and is not repaired here. Without it `open_to_buy` on 13 January would be 38,000 and not 20,000. P1, R2 and P4 rest on it as well.
- **A merge of `cc/v7-text` conflicts in two files**: `approval-parts-specs.md` (`LIFE-095`, `-096`; both sides are needed) and `world-design.md` (two paragraphs with version lists).
- **Correction** to "Fix round", item 6: `SWITCH-037` has the same words on `cc/year-change-text`; what is new there is `SWITCH-057` and `-082`. A change into 18 stays impossible: `stated_day` tells old accounts apart, but not since when they are open (design §9).

**Project tenets** (`card-year-design.md` §9): **no change.** The version adds no slot, no commit and no growth with the plan, and its streams run in the fast tier, so none of the three rows moves. The one thing that looks like a strain, a timestamp that decides, is none of the project's tenets: the timestamp is a field of the record, so a replay gives the same bytes, and the two new writes keep byte ownership disjoint. It strains a house rule of the card year, and stands in design §5.1 and §14.

**For the coordinator, on the project-level pages** (not changed here): `docs/high-level-design.md`, row P7, and `docs/intent/gym/hld-gym.md`, row Card Year, say nothing of accounts that open during the year. When this version is joined, both should say that they are designed as rules version 18, part of area 3, and not built. I read the sentences there that name the card year and the tenets; none of those becomes untrue.

**New lines, one behaviour each:** `OPEN-026` to `-032`, `OPS-092` to `-094`, `TICK-050`, `PROOF-1418`. All `[ ]`.

**Changed lines, against `26567cd3`** (all `[ ]` before and after):

- ENGINE-OPS-063: "a `LIMIT_SET`, `card.limit`" -> "a `LIMIT_SET` nor, where `R` is 18 or higher, an `ACCOUNT_OPEN`, `card.limit`"
- ENGINE-TICK-037: "bytes `40..48` of" -> "bytes `40..46` of"; "AUTH slots, at" -> "AUTH slots at"; "every `R`." -> "every `R`, and where `R` is 17 or lower for any content of bytes `46..48` of them as well."
- ENGINE-OPS-090: "slot bytes, scratch" -> "slot bytes other than `46..48` of an AUTH slot, the scratch"; "bytes, egress" -> "bytes, the egress"; "and dead" -> "and the dead"; "30) of" -> "30) and `AUTH.stated_day` (`u16` at byte 46) of"; "slot is." -> "slot are."
- ENGINE-TICK-049: "LEDGER slots," -> "LEDGER slots and of bytes `46..48` of the AUTH slots,"
- ENGINE-RUN-236: "width 2, with" -> "width 2 and `28..30` among the reserved ranges, for AUTH with"; "with `28..30` among" -> "with the field `stated_day` at offset 46 of width 2 and `48..64` among"; "byte of LEDGER and" -> "byte and"
- PROOF-1377: "contain `opening_day` or" -> "contain `opening_day`, `stated_day` or"; "to VO5." -> "to VO7."
- PROOF-1382: "whose `opening_day` names a day that" -> "whose first statement was cut by the step that"; "that is later than the" -> "that found the"; "the UTC day of its `ACCOUNT_OPEN` record." -> "the account."
- PROOF-1391: "than 39 openings" -> "than 44 openings"
- PROOF-1398: "pipeline's `WORLD.run_tag` and" -> "pipeline's `WORLD.run_tag`, `AUTH.stated_day` and"
- PROOF-1400: "evaluate VO1 and" -> "evaluate VO1, VO2 and"; "and VO2 of" -> "and VO6 of"
- PROOF-1403: "VO5 from" -> "VO5 and VO7 from"
- PROOF-1404: "slots left" -> "slots and 46 to 47 of AUTH slots left"
- PROOF-1405: "VO5 where" -> "VO5 and VO7 where"
- PROOF-1407: "LEDGER slot" -> "LEDGER slot or byte 46 or 47 of an AUTH slot"
- PROOF-1408: "LEDGER slot," -> "LEDGER slot or in byte 46 or 47 of an AUTH slot,"
- RULES-OPEN-005: "to `(S" -> "to `D − START_DAY + 2`, where `D` is the smaller of `(S"; "/ DAY_NS −" -> "/ DAY_NS` and the greater of `START_DAY + stated_day −"; "− START_DAY + 2`, also" -> "− 2` and `last_settle_ns / DAY_NS`, with the `AUTH.stated_day` (`u16` at byte 46) of the account and the `last_settle_ns` before the TICK, also"; "no day." -> "no day (HR-O2)."
- RULES-OPEN-010: "30) whatever the" -> "30) for every time of day of the"
- RULES-OPEN-013: "an account, the" -> "an account and processes a closed day after its opening day whose day of the month equals its `AUTH.cycle_day` (`u8` at byte 1), the"; "close no cycle" -> "close a cycle"; "account in" -> "account on that day in"; "in that step, however many days the" -> "in the"; "the step closes." -> "the same step."
- RULES-OPEN-015: "a closed day" -> "a day"; "day of" -> "day `d` which a step of the run closes and for which `p / DAY_NS <= d <= START_DAY + opening_day − 2`, with the `LEDGER.opening_day` (`u16` at byte 30) of the account and the `p` of"; "it, or of its opening day where a step of the run closes that day, the" -> "it, the"; "that `LEDGER.opening_day` (`u16`" -> "that `opening_day` and `AUTH.stated_day` (`u16`"; "byte 30) is 0" -> "byte 46) are 0"
- RULES-OPEN-020: "be `(S − 1) / DAY_NS − START_DAY + 2` for" -> "be the value that `OPEN-005` gives for"; "the timestamp `S` of" -> "the `timestamp_ns` (`u64` at record byte 8) of"; "of the" -> "of the first accepted `ACCOUNT_OPEN` record of the account, for the"; "after the first accepted `ACCOUNT_OPEN` record" -> "after this record"; "record of the account and" -> "record and"; "barrier, or" -> "barrier, and for the last effective TICK before that one, or"
- RULES-OPEN-021: "evaluate VO1 and" -> "evaluate VO1, VO2 and"; "and VO2 beside" -> "and VO6 beside"; "and VO5, which" -> "and VO5 and VO7, which"; "which needs the" -> "which need the"
- RULES-OPEN-024: "to VO5 and" -> "to VO7 and"; "slot is" -> "slot or in bytes 46 to 47 of an AUTH slot is"
- RULES-LIFE-070: "to 27; for" -> "to 27, and where `R` is 18 or higher 46 to 47; for"; "a LIMIT or a" -> "a LIMIT, a"; "LIFE line" -> "LIFE or an OPEN line"
- RULES-LIMIT-012: "to 63." -> "to 63 (where the run parameter `R` is 18 or higher, 46 to 47 are `AUTH.stated_day`, `OPEN-026`)."
- RULES-LIMIT-014: "AUTH slot." -> "AUTH slot and, where `R` is 18 or higher, bytes 46 to 47 of one."
- RULES-INV-013: "5 or" -> "5 or higher and its bytes 46 to 47 where `R` is 18 or"
- WORLD-599: "opening a `cycles_closed`" -> "opening the `opening_day` and the `cycles_closed`"; "`cycles_closed` one lower than the" -> "`cycles_closed` that the"; "model that has" -> "model which has"; "base stream." -> "base stream holds."

**What was run**

| Command | Result |
|---|---|
| `examples` | 46 of 46 on both models, 1,915 values each |
| `compare 300 1000` | 450 streams (300 mixed, 75 regular, 75 dated; 420 at version 18), 141,994 records, 25,838 barriers, 10,052 restarts: 0 differences, 0 violations. `OPEN-015` holds on 303, which agree with version 7, and fails on 117, which do not. The finding step closes one cycle 52 times and two 5 times |
| `price 1000` | the tables above and design §5.4. A row was added to the script afterwards and only its dated part (479 accounts) was run again |
| `misreadings 48` | 57 of 57 shown by a stream and by an example, on 72 streams; the same 9 pass every invariant. The old text's rule is among them: 23 streams, VO5, examples C14, C16, C19, C20, R8, R13 |
| `pairs`, `fault`, `planted` | 10,276 pairs, 0 wrong; F1 as before; 12 of 12 |
| `raised` | 1,637 numbers, 0 not noticed |
| `write 160`, `vectors` | written again, now with dated streams: 160 vectors, 90,918 records, 0 differences |
| `openings_prose.py` | right; 399 numbers raised, 0 not noticed |
| `openings_world.py`, `attacks` | same stream and digest as before. Kind 69 as before; 70: 5 of 12 a later opening day; 71 and 72: opening day and number of statements as the base on 12 of 12 each (`WORLD-599` changed for that) |
| `lines_check.py`, `sections_check.py` | 147 new lines, all `[ ]`, one "shall" each, each cited; no id lost or twice; 207 references, 0 to check |

The older checks give what they gave: 34, 49 and 47 examples on both models; `parts_prose.py` 268 raised, 0 not noticed. No Rust was built or run. For the builders: 44 openings streams, more mutants in proof §18.7, and `card.limit` writes on an `ACCOUNT_OPEN`.

## Leftovers

Head `10ed4274`, after the "Third look" of `INSPECT.md`. No rule and no model changed.

| Point | Taken |
|---|---|
| `OPEN-020` (VO5) | Yes. The line says now that `last_settle_ns` is 0 when no effective TICK stands before the finding step, and that the value is 0 when none stands between the message and the barrier. The row VO5 in design §8 says the same. C14 states the outcome: VO5 requires `opening_day` 1 of slot 3. `openings_check.py examples` works it out from the records, and builds the other reading as well: it fails C14 and rejects the right tables of C9, C14 and X3, as you found |
| The costs in fork 1 | Yes, in the row of reading 1 and in a table below it, each with its count and smallest case; also in design §5.4 and on the decision page. I ran the three cases with $100 on both models, and on the model of reading 2 |
| **The third cost: 3, not 9** | I get your 9 with your rule, and it counts too many. Your `cost3.py` reads `clearing_s` of each approval at the end of the run. That field holds the time of the *latest* part, so a purchase cleared in parts before and after the closing day counts as cleared after it. From the clearing records themselves, 3 of the 145 have no purchase dated by the closing day (`mixed 424`, `498`, `762`), and each of those had a payment by then. I took the balance as the measure, since the regulation asks for more than $1 at the end of the cycle, debit or credit (1026.5(b)(2)(i)): purchases less payments dated by the closing day come to $1 or less on 3 of the 145 (`mixed 202`, `236`, `637`). For all 145 the records add up to the statement. Your 37 of 306 comes from the same rule; I have not counted your streams again |
| `PROOF-1405` | Yes: two conditions, each by itself |
| `OPS-092` | Yes, in the words of `OPS-059` |
| Design §5.4, first window | Yes: before the first TICK a date can reach back to the first day of the range |
| Lines with two behaviours (`TICK-037`, `OPEN-030`, and three older ones) | Left. You found no fork in them, and splitting takes new numbers |
| `cc/v7-text` `de7851bc` | Not merged here; it comes with the join |

`openings_check.py costs 1000` is new and gives 149, 148, 16, 145 and 3. `openings_streams.py` now notes where it puts an opening; the streams are the same.

Changed lines, all `[ ]` before and after: `OPEN-020`, `PROOF-1405`, `OPS-092`.

Run: `examples` 46 of 46 on both models, 1,915 values each, and VO5 as stated; `vectors` 160, 0 differences; `openings_prose.py` right, 399 numbers raised, 0 not noticed; `lines_check.py` and `sections_check.py` right (147 new lines, 209 references). `compare`, `misreadings` and `raised` were not run again, since no model changed. No Rust was run.

## Not verified

- No Rust was built or run, neither the pipeline, the oracle nor the suites. Everything said of them is text.
- `NC-GYM-CARD-WORLD-597` to `-599` speak of the Rust oracle. I saw the same results on my first model.
- The world `openings` was generated by my Python generator, not by the draws of `world::generate`. The counts in the floor lines have to be seen again on the Rust stream.
- `R5-aimed` and every other kill plan: the survivors come from the CHECKPOINTs of the example, counted by script. No process was killed.
- The merges with versions 6 and 8 to 17 were not tried.
- The regulation was read as text from eCFR (issue of 2026-12-22). That no network manual speaks of the day an account counts as open rests on a search of the text, and a search can miss.

## The changed lines of versions 1 to 7, before and after

Text left of the arrow is the base's, with a word of context. A line without a changed meaning keeps its marker.

- ENGINE-RUN-144 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `Options::apply_version`" -> "7 or 18, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- ENGINE-RUN-146 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- ENGINE-RUN-148 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- ENGINE-RUN-036 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- ENGINE-TICK-040 [ ]: "`R` is 7, `Settlement`" -> "`R` is 7 or higher, `Settlement`"
- ENGINE-RUN-228 [ ]: "`R` 7 and" -> "`R` 7 or 18 and"
- ENGINE-RUN-229 [ ]: "`R` 7 and" -> "`R` 7 or 18 and"
- ENGINE-RUN-231 [ ]: "version is 6, then" -> "version is 6 or lies in `8 ..= 17`, then"
- ENGINE-RUN-234 [ ]: "at rules version 7" -> "at rules versions 7"; "version 7 and" -> "versions 7 and 18 and"; "at every version from 1 to 7." -> "at every version."
- ENGINE-RUN-235 [ ]: "at rules version 7" -> "at rules versions 7"; "version 7 for" -> "versions 7 and 18 for"; "ranges, and for" -> "ranges, and at rules version 7 for"
- PROOF-575 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7." -> "7 or 18."
- PROOF-577 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- PROOF-646 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 and" -> "7 or 18 and"
- PROOF-666 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, also" -> "7 and 18, also"
- PROOF-597 [ ]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- PROOF-1319 [ ]: "version than 7, whatever" -> "version than 7 and 18, whatever"
- PROOF-1321 [ ]: "If `--rules-version 7`" -> "If `--rules-version` with"; "If `--rules-version 7` is" -> "If `--rules-version` with 7 or 18 is"
- PROOF-1351 [ ]: "is given `R =" -> "is given `R` 7"; "given `R = 7`" -> "given `R` 7 or"; "`R = 7` and" -> "`R` 7 or 18 and"
- RULES-LIFE-051 [ ]: "`R` is 7, if" -> "`R` is 7 or higher, if"
- RULES-LIFE-056 [ ]: "`R` is 7, the" -> "`R` is 7 or higher, the"
- RULES-LIFE-070 [ ]: "`R` is 7, when" -> "`R` is 7 or higher, when"
- RULES-LIFE-096 [ ]: "the account, finds" -> "the account, sets no `LEDGER.opening_day` (`u16` at byte 30) of it (`OPEN-005`, where `R` is 18 or higher), finds"
- RULES-LIMIT-042 [ ]: "`R = 4` and bytes" -> "`R = 4`, bytes"; "of AUTH slots," -> "of AUTH slots and, where `R` is 18 or higher, bytes 30 to 31 of LEDGER slots,"; "SETTLE, STMT, LIFE or" -> "SETTLE, STMT, LIFE, LIMIT or"; "LIFE or LIMIT line" -> "LIMIT or OPEN line"
- RULES-WIRE-124 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- RULES-WIRE-013 [ ]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), in" -> "7 or 18), in"
- RULES-WIRE-104 [x]: "28 to 31, `LEDGER.payments_window`" -> "28 to 31 (where the run parameter `R` is 18 or higher, 30 to 31 are `LEDGER.opening_day`, `OPEN-002`), `LEDGER.payments_window`"
- RULES-STMT-005 [x]: "When the" -> "Where the run parameter `R` is 17 or lower, when the"
- RULES-STMT-008 [x]: "When an" -> "Where the run parameter `R` is 17 or lower, when an"
- RULES-INV-013 [ ]: "every LEDGER slot; 56" -> "every LEDGER slot, its bytes 30 to 31 excepted where the run parameter `R` is 18 or higher; 56"
- WORLD-243 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- WORLD-244 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 18, an"
- WORLD-303 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 18, and"; "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 18, and"; "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, and" -> "7 or 18, and"
- WORLD-305 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 18, then"
- WORLD-344 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 18, an"
- WORLD-345 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 18 parameters"
- WORLD-346 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 18 parameters"
- WORLD-374 [x]: "than 4, 5 and" -> "than 4, 5, 7 and"; "5 and 7, an" -> "7 and 18, an"
- WORLD-375 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 18 parameters"
- WORLD-376 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 18 parameters"
- WORLD-377 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 18 parameters"
- WORLD-409 [ ]: "version than 5 and" -> "version than 5, 7 and"; "5 and 7, an" -> "7 and 18, an"
- WORLD-410 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 18 have"
- WORLD-411 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 18 have"
- WORLD-412 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 whose" -> "7 or 18 whose"
- WORLD-202 [x]: "When only" -> "Where the rules version is 17 or lower, when only"
- WORLD-245 [x]: "rules version, payment" -> "rules version, both 17 or lower, payment"
- WORLD-028 [x]: "`world::generate`" -> "Where the rules version is 17 or lower, `world::generate`"
- WORLD-029 [x]: "`world::generate`" -> "Where the rules version is 17 or lower, `world::generate`"
- WORLD-085 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), or" -> "7 or 18), or"
- WORLD-088 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 18, and"
- WORLD-091 [x]: "2 to 5 and" -> "2 to 5, 7 and"; "5 and 7 with" -> "7 and 18 with"
- WORLD-273 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-276 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-278 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 18 has"
- WORLD-279 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 18 lacks"
- WORLD-358 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-359 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 18 has"
- WORLD-360 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 18 lacks"
- WORLD-361 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 18 manifest"
- WORLD-381 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-382 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-383 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7 has" -> "7 and 18 has"
- WORLD-384 [x]: "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 18 lacks"
- WORLD-385 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 18 manifest"
- WORLD-423 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-424 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-425 [ ]: "`rules_version` is neither 5" -> "`rules_version` is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 has" -> "5, 7 and 18 has"
- WORLD-426 [ ]: "`rules_version` is 5 or" -> "`rules_version` is 5, 7 or"; "5 or 7 lacks" -> "7 or 18 lacks"
- WORLD-427 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 has" -> "7 or 18 has"
- WORLD-429 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and" -> "7 or 18, and"
- WORLD-280 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 and" -> "7 and 18 and"
- WORLD-313 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7." -> "7 and 18."
- WORLD-325 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, then" -> "7 or 18, then"
- WORLD-109 [x]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and," -> "7 or 18, and,"; "it is 7, that" -> "it is 7 or 18, and, in place of W8, W23 where it is 18, that"
- WORLD-113 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 18, if"
- WORLD-120 [x]: "If the" -> "Where the manifest's rules version is 17 or lower, if the"
- WORLD-121 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 18, if"
- WORLD-127 [x]: "version is not 7," -> "version is neither 7"; "is not 7, if" -> "is neither 7 nor 18, if"
- WORLD-128 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if," -> "of 5, 7 and 18, if,"
- WORLD-223 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 18, `world::check`"
- WORLD-225 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, when" -> "of 5, 7 and 18, when"
- WORLD-281 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 is" -> "7 or 18 is"
- WORLD-282 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-283 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 18, the"
- WORLD-284 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 18, a"
- WORLD-286 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 18, `world::check`"
- WORLD-388 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7, a" -> "7 or 18, a"
- WORLD-389 [x]: "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7, where" -> "7 and 18, where"
- WORLD-437 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 18, if"
- WORLD-438 [ ]: "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 18, if"
- WORLD-439 [ ]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 18, `world::check`"
- WORLD-312 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 18, `world::check`"
- WORLD-132 [x]: "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, or" -> "7 and 18, or"
- WORLD-150 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 18, `payments`"
- WORLD-151 [x]: "When `world::mutate`" -> "Where the base stream's rules version is 17 or lower, when `world::mutate`"
- WORLD-287 [x]: "but 5, in" -> "but 5, 7 and 18, in"
- WORLD-289 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 18, `world::mutate`"
- WORLD-445 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 18, `world::mutate`"
- WORLD-364 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 base" -> "7 or 18 base"
- WORLD-394 [x]: "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 base" -> "7 or 18 base"
- WORLD-447 [ ]: "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 base" -> "7 or 18 base"
- WORLD-164 [x]: "9 at version 7)" -> "9 at versions 7"; "at version 7) and" -> "at versions 7 and 18) and"
- WORLD-191 [x]: "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 and" -> "5, 7 and 18 and"
- WORLD-194 [x]: "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 18, `payments`"
- WORLD-469 [ ]: "version than 7, an" -> "version than 7 and 18, an"
- WORLD-470 [ ]: "version 7 have" -> "version 7 or 18 have"
- WORLD-471 [ ]: "version 7 have" -> "version 7 or 18 have"
- WORLD-472 [ ]: "version 7 whose" -> "version 7 or 18 whose"
- WORLD-503 [ ]: "version is 7, the" -> "version is 7 or 18, the"
- WORLD-504 [ ]: "version is 7, the" -> "version is 7 or 18, the"
- WORLD-506 [ ]: "`rules_version` is not 7" -> "`rules_version` is neither 7"; "not 7 has" -> "neither 7 nor 18 has"
- WORLD-507 [ ]: "is 7 lacks" -> "is 7 or 18 lacks"
- WORLD-508 [ ]: "version 7 has" -> "version 7 or 18 has"
- WORLD-510 [ ]: "version is 7, and" -> "version is 7 or 18, and"
- WORLD-511 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-512 [ ]: "version is 7, if" -> "version is 7 or 18, if"
- WORLD-513 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-514 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-515 [ ]: "version is 7, when" -> "version is 7 or 18, when"
- WORLD-516 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-517 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-518 [ ]: "version is 7, `world::check`" -> "version is 7 or 18, `world::check`"
- WORLD-519 [ ]: "version is 7, if" -> "version is 7 or 18, if"
- WORLD-520 [ ]: "version is 7, if" -> "version is 7 or 18, if"
- WORLD-521 [ ]: "version is not 7," -> "version is neither 7"; "is not 7, `world::check`" -> "is neither 7 nor 18, `world::check`"
- WORLD-524 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 18, `world::mutate`"
- WORLD-526 [ ]: "version 7 base" -> "version 7 or 18 base"
- WORLD-527 [ ]: "rules version 7, `world::mutate`" -> "rules version 7 or 18, `world::mutate`"
- WORLD-548 [ ]: "is 7 and" -> "is 7 or 18 and"
