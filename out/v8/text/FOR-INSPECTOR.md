# Rules version 8, interest: for the inspector

Branch `cc/v8-text`, base `cc/v7-text` at `8836746e`, head `0b46ff5a`, then a fix round to `01e71e5e` (last section), not pushed. Worktree `/home/julian/Projects/nanocrick-v8-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/interest/`. Source: `origin/claude/sk-interest` at `28933484`. Version 6 (stand-in) is not under this text, and version 7 was not inspected when it was written.

Read in this order: `rules/interest-design.md`, `rules/interest-examples.md` (E1, E4, E7, E10, E24, E25, E32, E48, E53 to E68), `rules/interest-specs.md`, `decisions/interest.md`; then engine §12, world §16, proof §18; then the shared text (below).

## Where my reading differs

**From the provisional text.**

1. It breaks under clearing in parts, as the ruling said, in both directions: it misses a second part, and its recount dates all of `posted` by the last part. Version 8 takes the amount a step added, and the recount takes days from the ingress. With one more thing: under parts a step can both bring a fresh part and find an earlier one owed, so "the approval's whole `posted` is fresh" is wrong too (E58).
2. Its recount judged cut statements of well-formed streams only. VI5 judges the running sum too, in any stream.
3. It had no example of a December statement that is cut in January. The closing day decides the year, in both texts; E67 shows it.

**From the rulings page.** Nothing contradicts it. One sentence of `RULINGS-LIST.md` 3.1 needs care: the minimum of 1% plus interest keeps the *warning* of 1026.7(b)(12)(ii) from falling due. The *estimates* of (b)(12) are asked for at every version, interest or not; the exemption is for cycles whose minimum pays the whole balance, among others. The design says that they are left out.

**What the outside sources changed.** Regulation Z was read as XML from the eCFR (issue of 2026-12-22): 1026.5, .6, .7, .10, .13, .14, .52, .53, .54, .55, .60 and Supplement I, those parts that the design cites. No value rests on a source where its words do not carry it: method, 365 days, truncation and the condition of grace are house rules (HR-I1 to HR-I8). New against the source text: 1026.6 (terms at opening) is cited, and 1026.55(b)(2) and (3) name what a variable rate would be. 1026.9 and 1026.11 were **not opened**: 1026.9 is not cited, and 1026.11(a) is taken from `decisions/regulation-z-gaps.md`. In the further documents of `out/vfinal/SOURCES.md` nothing changes a value: the network rules speak of a cardholder's interest rate only for the Europe Region (6.2), and the three threshold notices keep the disclosure amount for a *minimum interest charge* at $1.00 through 2027; version 8 has no such charge.

## What was run

Python 3 in the worktree, on 30 December, no lock. The laptop was last suspended until 11:06 (`journalctl -k`), before the first of these runs. Commands in `gym/card-year/third-model/interest/`.

| Command | Result |
|---|---|
| `interest_check.py examples` | both models equal the hand-worked values on 68 of 68 examples, 2,336 values each |
| `interest_check.py raised` | 1,853 numbers of the results raised by one, one at a time: 0 not noticed |
| `interest_check.py compare 400 1000` | 500 streams, 0 differences, 0 violated invariants; 194,081 records, 38,008 barriers, 5,700 single restarts, 71,610 restarts in a row, one after every barrier. 475 streams at version 8, 25 at versions 1 to 7. 95 pairs at versions 7 and 8 with rates of 0 agree but for the claimed bytes. 2,112 statements: 399 with interest, 274 that lose grace, 102 that regain it |
| `interest_check.py misreadings 48` | 55 of 55 planted misreadings show on a stream and break at least one example. 7 pass every invariant. Two are rare: "the average is formed first and truncated" shows on 1 of the first 78 streams, "the year to date goes by the cut day" on 1 of the first 378 |
| `interest_check.py planted` | 16 of 16 planted images give only the invariant wanted, or none where none is expected |
| `interest_check.py vectors` | 110 vectors, 44,134 records, 0 differences, both models |
| `interest_world.py` | `parts` with version 8 and rates of 0 has the records of version 7, 8,210. The set `interest`: 14,886 records, 336 statements, 230 with interest; all twelve situations of its floor occur, the rarest 8 times; the busiest account has 275 requests of 512 |
| `interest_world.py attacks` | kinds 69 to 72 over the openings of eight accounts: 69 and 70 dead-letter the opening each time, 71 changes no table, 72 dead-letters nothing. 71 can break W23 as well, which the first text of the table missed; it is corrected |
| `interest_prose.py` | 105 equations, 68 examples, the table of wrong programs, the 16 planted images, the 55 mutant rows, 48 settings and 6 bounds agree with code and runs; 427 numbers of the equations raised by one: 0 not noticed |

