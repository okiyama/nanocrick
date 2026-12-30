# A second rate with payment allocation: for the inspector

Planned as rules version 16; every text but one paragraph of the design calls the number `RV`. Branch `cc/rate-text`, base `cc/v8-text` at `0b46ff5a`, head `57f830b2`, not pushed. Worktree `/home/julian/Projects/nanocrick-rate-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/second-rate/`. Source: `cc/sk-second-rate` at `11405646`, with the rulings of `out/rate/RULINGS-RATE.md`. Versions 6 and 9 to 15 are not under this text, and version 8 was not inspected when it was written.

Read in this order: `rules/second-rate-design.md`, `rules/second-rate-examples.md` (T1, T3, T5, T8, T9, T15, T17, T20, T21, T23, T25, T30), `rules/second-rate-specs.md`, `decisions/second-rate.md`; then engine §13, world §17, proof §19; then the shared text (below). `NOTES.md` in this folder has the hand work.

## Where the division leaves the regulation, and against whom

In a well-formed stream I found no departure from the words of 1026.53, over 22 accounts worked by hand (`NOTES.md` §1). In four cases the cardholder is worse off than under another reading. The first two are departures, and they need a missing TICK.

1. **A payment on the first day of the last two cycles, with no TICK between the cut and the payment.** 20,000 standard and 50,000 deferred on the statement, 22,500 paid. The step credits before it closes the older cycle, so 20,000 go to the standard part. 1026.53(b)(1)(i) wants all of it on the offer. Design §14.1.
2. **A statement cut so late that it is due after the offer ends.** Comment 53(b)-2 does not count its cycle, so the turn should have begun a cycle earlier. Nobody can know that when the turn begins.
3. **A purchase of the offer that posts in the last two cycles** is on no statement, and a payment covers the standard part of the statement before it (T23: 10,000 to the standard part while 8,000 of the offer are left). Read by the balances of the day of crediting, the offer would get it all. Comment 53-2 allows the statement's balances. It can cost the whole accrued interest, and it happens in ordinary streams.
4. **The minimum goes to the lower rate first.** Outside the section (comment 53-1), and the least favourable order by rate that it allows. T3: who pays exactly the standard part of 20,000 has 2,500 of it left and loses its grace.

Beside the division: a purchase requested on the evening before the window whose amount arrives in it gets no offer (comment 55(b)-4 would date it by the amount); and a step that closes `end_day` late counts what the offer posted since as left on it (T26), which can only happen with a missing TICK.

## Changed against the source, and why

- **The days of an offer are epoch days**, not days of the run: they are compared with `closing_day`.
- **OFFER_STATEMENT has `status` and `flags` in bytes 40 and 41**, after five sums of eight bytes. The source gave no offsets.
- **The first OFFER_STATEMENT belongs to the closing day before the window.** A step after midnight can post a purchase of the first day before it cuts the statement of the day before. The balance is then on that statement, and without the slot nothing says which part of it is the offer's.
- **A credit goes to the offer's debits first in the last two cycles.** The source sent it to the dearer debit always. It is money that was not used, and 1026.53(b) wants such money on the deferred balance there.
- **What one balance has below 0 on a day that a late step closes counts against the other** (T25). With a floor for each, an account would bear interest on days on which it owes nothing.
- **VA4 is one statement about one amount**, not a line for each mark: a table that says the minimum was missed and the whole statement was covered is wrong, and three single lines accept it.
- **VI2 and VI3 of version 8 are taken up in VA4**, VI5 in VA5, as the source foresaw.
- The decision has no open questions and no draft marks. Refunds, disputes and returned payments stand in the design as needs (§12).

## What reading the sources changed

Read by me as text, issue 2026-12-22, the hashes of `card-year-design.md` §8.2: 1026.7, .9, .12, .13, .14, .16, .52, .53, .54, .55 with their comments in Supplement I, and beside them the bulletin of 2014 and the passages of the report of 2017 on grace and deferred interest. **I did not open the five cardholder agreements**; the design says so and quotes the decision for them.

