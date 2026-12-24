# Inspection: payments delta of the world leaf (`980cbd5..HEAD`, NC-GYM-CARD-WORLD)

Worktree `~/projects/nanocrick-cy-payments`, read 2026-12-24 00:30 to 00:45. World, rules and proof files as of `4c0e570`;
the engine leaf moved to `9ef7fc8` while I read, and I used that. Short ids drop `NC-GYM-CARD-WORLD-`.
Design read whole, all 309 lines read. "My model" is a Python generator that I wrote from the text alone (scratch path at the end).

**72 new lines (238 to 309), 28 reworded (239, 240, 242, 245, 275 and 280 are new, not reworded). 0 BLOCKING, 14 NON-BLOCKING, 4 FORKS.** Settle fork F1 before the build: a pinned digest (248) depends on it.

- **(a)** I found no place where a version 1 byte changes. My model gives the §6.1 manifest byte for byte and the
  reference stream's pinned digest `261be291…`. I did not reproduce the third digest (mutated reference stream); see "Answers".
- **(c)** The payment text was enough to write a generator without a guess. Values for comparison are under "Answers".

## BLOCKING
None.

## NON-BLOCKING

1. **Implicit scoping, 251, 252, 256 to 272.** The specs preamble now says "A line that names no rules version holds for both."
   Read that way, 257 ("When a statement of an account with ... `full` ... has a new balance above 0, `world::generate` shall make
   the payment amount ...") binds version 1, where 249 forbids a payment, 250 forbids asking for a statement, and `payer_classes`
   does not exist (242, 274). 249 and 250 win, so no byte is in doubt, but these are the unscoped lines you asked for in (a).
   *Fix:* one sentence under "Cardholder payments": "The lines from 251 to 272 hold where the rules version is 2."
2. **Cost and place of the tests of 307 and 308.** Both need a complete `year` from the real oracle: 366 days, 8,785 TICKs,
   252,812 requests in my model. The files of an earlier version 1 year run (`scratch/verify-year`) are stamped 23:47
   (`command.lock`) and 23:49 (`ingress.bin`), so about two minutes for generation; I do not know the build profile. §13 item 1
   leaves the model's cost open. The lines do not say whether the ordinary test run carries this.
   *Fix:* name the test as one run on request, or at the proof leaf's scale `long`.
3. **308 cannot be read from the oracle's answers.** `Outcome` (proof §9.1) has `egress`, `dead_letter` and `checkpoint`, no response
   code. A test must decode `response` = 2 from the APPROVAL slots of `Model::slots`; one call after the last record is enough,
   because responses are final. *Fix:* say so in the line.
4. **309 (and 251, 252) are not observable through §11.** Neither the manifest nor the stream names an account's behaviour. A test has
   to draw concern 10 again, or sit inside the module. *Fix:* state 309 as "the first draw of the `PAYER` stream gives each of the
   seven behaviours for at least one account".
5. **271 is not exercised by any named set.** §4.6 says that "a late payment that is overtaken by the next statement's payment has the
   higher number". With `payment_late_max_days = 10` this cannot happen: the late day is at most 36 days after the closing day, and a
   late payer's next payment is at least a month after this one's due day. My model finds 0 cases in `payments` and in `year`. An
   implementation that numbers payments when they are decided passes 247 and 248. In 2028 the first cases appear at a value of 30
   (1,500 late payers, January to April, 4 seeds: 0 cases at 29, 4 at 30, 14 at 31).
   *Fix:* ask in 271 or §2.4 for a test with `payment_late_max_days = 31`.
6. **272, middle clause.** Order "by the closing day of the statement they answer" needs two payments of one account, from two
   statements, in one millisecond. The four edge instants of two consecutive statements never coincide, so it takes a chance hit of
   1 in millions at a late bound of 30 or more. I can name no practical test through `generate`. *Fix:* test the order key directly.
7. **What a wrong model can give is only half refused (254).** `generate_with` takes any model. Not covered:
   - a new balance near the largest `i64`: `b + 1 + below(...)` in 263 overflows before `MAX_AMOUNT` bounds it;
   - a due day far in the future: day to milliseconds to nanoseconds overflows `u64`;
   - balance above 0 with minimum 0: 258 gives a payment of 0 cents, and 260 gives "one cent less" than 0.

   With the real oracle none is reachable (balance below 2^43, due day 23 to 26 days after closing). Neither design nor lines state the
   widths. *Fix:* extend 254 to "a due day outside 22 to 31 days after the closing day, or a minimum payment outside `1 ..= min(b,
   MAX_AMOUNT)` for a new balance `b` above 0", and form 263's sum in a width that holds it.
8. **Largest payment number.** No line says why `payment_number` cannot run past 65,534. It holds: at most two payments per
   statement and 121 calendar months in 3,660 days, so at most 242 payments. *Fix:* one sentence in §4.6.
9. **123, "or its `issuer` is not `1 + (account mod issuers)`".** Grepped alone, "its" is any leg's. `ACCOUNT_OPEN` and `PAYMENT` have no
   issuer, and zeros where it would stand. Read literally, every payment breaks W11, against 106. *Fix:* "or the `issuer` of such a leg".
10. **No kind promises a payment on a slot that is no LEDGER slot.** Kinds 14 and 15 draw from any message. In the set `payments` 64 of
    3,021 messages are payments, so `hostile-payments` most likely never does it. The decision row "Mutation kinds for payments" gives
    exactly this reason for kinds of their own. Proof §9.3 covers `domain_id` 1 by hand. *Fix:* a kind for it, or a sentence that points there.
11. **280 against `WorldParams::validate`.** The reader must accept `rules_version = 3`, and `validate` refuses `Unknown`. Today's
    reader calls `params.validate()`. Today's `check` builds `RunConstants` and turns a refusal into 65; once `RunParams` carries `R`,
    `new` refuses 3 (engine §5.1), and `check` would fail on a manifest that 108 has it judge. *Fix:* say in §11 that the reader applies §2.3 without its first rule, and in §7.1 that `check` judges a
    version it does not know by the kinds and the id plan of version 1.
12. **§6.1, "`format` is 1 and changes with this grammar".** The delta changes the grammar and keeps `format = 1` (decision row "Manifest
    text of version 2"). *Fix:* "changes when a version 1 or version 2 text would read differently".
13. **Coverage.** Design statements without a line: accounts are asked "in account order" (§4.6; see F3); a payment's `timestamp_ns` is
    its millisecond times 1,000,000 (§4.3; 270 lists the other fields); `validate` refuses an unknown version (§11; 305 names only
    `generate`). Lines without a basis: none.
14. **House rule H57.** The leaf never names it. Its list holds H57's five behaviours and adds `short` and `over`, with the reason given in §12.
    If adoption is meant to be traceable, the citation is missing.

## FORKS (both readings, no choice made)

| Id | Line | Reading 1 | Reading 2 | Smallest input |
|---|---|---|---|---|
| F1 | 291, §8.3 kind 35: "a payment whose account has a later payment in the base" | later in the stream | with a later timestamp, as kind 5 says in so many words | an account whose only two payments are the halves of a split: one target or none. In the set `payments`: 33 targets, or 19 when the next payment must have a later timestamp. The first draw is `below(E)`, so the digest of 248 differs |
| F2 | 244, §11 `set`: "a payment setting while the rules version is 1" | an unknown version refuses it with 64 too, since there is nowhere to store it | only version 1 refuses; for an unknown version the call returns `Ok` and stores nothing | `rules = Rules::of(3)`, `set("payment_stop_max", "1")` |
| F3 | 253: "shall call `last_statement` ... once for that account before it pushes another record" | in ascending account order (§4.6) | in any order | two accounts with one cycle day and a model that logs its calls, or that gives both a wrong statement: which one the message names |
| F4 | 258: "the statement's minimum payment" | as given | bounded by `MAX_AMOUNT`, as §4.6 step 1 says of every amount | a test model that gives `minimum_due` = 100,000,000 |

F2 to F4 cannot be seen in a stream made with the real oracle.

## Answers to the dispatch

**(a) Version 1, place by place.**
- *Manifest.* The §6.1 example is the same text in both revisions (equal SHA-256). 091, 219, 273, 274, 276 to 279 and 303 add lines at version 2 only.
- *Draws.* The rows of concerns 1 to 9 are unchanged. 10 and 11 have their own keys, and keyed streams cannot shift one another.
- *Order.* 065 and 068 add a rank that is empty at version 1.
- *Mutations.* Of the rows 1 to 33 only row 13 was reworded, and it still offers 5 at version 1; 164 agrees. 165 adds a remark. 289 is scoped to version 2.
- *Checker.* 113, 121, 128, 191, 223 and 225 reduce to the old text; 286 silences W17 and W18.
- *What does change at version 1, but is no stream byte.* The set `year` is another world now. `--world year --rules-version 1` gives a
  version 1 year with the new population, not the old one. No line pins the old year.
- *Tests of version 1 that the new lines overturn:* `src/world/mutate/tests.rs` 957 and 1135 (`m.rules_version = 2`),
  `src/run/inputs/tests.rs` 200 to 202, `tests/wire.rs` 324, `tests/world-params.rs` 1251, and each `Manifest { rules_version: … }` literal.

**(b) One source.** Consistent on every path I tried:

| Input | Result |
|---|---|
| `--rules-version 3` | 64 (PROOF-577, 243) |
| payment setting at version 1 | 64, version unchanged (244, 306) |
| `set("rules_version", …)` | 64 (201) |
| manifest of version 2 without its lines / version 1 or 3 with them | 65 (279 / 278) |
| manifest of version 0 or 3 with the lines of version 1 | parses (280); `generate` 64 when it stands in the target (085), `mutate` 65 (132), engine `CARD-E-MANIFEST` |
| the same, of kind `mutated` | 65: `mutation_kinds(3)` is empty (217) |
| a value that does not parse, `02`, or above `u32` | 65 (097) |
| built in code | no contradictory value exists; `to_bytes` and `identity` are defined for all (303) |

**(c) Payments.** Draw order, truncation, ties, the cut-off, zero balances and the count lines are all stated, and there is no float.
Values of my model for the default seed, to compare with the first implementation and not to copy into the repository unverified:

| Set | Records | Payments / beyond range | Approved of requests | `ingress_sha256` | Identity |
|---|---|---|---|---|---|
| `payments` | 5,216 | 64 / 25 | 1,219 of 1,730 | `0732c50641e1b074e8ab4a6c7483427a39263881f728d51714d027cf109348fe` | `34eb642fac1465e372dfe195800d81707992c998ff10033d795ea827d8f4d6eb` |
| `year` | 766,032 | 11,807 / 763 | 239,448 of 252,812 | `8d7acb5273865d216ad169a41e2a7d652e1e07bf44372b5a465bc425dc20393e` | `a686316cba6b7b085fd84e108d4c0b53ba086136f3d667fbc24b72a9f10c3378` |

245 (attempts equal at both versions) and 246 (32 against 50 accounts) held in the model on `payments`.

**(d) Kinds 34 to 45.** I applied each kind alone to every eligible target of `payments` (31 to 64 targets a kind, 33 for kind 35), with
every offer of 38 and 40, the two extremes of 36 and one other account for 39. Every property in the "Breaks" column was broken each
time. By reading, the counts 1 and 3 that the proof leaf asks for always find targets. Too few targets, or none, is 64 (133), after base
and target directory have been judged (288). The bounds 65,518 and 65,491 are right, and 43 × 99,999,999 exceeds 2^32.
Hostile cases: all of the dispatch's list have a kind except the non-LEDGER slot (item 10).

**(e) The sets.**
- `payments`: the dates alone give every account two closes, and a third to cycle days 5 and 6. That such accounts exist is a matter of
  the seed; with the default 14 of 32 have three. Payments in the last window of a due day: 9, in the first window after it: 9; around the
  next cut: 6 and 3. Due tests: 4 find exactly the minimum, 12 less, 24 nothing. One statement shows a credit balance. At the end 27
  marks stand on statements and 9 on ledgers. 29 February lies in the range, but no payment falls on it. No world line demands any of
  this; the floor is the proof leaf's, and 238 and 247 pin the set that meets it.
- `year`: 94.7% approved (307 holds), 107 to 1,547 `DECLINED_FUNDS` a month (308 holds), 12 to 664 accounts a behaviour (309 holds).
  Seeds 0, 1 and 2 give 93.7% to 94.1%, so 307 is not tuned to one seed. The busiest account makes 834 requests, against `N = 2048`.

**(f) Arithmetic.** Items 7 and 8. Nothing can wrap in a stream made with the real oracle.

**Interfaces.** `StatementAsked` against the oracle's `LastStatement`, `Params.rules_version`, `mutation_kinds(1|2)`, `WorldParams::lines`
in the directory name, `Manifest::rules_version()` and `wire::payment`: they agree. The engine table still had a field `rules_version`
at `4c0e570`; `9ef7fc8` corrected it.

**Build order.** 222, 232, 247, 248, 307 and 308 need the finished version 2 oracle. All other lines can be tested with a stub model.

## Checked and found right
309 ids, unique, no gap, all `[ ]`, house form kept. No performance number, no real bank or brand. The payer weights of `year` sum to 100.
The bound of 22 lead weights keeps every payment after its cut. The effects that §8.3 claims for 34 to 37, 39 and 41 to 45 follow from rules §5.6 and §3.4.

## Where I looked hardest, and what I did not check
Hardest: version 1 equivalence, the draw order of concern 11, the "Breaks" column. Not checked: the digest of the mutated reference stream
(I did not model kinds 1 to 33), a mix of all 45 kinds, and version 1 lines the delta left alone except where a new line touches them.
My model covers well-formed streams only. No cargo command was run.
Scratch: `~/projects/card-year-run/scratch/pay-world-ears/` (`w.py` generator, `mut.py` kinds and floor, `seeds.py`).
