# Rules version 11, disputes (the issuer's side): for the inspector

Branch `cc/v11-text`, base `cc/v8-text` at `0b46ff5a`, head `@HEAD@`, not pushed. Worktree `/home/julian/Projects/nanocrick-v11-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/disputes/`. Source text: `origin/claude/sk-disputes` at `e54ee8ec`. Rulings: `out/v11/RULINGS-V11.md`. The idea and the cases worked out before any model ran: `NOTES.md` beside this page.

Read in this order: `rules/disputes-design.md` (§5 to §8 carry the weight), `rules/disputes-examples.md` (E1 to E16 the fee, E20 to E33 interest, E34 to E40 the days, E41 to E51), `rules/disputes-specs.md`, `decisions/disputes.md`, `rules/disputes-refunds-examples.md`; then engine §13, world §17, proof §19. Versions 6, 9 and 10 are not under this branch.

## What was run

Python 3, no lock, 30 December, `nice -n 15`, machine load 40 to 50, so times mean nothing. Commands in `gym/card-year/third-model/disputes/`.

| Command | Result |
|---|---|
| `disputes_check.py examples` | both models equal the examples on 61 of 61, 2,578 values each |
| `disputes_check.py raised` | @RAISED@ |
| `disputes_check.py compare 300 1000` | @COMPARE@ |
| `disputes_check.py twins 900 200` | 1,224 disputes credited in full, beside the same stream without the purchase at version 8: 0 accounts owe more. 1,021 owe the same, 201 less and 2 differ only in the running sum, each with one of the six reasons of design §7.4. Largest difference 1,174.35 dollars |
| `disputes_check.py misreadings 12` in two halves | 62 planted misreadings, each shown by at least one stream and one example. See *How the misreadings were run* |
| `disputes_check.py planted` | 22 of 22 planted images give only the invariant that is named, or none where the text says none |
| `disputes_check.py write 40`, `vectors` | @VECTORS@ |
| `disputes_prose.py` | equations, last days, bounds, images, settings and counts in the text: 0 wrong; 320 facts changed one at a time, 0 not noticed |
| `disputes_prose.py mutants` | every misreading has a row in proof §19.7, and each row's example breaks; the 13 rows of design §12.1 the same |
| `disputes_world.py` | version 11 without claims is byte for byte version 8's set `interest` (14,886 records). The set `disputes`: 15,454 records, 317 claims, 231 verdicts, at most 27 claims of one account, no invariant or world property violated, all 14 floors met; sha256 `38d1aefd…1d44d` |
| `disputes_world.py attacks` | @ATTACKS@ |
| `lines_check.py`, `sections_check.py` (beside this page) | 3,188 lines, 218 new, ids unique, none lost, all new ones `[ ]`, each with one "shall", each cited by a design document; no marker changed; no card network named in a specs file; all section references exist |

**How the misreadings were run.** The two halves ran on a copy from before the last four examples and before claims on the 60th and 61st day were added to the stories. There, six rows lacked a stream or an example: "59 days", "the whole of a finding is credited", "the printed minimum contains a fee that came back", "the day of a credit is the first day of its window", "a cycle that need not have begun charged stays charged", "a claim above the places goes to the last place". I added the claims and E39, E49, E50, E51 and a row in E58, and ran those six again. The model they are planted in (`disputes_b.py`) is the same in both. Every misreading was run again against all present examples by `disputes_prose.py mutants`.

**Rust: not run.** Two tests read a changed document, found by search: `tests/proof-errors.rs:164` (the table after "The suite must be able to fail" in `proof-design.md`) and `tests/proof-core/versions.rs:606` (the lines of `world-specs.md` with scale `release`). Both parts are byte for byte the base's. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **One rule gives fees and interest back** (§7.1): the cut statements are judged again in ascending order as if the credited amounts had never been charged. It ends at the last cut statement; then the running cycle is set right. `DISP-095` and `DISP-068` say what it never reopens.
2. **Interest is taken out exactly in cent-days** (§7.4), `interest(sum) − interest(sum − amount × days)`. Six cases are not what a year without the purchase would have cost. All favour the cardholder. That the account never owes *less* by more than a year's charges without the purchase follows from the kept book (no kept charge is below 0). That it never owes *more* was not proved, only tried on the twins.
3. **Withholding costs no grace on the rest** (E24, E25: 300 dollars with 2 in dispute, 298 paid, or a cent less).
4. **After a denial** the amount is free to the due day of the next statement, and only if the account had grace at the notice (E22, E23, E27).
5. **Sixty days for each part**, counted from the cut of the first statement that shows it; `resolve_on` in the regulation's words, with the last day in time (E34 to E40, E59, E60).
6. **The day of a claim or a verdict is that of its timestamp**, moved into the step. So an answer in time stays in time when TICKs are missing (E37, E38).
7. **No cent is credited twice**: the common bound (`DISP-052`), and the marks `TAKEN_UP` and `AGAIN` for money claimed again (E42, E45).
8. **No claim is lost in silence**: refusal at the start by a manifest line (`DISP-009`), else a dead letter, else a state that says why.
9. **Thirteen wrong programs satisfy every invariant** (§12.1), "59 days" among them. They are stated, not repaired. DV2 cannot see a claim that was wrongly refused as late.
10. **No byte of APPROVAL, AUTH, LEDGER or STATEMENT is taken** but bit 2 of STATEMENT `flags`. DISPUTE `32..40` stays free.
11. **No change of version in mid-year** (`DISP-008`): `--apply-rules` with 11 on another year, or another version on a year of 11, is refused.