- Comment 53(b)-2 is where case 2 above comes from. The source did not have it.
- 1026.52(b)(2)(i)(A) caps the fee at the minimum that was missed. With accrued interest in the minimum the cap is higher, and nothing forbids it (design §6.9).
- Comments 7(b)-1.ii and -1.iii want a deferred balance and its accrued interest under names of their own. The text of a statement follows them (design §8).
- 1026.55(b)(3)(iii) carries the plain sentence that no run shows protected balances (design §3; `OFFER-007`).

## What was run

Python 3 in the worktree, 30 December, nothing locked. Commands in `gym/card-year/third-model/second-rate/`.

| Command | Result |
|---|---|
| `rate_check.py examples` | 34 of 34 examples on both models, 2,416 hand-worked values each; 29 of them are streams |
| `rate_check.py raised` | 2377 numbers raised by one and rows taken out; 0 not noticed |
| `rate_check.py compare 45 300`, `compare 45 345` | 134 streams, 0 differences, 0 violations; 74,246 records, 27,864 barriers, 1,040 single restarts, 53,228 in a row. 125 streams with offers, 5 at this version without, 4 at versions 3, 7 and 8. 901 statements with an offer. **Thin:** accrued interest was charged in 4 and decided a minimum in 3 |
| the late family alone, seeds 300 to 359 | 60 streams, 0 differences, 0 violations. Run by a scratch script, since that family got offers just out of range after the two runs above |
| `rate_check.py split` | 5,910 divisions agree cent by cent, in both models and by the conditions of VA1; one cent moved is always seen |
| `rate_check.py misreadings 40` | 56 of 56 planted misreadings show on a stream and break an example. 5 pass every invariant: two keep state beside the table and show only after a restart, three are wrong in a text only |
| `rate_check.py planted` | 22 images each give only the invariant wanted, or none where none is expected |
| `rate_check.py vectors` | 60 vectors, 22,506 records, 0 differences, both models |
| `rate_world.py` | `interest` at this version without offers has the records of version 8, 14,886. The set `offers`: 14,122 records, 24 offers, 12 of each kind; the 14 floors hold |
| `rate_world.py w24`, `attacks` | W24 holds for the 24 offers. Kinds 73, 74 and 77 dead-letter the offer at each of 8 accounts, 75 changes no table, 76 gives state 4. W24 breaks for 73, 75 and 76, W11 for 77 |
| `rate_prose.py` | 115 equations, the examples named, the wrong programs of design §10, 22 planted images, 59 mutant rows, 68 settings, 6 bounds, 95 bytes named in lines: 0 wrong. numbers raised in the equations: 419 not noticed 0 |
| `../interest/interest_prose.py` | still 0 wrong after my edits to the text of version 8 |

**What the runs found.** The first `compare 90 300` (112 streams, no difference between the models) gave one violation, and the text was wrong, not the models. `OFFER-103` asked every approval with a confirmed approval for a request in the window. A purchase that cleared first keeps what its clearing decided, whatever request comes later. The line now asks it only where `NO_APPROVAL` is clear; T15 has the case as approval 10. The two runs in the table are after the correction and include the stream that failed.

Three things about `misreadings`. It ran in two halves over 46 streams, before the late family existed and with the judge as it was before that correction. Two misreadings then showed on none of 406 streams ("each balance has its own floor", "five further cycles are accepted"). The late family was written for them, and they now show on 4 and 2 of 56. Four more are rare: 1 of 220 twice, 1 of 141, 1 of 46. The 56 were judged again on examples with the corrected judge, up to four each.