`misreadings` ran in three processes over all 55, and again for the two rare ones; after it the sentences of five examples changed, no result and no model.

Scripts beside this page: `lines_check.py` (2,970 lines, 208 new; ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`; no marker of an old line changed; no network named in a specs file) and `sections_check.py` (265 section references in the added text, none to a missing section).

**Rust: not run.** Two tests of `proof-core` and `proof-errors` read a document of the design tree, and I changed both files:

- `tests/proof-errors.rs:164` reads the table under "The suite must be able to fail" in `proof-design.md`. That section is byte for byte the base's.
- `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` that contain "scale `release`" and wants an ignored test for each. There are two, as on the base; no new line has the words.

No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base. The inspector should run the two programs all the same.

## The conditions

| Condition | Where |
|---|---|
| A facet of its own | `INTEREST`-001 to -082, in `interest-specs.md` |
| An example that exposes the misreading of `STMT-120` | "The date to avoid interest is on every statement": E47 and E51 |
| The amount a step added; posting days from the ingress | `INTEREST`-020 to -031 and -075; E54 to E60 |
| More statements that regain grace | 182 of 990 statements in the vectors regain grace; the provisional vectors had three. In the random streams 102 of 2,112 |
| Parts: one cycle, two cycles, after the hold expired, reversal | E54, E55, E56, E57 |
| Late fee and its cap | E22, E25 against E66: 3,784 with interest, 2,825 without |
| Payments out of turn; expiry; request limit; a change in mid-year | E63 to E65; E56; E62; design §1 |
| 1026.53 not exercised; what a statement leaves out | design §3 and §7; `INTEREST`-064 |
| Needs of refunds, a second rate, disputes | design §11 |
| Sum equal to exact fractions; a restart in mid-cycle | proof §18.3, `PROOF-1416`; design §8.2, E68, proof §18.6 |

## Claims to check

1. **The order of a closed day** (design §6.1, `INTEREST`-019): the day's addition, then the test of the minimum with its late fee, then the full-balance test, then the close.
2. **The unpaid part** counts from the day of the cut to the due day, both included (E1, E4, E33). After a late cut the days before it are free.
3. **`max(0, …)` twice**: a day in credit adds 0 and never lowers the sum (E12).
4. **The recount (VI5) judges the running sum and every cut statement in any stream**, hostile ones included.
5. **Seven wrong programs pass every invariant** (design §9). Two keep state in memory and show only after a restart; five are wrong in a text only.
6. **Bounds** (design §5): the balance stays below 2^58 and the sum below 2^63 at 100% over 3,660 days; the product with the rate needs 128 bits.
7. **Version 7 and 8 at rates of 0** give one table but for the bytes that version 8 claims (`INTEREST`-003, E44).
8. **A run cannot change into or out of version 8.** `--apply-rules` with another version than the manifest's is refused. The line that refuses it is `SWITCH-037` of the base.

## Changed against the source, and why

- It stands on version 7. The source called itself version 4 and knew no expiry, limit, parts or lost payment.
- Numbers of the rulings: version 8, VI1 to VI6, HR-I, facet `INTEREST`.
- Both models are new, on top of version 7's two. `interest_a` follows the lines day by day; `interest_b` adds a balance times a run of days when something changes.
- V26 to V31 of the source are six invariants in five and one: VI1 to VI6 in the same order, with VI5 widened as said above.
- 57 of the 68 examples are streams; the source had E1 to E53. E54 to E68 are new.
- The decision document has no open questions and no draft marks. Text for engine, world and proof is written on the present leaves.

## Numbers taken

`RULES-INTEREST` 001 to 082; `ENGINE-OPS` 090 to 096; `ENGINE-TICK` 044 to 052; `ENGINE-SETTLE` 095 to 097; `ENGINE-RUN` 236 to 239; `WORLD` 554 to 603; `PROOF` 1374 to 1426. World property W23, draw concerns 17 and 18, mutation kinds 69 to 72. House rules HR-I1 to HR-I8. No number in `BREAKS.md`: no break was found. The base's concern 16 is left free.

**These collide with `cc/v6-text`**, which counted on from version 5: `OPS` 090 to 096 (it has 079 to 099), `TICK` 044 and 045, `PROOF` 1374 to 1377, as that branch stands at `415f7e68`. Versions 6 and 7 collide with each other as well (`WORLD` 465 on, W21, concerns, kinds). Whoever merges 6 under 7 renumbers one of them; mine can move freely.

**Bytes.** AUTH `6..8` `rate`; payload bytes `2..4` of `ACCOUNT_OPEN` (record bytes 66, 67); LEDGER `40..48` `interest_sum` and `57` `grace`; STATEMENT `56..64` `interest_sum`; `flags` bit 1 `NO_GRACE`. All free on the base and unused by `cc/v6-text`. STATEMENT is full now; LEDGER keeps `28..32` and `60..64`. The AUTH and LEDGER bytes are the ones the provisional text takes. APPROVAL `32..36` and byte 51 are untouched.

## Forks taken, for Julian

Each is the reading that is cheaper to reverse, and my recommendation.

1. **Version 8 is for a whole run.** Case: E1, 30,000 cents at 36.5%, never paid, and a change to version 8 on 15 January. Under version 8 from the start the statement of 1 February has 930,000 cent-days, 930 cents. If a sum began on the day of the change, it would have `30,000 × 18 = 540,000`, 540 cents. If the due day charged back to the cut, it would be 930, for 13 days on which the account was promised no interest. No text says which is right, and the opening has no rate. So no change is defined. Reversing costs a record that sets a rate and a rule for the open statement; nothing in version 8 has to move.
2. **A cycle that began charged is charged to its end**, also after the old balance is paid in full ("trailing interest"). E24: the balance of 33,450 is paid to the cent on 20 February, four days before it is due, and the next statement still has 602 cents, for 2 to 19 February. If payment in full brought grace back at once, it would have 0. The issuer in the regulation's own example does what version 8 does (comment 54(a)(1)-2.ii.A). The other rule needs a second sum of eight bytes, and LEDGER has no whole field left.
3. **Grace needs the whole new balance, with late fee and interest.** E11: 30,000 of 30,930 is paid, all but the interest. The account stays without grace, pays 266 on the next statement and is charged in the cycle after. If only purchases counted, that later cycle would be free. The regulation leaves the condition to the issuer (comment 54(a)(1)-1). Reversing means a second amount on the statement, which is full.
4. **The year to date adds the interest that was charged, statement by statement**, and the closing day decides the year. E67: 930 + 928 = 1,858. Dividing the sum of the year once gives 1,859, a cent that nobody was charged. Reversing is a change of text only.
5. **The statement shows the sum of the daily balances in cent-days**, not an average in dollars. The regulation's comment lists the sum among the accepted forms (7(b)(5)-4.i.C). A cardholder would find it odd. Reversing is a change of text only.
6. **A statement that was cut so late that its due day falls after the next close is never tested**, and its account keeps grace (E32: 30,000 unpaid, no interest in that cycle). The past-due mark does the same since version 2. It takes a gap in the TICKs; an ordinary run never has it.
7. **Rates of the generator are invented** (`rate_bands` in world §16.1). They are settings, so nothing depends on them.
8. **`matrix` and seeded kills over `interest` run from the scale `release` on**, at `fast` only the aimed kills of E54. If the merge gate has room, `matrix` could move up.

## Shared-file changes to revisit

- `rules/rules-design.md`: header, §1, §2.1, §2.3, §3.2, §3.4, §4.1, §4.3 to §4.5, §6.3 to §6.5, §7, §10, §11 (intro, HR-18, 21, 24, 27), §12, §14, §16, §17. In §6 two commas were missing in a sentence of the base and are set.
- `rules/rules-specs.md` (header and 19 lines), `rules/approval-parts-specs.md` (5), `rules/approval-parts-design.md` §11, `rules/mid-year-rule-specs.md` (3).
- `card-year-design.md` (path table, landing order, registry row 1026.6, open question 2); `decisions/regulation-z-gaps.md` (when it is reopened).
- `engine/engine-design.md` §12 is new; lists of versions elsewhere. `engine/engine-specs.md`: 15 lines.
- `world/world-design.md`: §16 is new; "Seven rules versions", the list of sets, the places that name accepted values. `world/world-specs.md`: 97 lines, nearly all lists of versions.
- `proof/proof-design.md`: §18 is new; first paragraph of §8, two rows of §13.2 (the claims not made). `proof/proof-specs.md`: 8 lines.
- **When version 6 comes under this text:** "3, 4, 5, 7 or 8" becomes "3 to 8" in all these lists; the refusals of `R = 6` go; "7 or lower" stays right.

## For the builders

Rust tests that will need a change (found by a search, so perhaps not all):

- An opening with a non-zero byte is refused for bytes 65 to 127: `oracle/tests/intake.rs:1055`, `tests/ops/edge.rs:196`, `src/wire/layout.rs:607` (reserved `1..64` of the payload). At version 8 bytes 2 and 3 of the payload are the rate.
- Reserved bytes 41 to 63 of STATEMENT: `src/wire/layout.rs:514`, `tests/wire.rs:1646`, `src/proof/check/tests.rs:649`, `oracle/src/settle/tests.rs:1704`.
- Lists of unknown versions: `src/world/mutate/tests/payments.rs:201` and `:495`, `src/world/mutate/tests.rs:225`, `:981` and `:1166`, `src/wire/record.rs:49` (versions of `PAYMENT`). None names 8 today.
- The text of a statement needs the image and the rate of the account: `card-year report statements`.

## Not verified

- No Rust was written, and no line of version 8 was tested against a program. The models were not compared with the Rust oracle.
- Both models, the examples and the checks come from one author. Their agreement is weaker evidence than two strangers would give.
- The digest of the set `interest` comes from the Python generator alone. The floor of `hostile-interest` (`PROOF-1386`), the floor of the kills (`PROOF-1391`) and all run times were not computed.
- `E54-aimed` (proof §18.6): the sums at the survivors were read off model A at those barriers. No kill was made.
- The 55 rows of mutants (proof §18.7) are the planted misreadings of the Python model, each shown to break the example it names. Whether a mutant can be made in one place in Rust is for the lane that builds it.
- Prose that `interest_prose.py` does not read was checked by reading only. I read the leaves of engine, world and proof for contradictions mainly at lines that name a version, a byte or an invariant.
- Version 7 may still change by its inspection. What version 8 takes from it is the amount a step adds, `C`, `N` at most 2,047 and the mutation kinds up to 68.
- The project declares no capability of this model for LID. Julian should look himself at forks 1 to 3, which decide money, and at whether each option of `decisions/interest.md` deserved its place.

## The changed lines, before and after

No marker changed and no line was lost. A word of context stands on each side; `;` separates the places of one line.

### Rules

| Line | Mark | Before -> after |
|---|---|---|
| RULES-LIFE-051 |   | "`R` is 7, if" -> "`R` is 7 or 8, if" |
| RULES-LIFE-056 |   | "`R` is 7, the" -> "`R` is 7 or 8, the" |
| RULES-LIFE-059 |   | "`R` is 7 or higher, the" -> "`R` is 7, the" |
| RULES-LIFE-072 |   | "`R` is 7 or higher, when" -> "`R` is 7, when" |
| RULES-LIFE-096 |   | "`R` is 7 or higher, when" -> "`R` is 7, when" |
| RULES-LIMIT-012 |   | "is 5 or higher," -> "is 5 to 7,"; "5 or higher, the" -> "5 to 7, the" |
| RULES-LIMIT-042 |   | "is 5 or higher," -> "is 5 to 7,"; "5 or higher, when" -> "5 to 7, when" |
| RULES-LIMIT-048 |   | "version 7 in" -> "version 7 or higher in"; "that `LIFE-113` gives them," -> "that `LIFE-113` and, in version 8 or higher, `INTEREST-077` give them," |
| RULES-WIRE-124 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| RULES-WIRE-013 |   | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), in" -> "7 or 8), in" |
| RULES-WIRE-023 | x | "(for 7 or" -> "(for 7 see `LIFE-059`, for 8 or"; "or higher see `LIFE-059`)." -> "or higher `INTEREST-018`)." |
| RULES-WIRE-039 | x | "The card" -> "Where the run parameter `R` is 7 or lower, the card" |
| RULES-WIRE-076 | x | "If a" -> "Where the run parameter `R` is 7 or lower, if a" |
| RULES-WIRE-083 | x | "`1 ..= 28`, for" -> "`1 ..= 28` and, where the run parameter `R` is 8 or higher, a `rate` of at most 10,000 (`INTEREST-005`), for" |
| RULES-WIRE-104 | x | "The card" -> "Where the run parameter `R` is 7 or lower, the card" |
| RULES-WIRE-105 | x | "The card" -> "Where the run parameter `R` is 7 or lower, the card" |
| RULES-WIRE-139 | x | "The card" -> "Where the run parameter `R` is 7 or lower, the card" |
| RULES-STMT-015 | x | "When a" -> "Where the run parameter `R` is 7 or lower, when a" |
| RULES-STMT-020 | x | "When a" -> "Where the run parameter `R` is 7 or lower, when a" |
| RULES-STMT-040 | x | "is 2 or higher," -> "is 2 to 7,"; "2 or higher, when" -> "2 to 7, when" |
| RULES-STMT-059 | x | "is 3 or higher," -> "is 3 to 7,"; "3 or higher, when" -> "3 to 7, when" |
| RULES-STMT-060 | x | "is 3 or higher," -> "is 3 to 7,"; "3 or higher, when" -> "3 to 7, when" |
| RULES-INV-002 |   | "When a" -> "Where the run parameter `R` is 7 or lower, when a" |
| RULES-INV-003 |   | "When a" -> "Where the run parameter `R` is 7 or lower, when a" |
| RULES-INV-013 |   | "When a" -> "Where the run parameter `R` is 7 or lower, when a"; "`R` is 7 or higher; where" -> "`R` is 7; where" |
| RULES-INV-030 |   | "is 2 or higher," -> "is 2 to 7,"; "2 or higher, when" -> "2 to 7, when" |
| RULES-INV-031 |   | "is 2 or higher," -> "is 2 to 7,"; "2 or higher, when" -> "2 to 7, when" |

### Engine

| Line | Mark | Before -> after |
|---|---|---|
| ENGINE-TICK-022 | x | "is 2 or higher," -> "is 2 to 7,"; "2 or higher, when" -> "2 to 7, when" |
| ENGINE-TICK-028 | x | "is 3 or higher," -> "is 3 to 7,"; "3 or higher, when" -> "3 to 7, when" |
| ENGINE-TICK-036 |   | "is 5 or higher," -> "is 5 to 7,"; "5 or higher, `Settlement`" -> "5 to 7, `Settlement`" |
| ENGINE-RUN-144 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `Options::apply_version`" -> "7 or 8, `Options::apply_version`" |
| ENGINE-RUN-145 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| ENGINE-RUN-146 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| ENGINE-RUN-148 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| ENGINE-RUN-036 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| ENGINE-OPS-080 |   | "`R` is 7 or higher, `card.edge`" -> "`R` is 7, `card.edge`" |
| ENGINE-OPS-086 |   | "`R` is 7 or higher, the" -> "`R` is 7, the" |
| ENGINE-TICK-040 |   | "`R` is 7, `Settlement`" -> "`R` is 7 or higher, `Settlement`" |
| ENGINE-TICK-041 |   | "`R` is 7 or" -> "`R` is 8 or" |
| ENGINE-RUN-228 |   | "`R` 7 and" -> "`R` 7 or 8 and" |
| ENGINE-RUN-229 |   | "`R` 7 and" -> "`R` 7 or 8 and" |
| ENGINE-RUN-234 |   | "at rules version 7" -> "at rules versions 7"; "version 7 and" -> "versions 7 and 8 and"; "1 to 7." -> "1 to 8." |

### Proof

| Line | Mark | Before -> after |
|---|---|---|
| PROOF-575 |   | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7." -> "7 or 8." |
| PROOF-577 |   | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| PROOF-646 |   | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 and" -> "7 or 8 and" |
| PROOF-666 |   | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, also" -> "7 and 8, also" |
| PROOF-597 |   | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| PROOF-1319 |   | "version than 7, whatever" -> "version than 7 and 8, whatever" |
| PROOF-1324 |   | "manifest is 7 or higher, `card-year" -> "manifest is 7, `card-year" |
| PROOF-1351 |   | "= 7` and" -> "= 7` or `R = 8` and" |

### World

| Line | Mark | Before -> after |
|---|---|---|
| WORLD-005 | x | "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1 the" -> "§15.1 or §16.1 the" |
| WORLD-243 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| WORLD-244 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 8, an" |
| WORLD-303 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 8, and"; "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 8, and"; "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, and" -> "7 or 8, and" |
| WORLD-305 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, then" -> "7 and 8, then" |
| WORLD-344 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, an" -> "7 and 8, an" |
| WORLD-345 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 8 parameters" |
| WORLD-346 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 8 parameters" |
| WORLD-374 | x | "than 4, 5 and" -> "than 4, 5, 7 and"; "5 and 7, an" -> "7 and 8, an" |
| WORLD-375 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 8 parameters" |
| WORLD-376 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 8 parameters" |
| WORLD-377 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 parameters" -> "7 or 8 parameters" |
| WORLD-409 |   | "version than 5 and" -> "version than 5, 7 and"; "5 and 7, an" -> "7 and 8, an" |
| WORLD-410 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 8 have" |
| WORLD-411 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 have" -> "7 or 8 have" |
| WORLD-412 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 whose" -> "7 or 8 whose" |
| WORLD-085 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7), or" -> "7 or 8), or" |
| WORLD-088 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, and" -> "7 or 8, and" |
| WORLD-091 | x | "2 to 5 and" -> "2 to 5, 7 and"; "5 and 7 with" -> "7 and 8 with" |
| WORLD-216 | x | "§2.5, §2.6, §2.7 or" -> "§2.5, §2.6, §2.7, §15.1 or"; "§2.7 or §15.1, or" -> "§15.1 or §16.1, or" |
| WORLD-273 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-276 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-278 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 8 has" |
| WORLD-279 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 8 lacks" |
| WORLD-358 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-359 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 has" -> "7 and 8 has" |
| WORLD-360 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 8 lacks" |
| WORLD-361 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 8 manifest" |
| WORLD-381 | x | "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-382 | x | "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-383 | x | "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7 has" -> "7 and 8 has" |
| WORLD-384 | x | "is 4, 5 or" -> "is 4, 5, 7 or"; "5 or 7 lacks" -> "7 or 8 lacks" |
| WORLD-385 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 manifest" -> "7 or 8 manifest" |
| WORLD-423 |   | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-424 |   | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-425 |   | "`rules_version` is neither 5" -> "`rules_version` is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 has" -> "5, 7 and 8 has" |
| WORLD-426 |   | "`rules_version` is 5 or" -> "`rules_version` is 5, 7 or"; "5 or 7 lacks" -> "7 or 8 lacks" |
| WORLD-427 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 has" -> "7 or 8 has" |
| WORLD-429 |   | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and" -> "7 or 8, and" |
| WORLD-280 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7 and" -> "7 and 8 and" |
| WORLD-313 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7." -> "7 and 8." |
| WORLD-325 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, then" -> "7 or 8, then" |
| WORLD-109 | x | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, and," -> "7 or 8, and,"; "it is 7, that" -> "it is 7 or 8, and W23 where it is 8, that" |
| WORLD-113 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 8, if" |
| WORLD-121 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if" -> "of 5, 7 and 8, if" |
| WORLD-127 | x | "version is not 7," -> "version is neither 7"; "is not 7, if" -> "is neither 7 nor 8, if" |
| WORLD-128 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, if," -> "of 5, 7 and 8, if," |
| WORLD-223 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 8, `world::check`" |
| WORLD-225 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, when" -> "of 5, 7 and 8, when" |
| WORLD-281 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 is" -> "7 or 8 is" |
| WORLD-282 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-283 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, the" -> "7 or 8, the" |
| WORLD-284 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 8, a" |
| WORLD-285 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, a" -> "7 or 8, a" |
| WORLD-286 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 8, `world::check`" |
| WORLD-388 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7, a" -> "7 or 8, a" |
| WORLD-389 | x | "of 4, 5 and" -> "of 4, 5, 7 and"; "5 and 7, where" -> "7 and 8, where" |
| WORLD-437 |   | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 8, if" |
| WORLD-438 |   | "version is 5 or" -> "version is 5, 7 or"; "5 or 7, if" -> "7 or 8, if" |
| WORLD-439 |   | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7," -> "none of 5, 7"; "5 nor 7, `world::check`" -> "of 5, 7 and 8, `world::check`" |
| WORLD-312 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, `world::check`" -> "7 and 8, `world::check`" |
| WORLD-132 | x | "3, 4, 5 and" -> "3, 4, 5, 7 and"; "5 and 7, or" -> "7 and 8, or" |
| WORLD-150 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 8, `payments`" |
| WORLD-289 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 8, `world::mutate`" |
| WORLD-445 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7, `world::mutate`" -> "7 or 8, `world::mutate`" |
| WORLD-364 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7 base" -> "7 or 8 base" |
| WORLD-394 | x | "version 4, 5 or" -> "version 4, 5, 7 or"; "5 or 7 base" -> "7 or 8 base" |
| WORLD-447 |   | "rules version 5 or" -> "rules version 5, 7 or"; "5 or 7 base" -> "7 or 8 base" |
| WORLD-191 | x | "version is neither 5" -> "version is none of"; "is neither 5 nor" -> "is none of 5,"; "neither 5 nor 7" -> "none of 5, 7"; "nor 7 and" -> "5, 7 and 8 and" |
| WORLD-194 | x | "3, 4, 5 or" -> "3, 4, 5, 7 or"; "5 or 7, `payments`" -> "7 or 8, `payments`" |
| WORLD-468 |   | "rules version 7, it" -> "rules version 7 or 8, it"; "the part settings" -> "the part settings, the interest settings" |
| WORLD-469 |   | "version than 7, an" -> "version than 7 and 8, an" |
| WORLD-470 |   | "version 7 have" -> "version 7 or 8 have" |
| WORLD-471 |   | "version 7 have" -> "version 7 or 8 have" |
| WORLD-472 |   | "version 7 whose" -> "version 7 or 8 whose" |
| WORLD-503 |   | "version is 7, the" -> "version is 7 or 8, the" |
| WORLD-504 |   | "version is 7, the" -> "version is 7 or 8, the" |
| WORLD-506 |   | "`rules_version` is not 7" -> "`rules_version` is neither 7"; "not 7 has" -> "neither 7 nor 8 has" |
| WORLD-507 |   | "is 7 lacks" -> "is 7 or 8 lacks" |
| WORLD-508 |   | "version 7 has" -> "version 7 or 8 has" |
| WORLD-509 |   | "version 7 the" -> "version 7 or 8 the" |
| WORLD-510 |   | "version is 7, and" -> "version is 7 or 8, and" |
| WORLD-511 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-512 |   | "version is 7, if" -> "version is 7 or 8, if" |
| WORLD-513 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-514 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-515 |   | "version is 7, when" -> "version is 7 or 8, when" |
| WORLD-516 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-517 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-518 |   | "version is 7, `world::check`" -> "version is 7 or 8, `world::check`" |
| WORLD-519 |   | "version is 7, if" -> "version is 7 or 8, if" |
| WORLD-520 |   | "version is 7, if" -> "version is 7 or 8, if" |
| WORLD-521 |   | "version is not 7," -> "version is neither 7"; "is not 7, `world::check`" -> "is neither 7 nor 8, `world::check`" |
| WORLD-524 |   | "rules version 7, `world::mutate`" -> "rules version 7 or 8, `world::mutate`" |
| WORLD-526 |   | "version 7 base" -> "version 7 or 8 base" |
| WORLD-527 |   | "rules version 7, `world::mutate`" -> "rules version 7 or 8, `world::mutate`" |
| WORLD-548 |   | "is 7 and" -> "is 7 or 8 and" |

## Fix round

Base `0b46ff5a`, head `01e71e5e`, not pushed. The sections above describe `0b46ff5a`, with its counts. No requirement line was added and none renumbered; no marker changed. All 11 findings of `text-inspect/INSPECT.md` were checked and taken; none was refused, two were taken in another form (2 and 6).

| Finding | What was done |
|---|---|
| 1 Who may state parts, and interest | `proof-design.md` line 154: "from version 7 on", and the settings of interest "from version 8 on" |
| 2 Returned payments | Design §11, rewritten with a table: per closed day the two amounts of §6.2 before the greater of 0 is taken; per cut statement what was missing at the due day, whether it was tested, whether the next cycle began charged; per closed cycle the interest charged so far. Then how far back (30 days before the credit, plus the days to the return), the order of cycles, one D1 per cycle, and the invariants that need another form (V2, V3, VI2, VI5). The rules of §5 and §6 stay unchanged. The way of adding what is owed is left to that area. Refunds, a second rate and disputes are made precise in the same section |
| 3 Name of the method | Design §7 names "daily balance", 1026.60(g)(4), and says why not (g)(1)(i) |
| 4 Comment 53-4 | Gone from §3; §11 has it with its condition, a balance at another rate |
| 5 Sources | Design §13 has rows for 1026.10(a), 1026.11(a), 1026.13(d)(1) and (e)(1), 1026.52(b)(2)(i)(A). I have now opened 1026.11 (eCFR, issue of 2026-12-22); the sentence on it is exact now |
| 6 Planted images | 27 rows instead of 16. Your two rows are in. For `NO_GRACE` missing on a charged statement I planted an image in which the sum and the balance agree with the wrong flag, so that VI2 reports alone and `PROOF-1404` keeps "and no other". The new command `interest_check.py conditions` leaves out one condition at a time, 23 of them, V19 and VI5 included |
| 7 Rules design | The two rows of §14 and the paragraph of §6.4 |
| 8 A year | Design §5: less than 12 cents |
| 9 "Owes less each month" | `decisions/interest.md`, with the case of 200,000 at 24%. Worked by hand: 200,000, 201,525, 199,284, 197,505; the prose check recomputes it |
| 10 The late fee left unpaid | E69, worked by hand before the models ran: 33,450 × 18 + 2,500 × 11 = 629,600, 629 cents. Misreading 56 "an unpaid late fee does not cost grace", and its row in proof §18.7 |
| 11 Wording | `proof-design.md` line 952; `engine-design.md`, "Views", now answers for 8 |

**From `FOR-FIX-ROUND.md`.** Design §6.2 and E49: the table of version 8 does not hold the opening day, so its rule stays; both now say that a version that stores the day `D` counts an account as open when `d >= D`, with the value E49 would then have (1,000 for 3,000). `WORLD-304` (`[x]`): "any number above 7" is now "above 8", as `WORLD-562` has it. The marker stands, because the line is not about version 8.

**The fork of E24 (602 cents).** Design §6.3 and options 3 and "What is given up" of the decision page cite comment 54(a)(1)-2.ii.A. The comment *describes* an issuer that charges in this way; its subject is another, that waiving such interest makes no grace period. So it is evidence that the practice is known to the regulation, not a rule that asks for it. Both places say that a later area relies on the rule when a payment comes back.

**One correction in a model.** `interest_a.interest` rounded a negative sum down; it now truncates. No rule gives a negative sum, so no result changed; the invariants met one in the image for VI1.

**The errors that you planted in the pages** (`plant_docs_v8.py`, on a scratch copy). `interest_prose.py` has an eighth check: values that lines and sentences repeat are made from the two divisions, the settings and the run of E54, and have to stand in the text. Of your 24 errors the scripts now notice 20 instead of 1 (the page checks alone, without the slow runs of misreadings).  Only reading guards: days and dates told in a sentence without an equation ("four days before its due day"), the examples that a sentence names for a claim, and words ("whole days").

**Run again**, on 30 December, no suspend during the runs (`journalctl -k`):

| Command | Result |
|---|---|
| `examples` | 69 of 69 in both models, 2,391 values each |
| `raised` | 1,897 numbers raised by one, 0 not noticed |
| `compare 400 1000` | 500 streams, 38,008 barriers, 0 differences, 0 violated invariants |
| `misreadings 48` (three processes) | 56 of 56 shown by a stream and by an example; 7 pass every invariant, the same as before. "An unpaid late fee does not cost grace" shows on 3 of 60 streams (VI2, VI3, VI5) and breaks E69 alone |
| `planted` | 27 of 27 |
| `conditions` | 23 left out one at a time, 0 not noticed |
| `vectors` | 110, 0 differences; the file is unchanged and has no vector of E69 |
| `interest_world.py`, `attacks` | exit 0; 336 statements, 230 with interest; kinds 69 to 72 as before |
| `interest_prose.py` | 109 equations, 69 examples, 27 planted images, 56 mutant rows, 48 settings, 6 bounds, 31 repeated values; 441 numbers raised, 0 not noticed |
| `lines_check.py`, `sections_check.py` | 2,970 lines, 208 new, nothing lost or doubled, no marker changed; 274 references, 0 bad |

**Files that a Rust test reads.** `proof-design.md` (`tests/proof-errors.rs:164`): the table under "The suite must be able to fail" is byte for byte the same. `world-specs.md` (`tests/proof-core/versions.rs:606`): still two lines with "scale `release`". Rust was not run.

**More places for the builder**, from your report: `oracle/tests/payments_with_settlement.rs:326`, `oracle/src/plan.rs:49`, `oracle/src/state_tests.rs:850` and `:859`.

**Not verified.** The needs of design §11 were written from the documents of those areas and tried on no program. 1026.9 was not opened; open question 1 names it because 1026.55(b)(3) does.