## The rulings and the backlog, where each stands

| Item | Where |
|---|---|
| D1 to D5, D7, D9 to D13 | as ruled: §1; interest under it; HR-D7; §6.2; §5.1; HR-D4; HR-D8; HR-D10; §6.2; HR-D12 |
| D6, 80 | the claim names part, day and statement; the slot keeps them (§4.2, §5.1) |
| D8, 165 | the same error is the same part and reason; a common bound (§5.2) |
| 161 | kind 4 is `reason` 4; kinds 2, 5, 6, 7 each with a reason in §3 |
| 162 | 1026.12(c) left out for good, with the reason (§14) |
| 163 | verdict 3, state 6 (E29, E30, E44) |
| 164 | nothing is reported, so 13(g)(4) has nothing to say (§15.1) |
| 166 | HR-D3, 0 dollars |
| 167, 168, 169, 170 | §6.2; §7; §8.2; §8.3 |
| 171 | `credited_on`, `50..52` |
| 184 | §4.1; `D` is 8 by default, refused claims included |
| 185 | the statement's text names the credits (`DISP-108`) |
| 186 | gone: a verdict in time counts whichever step takes it in |

## Changed against the source text, and why

- It stands on version 8. The source stood on version 3 and knew neither parts nor interest; it judged the late fee alone. Fees and interest now share one recursion.
- The posting is named by the claim. The source used APPROVAL byte 51, which cannot name parts.
- A verdict is judged by its own day, not by the last day of its step. The source credited amounts that had been denied in time (186).
- `reason` 4, a withdrawal, a second error on the same posting, `credited_on`, state 6 and states 8 and 11 are new. The refusal codes moved.
- Invariants are DV1 to DV9 in place of DV1 to DV13: what the source split by field is together.
- Two models written apart from each other, streams, an invariant checker and a world generator are new.

**What outside sources changed.** The text of 1026.7, .12, .13, .52, .53, .54 and their comments was read at the eCFR, issue of 22 December 2026. From it: the count of the 60 days from the transmittal (`cut_day`, not the closing day); the 90 days that cut two cycles short; grace after a denial only for who had it (13(g)(2)-1); the example of 300 dollars; that 1026.12(b) knows no 60 days. The network manuals were not used and none is cited.

## Numbers taken

`RULES-DISP` 001 to 137; `ENGINE-OPS` 097 to 103; `ENGINE-TICK` 053 to 058; `ENGINE-SETTLE` 098 and 099; `ENGINE-RUN` 240 to 246; `WORLD` 604 to 628; `PROOF` 1427 to 1460. World properties W24 and W25, draw concerns 19 to 21, mutation kinds 73 to 82. House rules HR-D1 to HR-D14, invariants DV1 to DV9. Engine §13, world §17, proof §19. Record kinds 9 and 10, slot kind DISPUTE, STATEMENT `flags` bit 2. No number in `BREAKS.md`.

## Forks taken, for Julian

Each with what I recommend, on what it rests, and what turning it round costs. All are in the text as recommended.