Scripts beside this page: `lines_check.py` (3,223 lines, 253 new; ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`; no marker of an old line changed; no network named in a specs file) and `sections_check.py` (it reports one of 313 references, "§14.1 there" in proof §19.5; it means the design of the second rate, and is right).

**Rust: not run.** The two tests that read a file changed here are named under "For the builders"; the inspector runs them.

## Claims to check

1. **VA1 leaves one division** while payments do not exceed the statement (design §9.1 has the argument; `rate_check.py split` asks 5,910 cases and moves one cent each way).
2. **VA1 does not decide where a surplus went.** VA5 does, with the ingress (T9; two rows of proof §19.4).
3. **`OFFERS = 0` is version 8 byte for byte for every stream**, and `OFFERS = 1` for every stream without an offer and without a record addressed behind version 8's table (`OFFER-003`, `OFFER-004`, T29).
4. **The order in a step**: debits, credit, payments, taking in (design §6.1). An offer never sees a purchase of its window before it is taken in.
5. **The turn is asked for at the start of the step** (design §6.3).
6. **Nothing but the OFFER slot brings a restart back** (design §9.3, T27, T28, `T17-aimed` in proof §19.6).
7. **Bounds** (design §5): `accrued_sum` below 9.9 × 10^15.
8. **The refusal**: `OFFER-005` and `ENGINE-RUN-245`, `-246` refuse every change of version from or to `RV`, beside `SWITCH-037` of the base.
9. **No Rust line of the engine is asked for.** Two of settlement's fields lie in zones of operators that write no OFFER slot (engine §13.1). LEDGER has had the same since version 8.

## Numbers taken

`RULES-OFFER` 001 to 120; `ENGINE-OPS` 097 to 102; `ENGINE-TICK` 053 to 059; `ENGINE-SETTLE` 098 to 100; `ENGINE-RUN` 240 to 246; `WORLD` 604 to 662; `PROOF` 1427 to 1477. World property W24, draw concerns 19 and 20, mutation kinds 73 to 77. House rules HR-A1 to HR-A14, invariants VA1 to VA7. Record kind 16, bit 4 of `APPROVAL.flags`, the two slot kinds. Response codes, reason codes and bytes of existing slots: none beyond the allotment.

All but the `RULES-OFFER` numbers are the next free ones **on my base**. Every version that lands under this one takes from the same rows, so expect to renumber them at the merge; the parts of each leaf stand in one section at its end, which makes that a search and replace.

**The number of the version** stands in design §1 and its title, and in `rate_a.py`. A check in `rate_prose.py` looks for it elsewhere.

## Forks taken, for Julian

The twenty questions of the draft are taken as it recommends. For each of these I took the reading that is cheaper to reverse, and it is my recommendation. The first four decide money or a mark.

1. **Accrued interest enters the next minimum in full.** T20: 30,000 bought, 2,500 paid each month, 15,000 left on the last day, 4,817 accrued. The next minimum is 5,015; the 2,500 that were enough before are short, and a late fee of 3,000 follows. Left out, the minimum is 2,500 and the payment is in time. No source settles it. Reversing: one term of a formula and one sentence on the statement.
2. **Grace for each balance by itself.** An account that carries an offer of 100,000 and pays its other purchases of 20,000 with the minimum on top pays no interest on them. By the practice of the 2014 bulletin it would pay from the day of each purchase. Reversing: two lines, no byte, and the result of most accounts with an offer.
3. **A credit used in the last two cycles goes to the offer first** (above). It decides whether accrued interest is charged when an account in credit buys in the last weeks. Reversing: one line.
4. **What is left at the end takes the grace of the standard balance.** The kinder reading. Reversing: one mark.
5. **A refused offer is refused for good, and no later one counts** (T31). Otherwise whether a second offer counts would depend on when the first was judged. Reversing: one state.
6. **An account at a rate of 0 has no offer**, deferred interest included, since no rate is lower. Reversing: one comparison.
7. **The settings of the generator are invented** (world §17.1).
8. **Interest accrued on goods that are returned** is not decided here, because no refund exists. Design §12 names the fork: with an example of the decision draft, 60,000 for 151 days, 5,957. The reading that gives it back is recommended there.

## What no check sees

Design §10 has the list. The ones a specialist should know: where a surplus went cannot be told from a table; whether the turn should have begun a cycle earlier cannot be known; and the texts of a statement are in no slot, so a wrong interest-free amount shows only in the text itself.

## Shared-file changes to revisit

All of them are made by one script, `shared_edits.py` with `parts/` in this folder, which reads the base and writes the worktree. After a merge the lists of versions are the places that conflict.

- `rules/rules-design.md`: header, §1, §2.1, §2.3, §3.2, §3.4, §4 (id kinds, APPROVAL `flags`), §6, §7, §10, §11, §12, §14, §16, §17. `rules/rules-specs.md` (note at the head and 5 lines), `rules/interest-design.md` (§3 and §11, one sentence each), `rules/interest-specs.md` (31 lines), `rules/approval-parts-specs.md` (4), `rules/approval-life-specs.md` (1).
- `card-year-design.md`: list of versions, path table, landing order, open question 2.
- `engine/engine-design.md`: §13 is new; lists of versions, `RULES_VERSIONS`, the order of refusals. `engine/engine-specs.md`: 11 lines.
- `world/world-design.md`: §17 is new; "Eight rules versions", the list of sets, §5.2, §6.1, §7.1, §9. `world/world-specs.md`: 104 lines, nearly all lists of versions.
- `proof/proof-design.md`: §19 is new; one row of §18.5 (1026.53 is not exercised *without offers*). `proof/proof-specs.md`: 12 lines.
- "`OFFERS` is not 1" bounds 46 lines of version 8 and below. It stays right whatever number the version gets.
- **When merchant refunds and disputes land:** `S`, `O` and VA1 are read less their amounts, for each balance.

## For the builders

Rust tests that read a file changed here, found by a search; I ran none:

- `tests/proof-core/versions.rs:606` reads `world/world-specs.md` and asks that every line with "scale `release`" has an ignored test. No line with these words was added.
- `tests/proof-errors.rs:164` reads the table after "The suite must be able to fail." in `proof/proof-design.md`. That passage was not touched.
- No other file under `tests/`, `src/` or `oracle/` opens a document of `docs/intent/gym/card-year/`.

Places that will need work when the version is built: `RULES_VERSIONS` and every list of known versions; the reader of the record kinds (16 is unknown today and stands in tests of unknown kinds, if they go that high); `slot_count` in the wire module, the manifest writer and `check`; the reserved bits of `APPROVAL.flags`; the last lines of `card-year run`.

## Not verified

- No Rust was written or run. The models were not compared with the Rust oracle.
- Both models, the judge and the examples come from one author. They are written two ways (one keeps balances and works out the division, the other keeps a list of debits and places cents), but a misreading that I share with myself is in both.
- `set_rules_version`, the manifest reader and the commands have no model. The digest of `offers` comes from the Python generator alone. The floor of `hostile-offers`, the floor of the kills and all run times were not computed.
- `T17-aimed` (proof §19.6): the sums at the survivors were read off model A at those barriers. No kill was made.
- The floors of the set `offers` hold, two of them by one case each (one cent left on the last day; accrued interest that decides a minimum). A change of the generator can empty them.
- Whether each mutant can be made in one place in Rust is for the lane that builds it.
- **Found on the base and left:** `WORLD-304` says that `Rules::of` gives `Unknown` for any number above 7, while `WORLD-562` gives version 8. It is `[x]`, so I did not touch it.


## The changed lines, before and after

No marker changed and no line was lost. A word of context stands on each side; `;` separates the places of one line.

### Rules

| Line | Mark | Before -> after |
|---|---|---|
| RULES-WIRE-124 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then the" -> "7, 8 and `RV`, then the" |
| RULES-WIRE-013 |   | "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or `RV`),"; "5, 7 or 8), in a" -> "7, 8 or `RV`), in a" |
| RULES-WIRE-030 | x | "The card year's" -> "Where the run parameter `OFFERS` is not 1, the card year's" |
| RULES-WIRE-072 | x | "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the" |
| RULES-WIRE-078 | x | "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the" |
| RULES-INTEREST-012 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-019 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-020 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-021 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-028 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-029 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-030 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-031 |   | "is 8 or higher, the card" -> "is 8 or higher and `OFFERS` is not 1, the card" |
| RULES-INTEREST-032 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-033 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-034 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-035 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-039 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-041 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-042 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-043 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-052 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-058 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-059 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-060 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-061 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-062 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-065 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-066 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-067 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-069 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-072 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-073 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-075 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-077 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-078 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-048 |   | "× C ..= slot_count − 1`) or differs" -> "× C ..= A × (2 + C + N)`) or differs" |
| RULES-LIFE-099 |   | "is 7 or higher, when a" -> "is 7 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-105 |   | "is 7 or higher, when a" -> "is 7 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-112 |   | "is 7 or higher, for an" -> "is 7 or higher and `OFFERS` is not 1, for an" |
| RULES-LIFE-008 | x | "is 4 or higher, the card" -> "is 4 or higher and `OFFERS` is not 1, the card" |

### Engine

| Line | Mark | Before -> after |
|---|---|---|
| ENGINE-RUN-144 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, `Options::apply_version` is" -> "7, 8 or `RV`, `Options::apply_version` is" |
| ENGINE-RUN-145 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then it" -> "7, 8 and `RV`, then it" |
| ENGINE-RUN-146 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then it" -> "7, 8 and `RV`, then it" |
| ENGINE-RUN-148 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then it" -> "7, 8 and `RV`, then it" |
| ENGINE-RUN-036 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then `start`" -> "7, 8 and `RV`, then `start`" |
| ENGINE-RUN-228 |   | "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or `RV`"; "`R` 7 or 8 and an" -> "7, 8 or `RV` and an" |
| ENGINE-RUN-229 |   | "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or `RV`"; "`R` 7 or 8 and `N`" -> "7, 8 or `RV` and `N`" |
| ENGINE-RUN-234 |   | "at rules versions 7 and 8" -> "at rules versions 7, 8 and `RV`"; "versions 7 and 8 and `None`" -> "7, 8 and `RV` and `None`" |
| ENGINE-OPS-091 |   | "is 8 or higher, the operators" -> "is 8 or higher and `OFFERS` is not 1, the operators" |
| ENGINE-TICK-044 |   | "is 8 or higher, when the" -> "is 8 or higher and `OFFERS` is not 1, when the" |
| ENGINE-TICK-045 |   | "is 8 or higher, `Settlement` shall" -> "is 8 or higher and `OFFERS` is not 1, `Settlement` shall" |

### World

| Line | Mark | Before -> after |
|---|---|---|
| WORLD-005 | x | "§2.5, §2.6, §2.7, §15.1 or §16.1" -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1"; "§2.7, §15.1 or §16.1 the broken" -> "§15.1, §16.1 or §17.1 the broken" |
| WORLD-007 | x | "If the parameters" -> "Where `offers_per_account` is not 1, if the parameters" |
| WORLD-243 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then it" -> "7, 8 and `RV`, then it" |
| WORLD-244 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, an unknown" -> "7, 8 and `RV`, an unknown" |
| WORLD-303 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, and none" -> "7, 8 or `RV`, and none"; "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, and neither" -> "7, 8 or `RV`, and neither"; "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, and none" -> "7, 8 or `RV`, and none" |
| WORLD-305 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then `world::generate`" -> "7, 8 and `RV`, then `world::generate`" |
| WORLD-344 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, an unknown" -> "7, 8 and `RV`, an unknown" |
| WORLD-345 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 parameters lies" -> "7, 8 or `RV` parameters lies" |
| WORLD-346 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 parameters whose" -> "7, 8 or `RV` parameters whose" |
| WORLD-374 | x | "than 4, 5, 7 and 8," -> "than 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, an unknown" -> "7, 8 and `RV`, an unknown" |
| WORLD-375 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or `RV`"; "5, 7 or 8 parameters lies" -> "7, 8 or `RV` parameters lies" |
| WORLD-376 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or `RV`"; "5, 7 or 8 parameters is" -> "7, 8 or `RV` parameters is" |
| WORLD-377 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or `RV`"; "5, 7 or 8 parameters whose" -> "7, 8 or `RV` parameters whose" |
| WORLD-409 |   | "version than 5, 7 and 8," -> "version than 5, 7, 8 and `RV`,"; "5, 7 and 8, an unknown" -> "7, 8 and `RV`, an unknown" |
| WORLD-410 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or `RV`"; "5, 7 or 8 have a" -> "7, 8 or `RV` have a" |
| WORLD-411 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or `RV`"; "5, 7 or 8 have a" -> "7, 8 or `RV` have a" |
| WORLD-412 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or `RV`"; "5, 7 or 8 whose `request_limit_permille`" -> "7, 8 or `RV` whose `request_limit_permille`" |
| WORLD-085 | x | "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or `RV`),"; "5, 7 or 8), or another" -> "7, 8 or `RV`), or another" |
| WORLD-088 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, and the" -> "7, 8 or `RV`, and the" |
| WORLD-091 | x | "2 to 5, 7 and 8" -> "2 to 5, 7, 8 and `RV`"; "5, 7 and 8 with the" -> "7, 8 and `RV` with the" |
| WORLD-100 | x | "The card year's" -> "Where `offers_per_account` is not 1, the card year's" |
| WORLD-216 | x | "§2.5, §2.6, §2.7, §15.1 or §16.1," -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1,"; "§2.7, §15.1 or §16.1, or parameters" -> "§15.1, §16.1 or §17.1, or parameters" |
| WORLD-273 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-276 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-278 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and `RV`"; "5, 7 and 8 has a" -> "7, 8 and `RV` has a" |
| WORLD-279 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 lacks a" -> "7, 8 or `RV` lacks a" |
| WORLD-358 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-359 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and `RV`"; "5, 7 and 8 has a" -> "7, 8 and `RV` has a" |
| WORLD-360 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 lacks the" -> "7, 8 or `RV` lacks the" |
| WORLD-361 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 manifest has" -> "7, 8 or `RV` manifest has" |
| WORLD-381 | x | "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-382 | x | "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-383 | x | "of 4, 5, 7 and 8" -> "of 4, 5, 7, 8 and `RV`"; "5, 7 and 8 has one" -> "7, 8 and `RV` has one" |
| WORLD-384 | x | "is 4, 5, 7 or 8" -> "is 4, 5, 7, 8 or `RV`"; "5, 7 or 8 lacks one" -> "7, 8 or `RV` lacks one" |
| WORLD-385 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or `RV`"; "5, 7 or 8 manifest has" -> "7, 8 or `RV` manifest has" |
| WORLD-423 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-424 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-425 |   | "none of 5, 7 and 8" -> "none of 5, 7, 8 and `RV`"; "5, 7 and 8 has a" -> "7, 8 and `RV` has a" |
| WORLD-426 |   | "`rules_version` is 5, 7 or 8" -> "`rules_version` is 5, 7, 8 or `RV`"; "5, 7 or 8 lacks a" -> "7, 8 or `RV` lacks a" |
| WORLD-427 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or `RV`"; "5, 7 or 8 has a" -> "7, 8 or `RV` has a" |
| WORLD-429 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, and none" -> "7, 8 or `RV`, and none" |
| WORLD-280 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and `RV`"; "5, 7 and 8 and nothing" -> "7, 8 and `RV` and nothing" |
| WORLD-313 | x | "3, 4, 5, 7 and 8." -> "3, 4, 5, 7, 8 and `RV`."; "5, 7 and 8." -> "7, 8 and `RV`." |
| WORLD-325 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, then the" -> "7, 8 or `RV`, then the" |
| WORLD-109 | x | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, and, in" -> "7, 8 or `RV`, and, in"; "where it is 7 or 8," -> "where it is 7, 8 or `RV`,"; "is 7 or 8, and W23 where" -> "7, 8 or `RV`, W23 where"; "where it is 8, that the" -> "where it is 8 or `RV`, and W24 where it is `RV`, that the" |
| WORLD-113 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, if a" -> "7, 8 and `RV`, if a" |
| WORLD-121 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, if a" -> "7, 8 and `RV`, if a" |
| WORLD-127 | x | "rules version is neither 7 nor 8, if the" -> "rules version is none of 7, 8 and `RV`, if the" |
| WORLD-128 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, if, in" -> "7, 8 and `RV`, if, in" |
| WORLD-223 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and `RV`, `world::check` shall" |
| WORLD-225 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, when the" -> "7, 8 and `RV`, when the" |
| WORLD-281 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 is not" -> "7, 8 or `RV` is not" |
| WORLD-282 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the manifest's" -> "7, 8 or `RV`, the manifest's" |
| WORLD-283 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, the `PAYMENT`" -> "7, 8 or `RV`, the `PAYMENT`" |
| WORLD-284 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or `RV`, a `PAYMENT`" |
| WORLD-285 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or `RV`, a `PAYMENT`" |
| WORLD-286 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and `RV`, `world::check` shall" |
| WORLD-388 | x | "version 4, 5, 7 or 8," -> "version 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, a `CLEARING`" -> "7, 8 or `RV`, a `CLEARING`" |
| WORLD-389 | x | "of 4, 5, 7 and 8," -> "of 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, where a" -> "7, 8 and `RV`, where a" |
| WORLD-437 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, if the" -> "7, 8 or `RV`, if the" |
| WORLD-438 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or `RV`,"; "5, 7 or 8, if a" -> "7, 8 or `RV`, if a" |
| WORLD-439 |   | "none of 5, 7 and 8," -> "none of 5, 7, 8 and `RV`,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and `RV`, `world::check` shall" |
| WORLD-312 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and `RV`, `world::check` shall" |
| WORLD-132 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, or the" -> "7, 8 and `RV`, or the" |
| WORLD-150 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, `payments` and" -> "7, 8 or `RV`, `payments` and" |
| WORLD-289 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or `RV`, `world::mutate` shall" |
| WORLD-445 |   | "rules version 5, 7 or 8," -> "rules version 5, 7, 8 or `RV`,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or `RV`, `world::mutate` shall" |
| WORLD-364 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 base unchanged" -> "7, 8 or `RV` base unchanged" |
| WORLD-394 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or `RV`"; "5, 7 or 8 base unchanged" -> "7, 8 or `RV` base unchanged" |
| WORLD-447 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or `RV`"; "5, 7 or 8 base unchanged" -> "7, 8 or `RV` base unchanged" |
| WORLD-191 | x | "none of 5, 7 and 8" -> "none of 5, 7, 8 and `RV`"; "5, 7 and 8 and the" -> "7, 8 and `RV` and the" |
| WORLD-194 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or `RV`,"; "5, 7 or 8, `payments` and" -> "7, 8 or `RV`, `payments` and" |
| WORLD-469 |   | "rules version than 7 and 8," -> "rules version than 7, 8 and `RV`,"; "than 7 and 8, an unknown" -> "7, 8 and `RV`, an unknown" |
| WORLD-470 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or `RV`"; "version 7 or 8 have a" -> "7, 8 or `RV` have a" |
| WORLD-471 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or `RV`"; "version 7 or 8 have an" -> "7, 8 or `RV` have an" |
| WORLD-472 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or `RV`"; "version 7 or 8 whose `split_permille`," -> "7, 8 or `RV` whose `split_permille`," |
| WORLD-503 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-504 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, the card" -> "7, 8 or `RV`, the card" |
| WORLD-506 |   | "whose `rules_version` is neither 7 nor 8 has" -> "whose `rules_version` is none of 7, 8 and"; "7 nor 8 has a" -> "of 7, 8 and `RV` has a" |
| WORLD-507 |   | "whose `rules_version` is 7 or 8" -> "whose `rules_version` is 7, 8 or `RV`"; "is 7 or 8 lacks a" -> "7, 8 or `RV` lacks a" |
| WORLD-508 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or `RV`"; "version 7 or 8 has a" -> "7, 8 or `RV` has a" |
| WORLD-510 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, and none" -> "7, 8 or `RV`, and none" |
| WORLD-516 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, `world::check` shall" -> "7, 8 or `RV`, `world::check` shall" |
| WORLD-517 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, `world::check` shall" -> "7, 8 or `RV`, `world::check` shall" |
| WORLD-518 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, `world::check` shall" -> "7, 8 or `RV`, `world::check` shall" |
| WORLD-519 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, if a" -> "7, 8 or `RV`, if a" |
| WORLD-520 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or `RV`,"; "is 7 or 8, if a" -> "7, 8 or `RV`, if a" |
| WORLD-521 |   | "rules version is neither 7 nor 8, `world::check` shall" -> "rules version is none of 7, 8 and `RV`, `world::check` shall" |
| WORLD-524 |   | "has rules version 7 or 8," -> "has rules version 7, 8 or `RV`,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or `RV`, `world::mutate` shall" |
| WORLD-526 |   | "a rules version 7 or 8" -> "a rules version 7, 8 or `RV`"; "version 7 or 8 base unchanged" -> "7, 8 or `RV` base unchanged" |
| WORLD-527 |   | "has rules version 7 or 8," -> "has rules version 7, 8 or `RV`,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or `RV`, `world::mutate` shall" |
| WORLD-558 |   | "rules version than 8, an unknown" -> "rules version than 8 and `RV`, an unknown" |
| WORLD-559 |   | "rules version 8 have in" -> "rules version 8 or `RV` have in" |
| WORLD-560 |   | "rules version 8 have a" -> "rules version 8 or `RV` have a" |
| WORLD-561 |   | "rules version 8 with one" -> "rules version 8 or `RV` with one" |
| WORLD-584 |   | "rules version is 8, the card" -> "rules version is 8 or `RV`, the card" |
| WORLD-585 |   | "whose `rules_version` is not 8 has" -> "whose `rules_version` is neither 8 nor"; "is not 8 has a" -> "is neither 8 nor `RV` has a" |
| WORLD-586 |   | "`rules_version` is 8 lacks a" -> "`rules_version` is 8 or `RV` lacks a" |
| WORLD-587 |   | "rules version 8 has an" -> "rules version 8 or `RV` has an" |
| WORLD-589 |   | "rules version is 8, and none" -> "rules version is 8 or `RV`, and none" |
| WORLD-590 |   | "rules version is 8, `world::check` shall" -> "rules version is 8 or `RV`, `world::check` shall" |
| WORLD-591 |   | "rules version is 8, if the" -> "rules version is 8 or `RV`, if the" |
| WORLD-592 |   | "rules version is not 8, `world::check` shall" -> "rules version is neither 8 nor `RV`, `world::check` shall" |
| WORLD-596 |   | "rules version 8 base unchanged" -> "rules version 8 or `RV` base unchanged" |

### Proof

| Line | Mark | Before -> after |
|---|---|---|
| PROOF-575 |   | "3, 4, 5, 7 or 8." -> "3, 4, 5, 7, 8 or `RV`."; "5, 7 or 8." -> "7, 8 or `RV`." |
| PROOF-577 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then `card-year`" -> "7, 8 and `RV`, then `card-year`" |
| PROOF-646 |   | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or `RV`"; "5, 7 or 8 and is" -> "7, 8 or `RV` and is" |
| PROOF-666 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, also one" -> "7, 8 and `RV`, also one" |
| PROOF-597 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and `RV`,"; "5, 7 and 8, then it" -> "7, 8 and `RV`, then it" |
| PROOF-1319 |   | "rules version than 7 and 8," -> "rules version than 7, 8 and `RV`,"; "than 7 and 8, whatever stream" -> "7, 8 and `RV`, whatever stream" |
| PROOF-1375 |   | "rules version than 8, whatever stream" -> "rules version than 8 and `RV`, whatever stream" |
| PROOF-1377 |   | "is 8 or higher, `card-year report" -> "is 8 or higher and `offers_per_account` is not 1, `card-year report" |
| PROOF-1378 |   | "is 8 or higher, `card-year report" -> "is 8 or higher and `offers_per_account` is not 1, `card-year report" |
| PROOF-1395 |   | "is 8 or higher, when the" -> "is 8 or higher and `offers_per_account` is not 1, when the" |
| PROOF-1396 |   | "is 8 or higher, when the" -> "is 8 or higher and `offers_per_account` is not 1, when the" |
| PROOF-1398 |   | "is 8 or higher, the invariant" -> "is 8 or higher and `offers_per_account` is not 1, the invariant" |
