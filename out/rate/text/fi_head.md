# A second rate with payment allocation: for the inspector

Planned as rules version 16; every text but one paragraph of the design calls the number `RV`. Branch `cc/rate-text`, base `cc/v8-text` at `0b46ff5a`, head `HEAD_HERE`, not pushed. Worktree `/home/julian/Projects/nanocrick-rate-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/second-rate/`. Source: `cc/sk-second-rate` at `11405646`, with the rulings of `out/rate/RULINGS-RATE.md`. Versions 6 and 9 to 15 are not under this text, and version 8 was not inspected when it was written.

Read in this order: `rules/second-rate-design.md`, `rules/second-rate-examples.md` (T1, T3, T5, T8, T9, T17, T20, T21, T23, T25, T30), `rules/second-rate-specs.md`, `decisions/second-rate.md`; then engine §13, world §17, proof §19; then the shared text (below). `NOTES.md` in this folder has the hand work.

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

RESULTS_HERE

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
- "`OFFERS` is not 1" bounds 40 lines of version 8 and below. It stays right whatever number the version gets.
- **When merchant refunds and disputes land:** `S`, `O` and VA1 are read less their amounts, for each balance.

## For the builders

Rust tests that read a file changed here, found by a search; I ran none:

- `tests/proof-core/versions.rs:602` reads `world/world-specs.md` and asks that every line with "scale `release`" has an ignored test. No line with these words was added.
- `tests/proof-errors.rs:162` reads the table after "The suite must be able to fail." in `proof/proof-design.md`. That passage was not touched.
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