1. **Payments count for the whole cycle when a statement is judged again, for grace as well as for the fee.** 100,000 in dispute and 50,000 beside it; the 50,000 come on 30 January, six days late; the claim is upheld on 10 February. As written all interest of 9,040 cents comes back and the running cycle is free again; the late fee of 2,500 stays, since 50,000 asks for the same minimum. Strictly the account would owe interest on 50,000 for 28 days, 2,800 cents. Basis: D9, and the table has one total. Turning it round needs four bytes on STATEMENT, which has none.
2. **An account that had grace when it complained pays no interest on the disputed amount, even if it does not pay the rest** (E26 has the other side: an account without grace goes on paying until a credit). Basis: comments 13(d)(1)-3 and 13(g)(2)-1. Turning it round: one bit less, and §8 is written again.
3. **After a denial the amount is free to the next due day also for who then does not pay** (E23). Version 8 would charge from the cut. Basis: 13(g)(2) gives the time without a condition. Turning it round: one line, `DISP-096`, and a few examples.
4. **What was withheld is not charged later.** 60,000 in dispute and 1,500 beside it on S0, nothing paid, fee 2,500, claimed on 5 February. S1 asks for 1,500, because the whole fee is withheld, and 1,500 are paid. The claim is upheld: 1,000 of the fee come back and 1,500 stay. With that fee S1 would have asked for 2,500 and been missed, and no fee is charged for it. Basis: a credit never raises a charge. Turning it round needs a memory of what each test would have found.
5. **A verdict or claim has the day of its timestamp**, so a program that backdates a verdict within one step is not found. The alternatives cost the cardholder or the issuer money whenever a TICK is missing. Turning it round: one definition at the head of the specs file, E37 to E40.
6. **Two equal payments of one day**, neither credited: the second claim is refused as the same error (E55). Basis: a payment that nobody credited has no number. Turning it round: a field in the record, two bytes are free.
7. **A withdrawn claim still counts for the statement that was open**, and gets no further free time (E29, E30). Basis: the first keeps an honest cardholder from a late fee, and 13(g) speaks of a creditor's finding.
8. **Money claimed again** under another reason takes the earlier dispute's place in the due test (E45). The other choice withholds it twice.
9. **8 places for each account, refused claims included.** A manifest with a larger account is refused; `D` is a setting.
10. **The past-due mark stays after a credit** (D13). It matters when something reports from it. The area on complete statements can change it.
11. **With merchant refunds** (T4 and T6 of `disputes-refunds-examples.md`): the charges come back on the whole amount found wrong, whoever returned it; and a refund after a credit leaves the money twice with the cardholder until a rule takes the issuer's credit back. To be decided when versions 9 and 11 stand on one tree.

## Existing lines changed

168 lines, 73 of them `[x]`, no marker changed, none lost; the list is at the end. 110 are world lines and most of the rest are lists of versions that now end with 11. No `[x]` line became untrue: those that differ at version 11 end at 10 and have a counterpart. `lines_check.py bounds` prints the list.

**Shared-file changes to revisit at the merges.**

- Slot order: `slot_count` and `dispute(a, k)` (`DISP-010`, `DISP-011`), `LIFE-048`, rules design §4. DISPUTE stands after the kinds of version 8; refunds and anything else that adds a kind move it.
- "8 to 10" in the lines that end at 10: right when version 9 or 10 keeps version 8's wording. If one of them changes such a line, three texts have to be joined.
- Version lists that skip 6, 9 and 10.
- `DISP-027` (the list of categories) and the lines of versions 9 and 10 that name what a checker evaluates: `LIFE-051`, `LIFE-056`.
- Version 9's old and new part of a refund, against `DISP-083` to `-087`: T1 to T6.
- `ENGINE-RUN-234`, `ENGINE-SETTLE` tables of operators and reserved bytes.

## Needs of areas not under this branch

Design §13 has them: refunds, the network's side with its five needs and for each whether it is given, corrected statements, a second rate, returned payments. Of the network's needs, one is **not** given (an ending has to apply the bound of what is left at that moment, once something other than disputes can lower it) and one is given in part.

## For the builders

`tests/run-start.rs:1513` uses 9 as an unknown version and `tests/world-check.rs:575` and `:1114` use 9 as an unknown kind; the last two change with version 11. The search was by number and may miss others. The oracle's `Params` gains `disputes_per_account`. An oracle built from the examples should also be run on `vectors.json`.

## Not verified

- No Rust was written, and no line was tested against a program. The models were not compared with the Rust oracle.
- Both models, the invariants, the examples and the checks come from one author; the invariants use the first model's arithmetic. Their agreement is weaker evidence than two strangers would give.
- That a credit never leaves an account worse off than without the purchase (§7.4) is not proved. 1,224 twins showed no case and no seventh reason.
- `disputes-refunds-examples.md` was worked by hand and no program gives its values.
- The digest of the set `disputes` comes from the Python generator alone.
- Kills and run times of the new suites, and the floors of the hostile sets, were not computed.
- Prose that `disputes_prose.py` does not read was checked by reading only. The changed world and engine lines were checked for wording by script and read once.
- Whether a real issuer would take each fork is not known; 1026.13 is silent on 1, 4, 6 and 8.

## The changed lines, before and after

`"before" -> "after"`, with a word of context on each side.

@BOUNDS@
