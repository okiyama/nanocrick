# Rules version 11, disputes (the issuer's side): for the inspector

Branch `cc/v11-text`, base `cc/v8-text` at `0b46ff5a`, head `d68ac8cf`, not pushed (the inspected head was `78a76198`; see *Fix round*). Worktree `/home/julian/Projects/nanocrick-v11-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/disputes/`. Source text: `origin/claude/sk-disputes` at `e54ee8ec`. Rulings: `out/v11/RULINGS-V11.md`. The idea and the cases worked out before any model ran: `NOTES.md` beside this page.

Read in this order: `rules/disputes-design.md` (§5 to §8 carry the weight), `rules/disputes-examples.md` (E1 to E16 the fee, E20 to E33 interest, E34 to E40 the days, E41 to E61 the rest, E62 to E69 money that is claimed again, E70 to E77 one example for each wrong program that none showed), `rules/disputes-specs.md`, `decisions/disputes.md`, `rules/disputes-refunds-examples.md`; then engine §13, world §17, proof §19. Versions 6, 9 and 10 are not under this branch.

## What was run

Python 3, no lock, 30 December, `nice -n 15`, machine load 40 to 50, so times mean nothing. Commands in `gym/card-year/third-model/disputes/`.

| Command | Result |
|---|---|
| `disputes_check.py examples` | both models equal the examples on 77 of 77, 3,392 values each |
| `disputes_check.py raised` | 2,825 numbers in the results raised by one, one at a time: 0 not noticed |
| `disputes_check.py compare`, seeds `45 1000`, `60 2000`, `60 3000` | 561 streams, 159,033 records, 57,652 barriers: 0 differences between the models, 0 violated invariants, DV10 and DV11 included. A restart after every barrier (113,462) and 3,298 alone change nothing. 109 streams without their claims and verdicts give version 8's bytes at version 11. One stream (`regular` 2052) first broke a demand on the generator, not on the rules; corrected and run again alone, see *Found while checking* |
| `disputes_check.py twins`, seeds `1200 5000`, `900 2170` | 1,397 purchases credited in full, by one dispute or several, beside the same stream without the purchase at version 8: 0 accounts owe more. 1,181 owe the same, 210 less and 6 differ only in the running sum, each with an exact reason. Largest difference 1,514.42 dollars |
| `disputes_check.py misreadings 12` in two halves | 76 planted misreadings, each shown by at least one stream and one example |
| `disputes_check.py planted` | 26 of 26 planted images give only the invariant that is named, or none where the text says none |
| `disputes_check.py write 40`, `vectors` | 112 vectors, 72 of them the examples; both models give them, 0 differences. States 1 to 11 all occur |
| `disputes_prose.py` | equations, numbers, last days, bounds, images, settings and counts in the text: 0 wrong; 501 facts changed one at a time, 0 not noticed |
| `disputes_prose.py mutants` | every misreading has a row in proof §19.7, and each row's example breaks; the 5 rows of design §12.1 the same |
| `disputes_world.py` | (Run again, same digest and floors.) version 11 without claims is byte for byte version 8's set `interest` (14,886 records). The set `disputes`: 15,454 records, 317 claims, 231 verdicts, at most 27 claims of one account, no invariant or world property violated, all 14 floors met; sha256 `38d1aefd…1d44d` |
| `disputes_world.py attacks` | the ten kinds 73 to 82, on 5 records for kind 73 and 2 for each other: each breaks the property that world §17.5 names, and does to the table what it says there; kind 82 breaks none. Run again in the fix round |
| `lines_check.py`, `sections_check.py` (beside this page) | 3,203 lines, 233 new, ids unique, none lost, all new ones `[ ]`, each with one "shall", each cited by a design document; no marker changed; no card network named in a specs file; all section references exist |

**How the misreadings were run.** In two halves over up to 459 streams each. Four rows found no stream there: "a repeat fee looks seven statements back", "the days that come back leave out the unpaid part", "two claims that both took over and were taken over give way to each other", "what a payment brings back goes to the last credited dispute". I then wrote four stories that chance hardly makes (`again(seed, chain=True)`), and among 24 of those each of the four rows is shown by five or more. `compare` runs such stories at its end (12 for each 60 seeds) from the second run on; the first was made before they existed, and before the generator of well-formed streams was corrected (below), which changes none of its streams.

**Rust: not run.** Two tests read a changed document, found by search: `tests/proof-errors.rs:164` (the table after "The suite must be able to fail" in `proof-design.md`) and `tests/proof-core/versions.rs:606` (the lines of `world-specs.md` with scale `release`). Both parts are byte for byte the base's. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Fix round

Answers `out/v11/text-inspect/INSPECT.md`. The tables on this page are those of the new head. New lines: `DISP-138` to `-152`; nothing was renumbered.

### B1. Money claimed again came off twice: accepted, fixed

I rebuilt the account first: 100,000 and 50,000 bought on 1 January, a claim on the 100,000 denied on 5 February, a second one upheld on 15 February. At the old head both models leave 50,000 with grace; without the purchase the account owes 55,640 without grace. Every sibling I tried was too low.

**The cause.** An earlier dispute gave way only to a later one that counted for the same statement. One opened after the due day does not count, so S0 left the money out for both. The running sum lost the days of both as well.

**The rule now.** The later dispute *takes over* from the earlier (`138`). What a statement leaves out for each is one amount, `L` (`139`), and the earlier holds only what the later do not leave out (`071`). In a sum, a credit takes nothing off for what was already set aside on that day (`140`, `141`, `076`).

**Why not the inspection's fix as it stands.** It subtracts whole days. With 60,000 denied first and the whole 100,000 upheld after, it leaves 58,120 by my run; without the purchase it is 55,640. The rule here subtracts the amount for each day and gives 55,640.

| Example | Account | Old head | Now | Without the purchase |
|---|---|---|---|---|
| E62 | denied, then claimed for another error | 50,000 | 55,640 | 55,640 |
| E63 | the first withdrawn | 50,000 | 55,640 | 55,640 |
| the account of E64, but at a rate of 73% | withdrawn, claimed again, then silence | 70,296 | 78,976 | 79,510 |
| E65 | 60,000 denied, then the whole | 50,000 | 55,640 | 55,640 |

That account ends lower than its twin because fees were withheld while the claim was open (design §7.4, reason 5). The others: E66 two parts, one claimed again; E67 three claims; E68 four, two of which both took over and were taken over; E69 two claims after one that was withdrawn. All were worked by hand before a model ran them.

**Why two models had one fault.** Both follow the same line, and I wrote the line. DV4 and DV5 use the first model's arithmetic. My twins, the only check that does not follow the line, removed every *other* dispute from the stream before comparing, so they threw this case away. No generator made claims in series on purpose, and "owes less" was accepted with a loose reason.

**What would have caught it**, and is now in the checks: twins that keep every earlier claim on the same money (the old models then give 8 to 9 unexplained accounts in 182, the new ones none); a generator for that story (`again`); an exact reason for each "owes less". The general rule: when two programs share an author, the third check has to be one that does not know the text, and what it leaves out has to be listed as untested.

### B2. Lines without an upper bound: accepted, fixed

| Line | Now | Counterpart |
|---|---|---|
| `WIRE-016` `[x]` | names `claim_s` and `verdict_s` from 11 on | `DISP-147` |
| `WIRE-017` `[x]` | 10 or lower | `DISP-148` |
| `INTEREST-012` | 8 to 10 | `DISP-149` |
| `INTEREST-055` | 8 to 10 | `DISP-150` |

This page said that no `[x]` line became untrue. That was false for `WIRE-016` and `-017`.

**Siblings.** 626 rules lines have no upper bound. A filter on words (balance, grace, minimum, fee, mark, flags, slot count, "other than", "only", "every", "each", "unchanged") left 344 of them: `LIFE`, `LIMIT`, `WIRE`, `SETTLE`, `STMT`, `INV`, `INTEREST` and the lines on parts. I read those beside version 11, and the lines above 900 characters by hand. The other lines, among them all `AUTH` lines, were not read again. Also read: `ENGINE-OPS-090` to `-096`, `ENGINE-TICK-047` to `-051`, `ENGINE-SETTLE-095` to `-097`, `WORLD-563` to `-566`, `PROOF-1377` to `-1380` and `-1399`. No fifth contradiction. Lines that only *name* a bounded line (`INTEREST-028` to `-030`, `INV-021`) are covered by `DISP-146`. `rules-specs.md` has an opening paragraph for version 11, as for 4, 5, 7 and 8.

### Not blocking

| Id | Result |
|---|---|
| N1 | Fixed: the bound is limited to a repeat fee not below the first |
| N2 | Fixed in the text: §12.1 has the case with 140,000 held. Run in both models: S0 is met by 10,000 and missed by 9,999. No bound was added, because such a stream is not well formed (`DISP-112`) and the bound would cost each due test a sum over parts that the table lacks |
| N3 | Fixed: DV10 and DV11 (`151`, `152`), in the checker, with four planted images |
| N4, N5, N6, N7, N8 | Fixed |
| N9 | Fixed, both places |
| N10 | Fixed in the wording of `ENGINE-TICK-031` `[x]`: it names the design documents up to `R`. `ENGINE-TICK-039` and `-044` say the same for 7 and 8 |
| N11 | Said so in §12.1 |
| Wrong programs that no example shows | Seven named and `IN_DISPUTE`: E70 to E77, each a misreading in the checker as well |

**Forks.** 1: kept, with the price in design §7.4 and the decision page. The text says 972 of interest beside the same fee of 2,500 at the time of the credit; the inspection's second fee of 3,472 would fall later, if still nothing is paid. 6, 10, 11: see *Forks taken*. 8: fixed. The rest agree.

**Found while checking.** The generator of well-formed streams claimed more than a part held in one stream (`regular` 3012, 17 cents of a part of 16), against `DISP-112`. The new check in `compare` named it. In another (`regular` 2052) two claims of one step were together above their purchase, and the second was refused with state 11, as the rules say. I corrected the generator twice; no rule and no model changed. Of the 42 well-formed streams of the `compare` runs only 2052 differs under the last form; it was run again alone, without a difference or a violation. The set `disputes` of the world has no such claim.

### For the texts that build on this one

- **What is left of a posting** is one figure, `DISP-142`: posted, less refunds, dispute credits and credits from the merchant's side. It is read when a claim is taken in (`052`, `053`) and at each ending (`143`, through `061`, `062` and `063`); `124` allows a lower `credited`. **Refunds and chargebacks are not under this branch, so their term is 0, and the line says so.** What the disputes take off a statement for one purchase is the sum of `139`.
- **The four needs of the chargebacks text** (`out/chargebacks/text/NEED-OF-DISPUTES.md`), written on the old head `78a76198`:

| Need | Taken | Where |
|---|---|---|
| 1. One figure, read twice | Yes. "Less what another rule has credited and not taken back" stands for refunds and exchanges, so an exchange counts by its `credited` | `142`; at the claim `052`, `053`; at the ending `143`; `124` |
| 2. What the disputes take off a statement for one purchase | Yes, as the sum of `L(d, i, t)`, charges left aside, from a later table at any level | `139` |
| 3. An ending may credit more than its verdict | Yes. A line of a later version may name a greater credit, up to `disputed`, for any verdict; `143` still bounds it. With no such line the four say what they said | `061`, `062`, `124`, `130` |
| 4. How much a later refund takes back | The surplus, see below | design §13 and §16, T6, RD5, RD9 |

  Refused: nothing. **The case of need 2, run on the first model:** S0 leaves out 20,000 at its own level and 30,000 at the present one, as that text expects. `cc/cb-text` bounds `052`, `061`, `062`, `079`, `084` and `124` at 22 in their old wording; at the merge the new wording has to be kept, and some of those bounds may no longer be needed. `079` is unchanged here.
- **A refund after a dispute credit** takes back what refunds and credits together are above the posting. This is the coordinator's working reading; **Julian has not seen it**. The other side is the inspection's, the lesser of the two. The reason is in the text: it is the same figure read in the other order. 60,000 posted, 30,000 refunded and then 30,000 upheld give 60,000 back; in the other order the lesser would leave 30,000. In cents for the fork: 30,000 credited, then a refund of 40,000: the surplus takes 10,000 back, the lesser 30,000. There is no refund record here, so this is a need in the text and no line.
- **The inspection's fix of B1 did not rest on the lesser rule.** That rule appears only in its hard place 4, third rule. Nothing in B1 changes with it.
- **Later fees and grace** are one rule with its end: `DISP-144`, in words at design §7.1. `145` names the places where another correction enters. The parts: fees `073`, `087` to `090`, `093`; grace `077`, `086`, `091`, `092`. The statement text should cite `144` and `145`.
- **Open between texts.** RD3: version 9 §11 says 110,000, `disputes-refunds-examples.md` says 80,000. The inspection recommends 80,000. It has to be settled at that merge.

### Passages that Rust tests read

The table after "The suite must be able to fail" (`proof-design.md`) and the lines of `world-specs.md` are byte for byte those of the base; compared by script. `ENGINE-TICK-031`, `WIRE-016` and `WIRE-017` are `[x]` lines with new wording; no code was changed or run.

### A slip

I stopped two of my own background runs by their command text and not by process id. The process lists before it showed only mine with those arguments. From then on by id.

## Claims to check

1. **One rule gives fees and interest back** (§7.1): the cut statements are judged again in ascending order as if the credited amounts had never been charged. It ends at the last cut statement; then the running cycle is set right. `DISP-095` and `DISP-068` say what it never reopens.
2. **Interest is taken out exactly in cent-days** (§7.4), `interest(sum) − interest(sum − amount × days)`. Six cases are not what a year without the purchase would have cost. All favour the cardholder. That the account never owes *less* by more than a year's charges without the purchase follows from the kept book (no kept charge is below 0). That it never owes *more* holds only where the repeat fee is not below the first (N1); it was not proved, only tried on the twins.
3. **Withholding costs no grace on the rest** (E24, E25: 300 dollars with 2 in dispute, 298 paid, or a cent less).
4. **After a denial** the amount is free to the due day of the next statement, and only if the account had grace at the notice (E22, E23, E27).
5. **Sixty days for each part**, counted from the cut of the first statement that shows it; `resolve_on` in the regulation's words, with the last day in time (E34 to E40, E59, E60).
6. **The day of a claim or a verdict is that of its timestamp**, moved into the step. So an answer in time stays in time when TICKs are missing (E37, E38).
7. **No cent is credited twice**: the common bound (`DISP-052`), at the claim and at the ending (`DISP-143`), and the order of taking over for money claimed again (`DISP-138` to `-141`; E42, E45, E62 to E69).
8. **No claim is lost in silence**: refusal at the start by a manifest line (`DISP-009`), else a dead letter, else a state that says why.
9. **Five wrong programs satisfy every invariant** (§12.1). They are stated, not repaired. Three of them are from the first round. Of its other ten, DV10 and DV11 catch nine, and VI5 catches the tenth on some streams.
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
- Invariants are DV1 to DV11 in place of DV1 to DV13: what the source split by field is together.
- Two models written apart from each other, streams, an invariant checker and a world generator are new.

**What outside sources changed.** The text of 1026.7, .12, .13, .52, .53, .54 and their comments was read at the eCFR, issue of 22 December 2026. From it: the count of the 60 days from the transmittal (`cut_day`, not the closing day); the 90 days that cut two cycles short; grace after a denial only for who had it (13(g)(2)-1); the example of 300 dollars; that 1026.12(b) knows no 60 days. The network manuals were not used and none is cited.

## Numbers taken

`RULES-DISP` 001 to 152 (138 to 152 in the fix round); `ENGINE-OPS` 097 to 103; `ENGINE-TICK` 053 to 058; `ENGINE-SETTLE` 098 and 099; `ENGINE-RUN` 240 to 246; `WORLD` 604 to 628; `PROOF` 1427 to 1460. World properties W24 and W25, draw concerns 19 to 21, mutation kinds 73 to 82. House rules HR-D1 to HR-D14, invariants DV1 to DV11. Engine §13, world §17, proof §19. Record kinds 9 and 10, slot kind DISPUTE, STATEMENT `flags` bit 2. No number in `BREAKS.md`.

## Forks taken, for Julian

Each with what I recommend, on what it rests, and what turning it round costs. All are in the text as recommended.

1. **Payments count for the whole cycle when a statement is judged again, for grace as well as for the fee.** 100,000 in dispute and 50,000 beside it; the 50,000 come on 30 January, six days late; the claim is upheld on 10 February. As written all interest of 9,040 cents comes back and the running cycle is free again; the late fee of 2,500 stays, since 50,000 asks for the same minimum. Strictly the account would owe interest on 50,000 for 28 days, 2,800 cents. Basis: D9, and the table has one total. Turning it round needs four bytes on STATEMENT, which has none.
2. **An account that had grace when it complained pays no interest on the disputed amount, even if it does not pay the rest** (E26 has the other side: an account without grace goes on paying until a credit). Basis: comments 13(d)(1)-3 and 13(g)(2)-1. Turning it round: one bit less, and §8 is written again.
3. **After a denial the amount is free to the next due day also for who then does not pay** (E23). Version 8 would charge from the cut. Basis: 13(g)(2) gives the time without a condition. Turning it round: one line, `DISP-096`, and a few examples.
4. **What was withheld is not charged later.** 60,000 in dispute and 1,500 beside it on S0, nothing paid, fee 2,500, claimed on 5 February. S1 asks for 1,500, because the whole fee is withheld, and 1,500 are paid. The claim is upheld: 1,000 of the fee come back and 1,500 stay. With that fee S1 would have asked for 2,500 and been missed, and no fee is charged for it. Basis: a credit never raises a charge. Turning it round needs a memory of what each test would have found.
5. **A verdict or claim has the day of its timestamp**, so a program that backdates a verdict within one step is not found. The alternatives cost the cardholder or the issuer money whenever a TICK is missing. Turning it round: one definition at the head of the specs file, E37 to E40.
6. (The inspection: change when a record is next touched. Said so in design §16.) **Two equal payments of one day**, neither credited: the second claim is refused as the same error (E55). Basis: a payment that nobody credited has no number. Turning it round: a field in the record, two bytes are free.
7. **A withdrawn claim still counts for the statement that was open**, and gets no further free time (E29, E30). Basis: the first keeps an honest cardholder from a late fee, and 13(g) speaks of a creditor's finding.
8. **Money claimed again** takes the earlier dispute's place, on every statement and in the sums (E45, E62). The other choice withholds it twice.
9. **8 places for each account, refused claims included.** A manifest with a larger account is refused; `D` is a setting.
10. **The past-due mark stays after a credit** (D13). The inspection and I agree: the mark must not reach a report before something corrects it. Design §6.3 says so.
11. **With merchant refunds** the charges come back on the whole amount found wrong, whoever returned it. A refund after a credit takes back what both together are above the posting. The other side is the inspection's, the lesser of refund and credit. 60,000 posted, 30,000 credited, a refund of 40,000: 10,000 or 30,000 taken back. The surplus is the coordinator's working reading, and Julian has not seen it. It gives the same total whichever comes first (RD9).

## Existing lines changed

173 lines, 76 of them `[x]`, no marker changed, none lost; the list is at the end. 110 are world lines and most of the rest are lists of versions that now end with 11. Those that differ at version 11 end at 10 and have a counterpart. `lines_check.py bounds` prints the list.

**Shared-file changes to revisit at the merges.**

- Slot order: `slot_count` and `dispute(a, k)` (`DISP-010`, `DISP-011`), `LIFE-048`, rules design §4. DISPUTE stands after the kinds of version 8; refunds and anything else that adds a kind move it.
- "8 to 10" in the lines that end at 10: right when version 9 or 10 keeps version 8's wording. If one of them changes such a line, three texts have to be joined.
- Version lists that skip 6, 9 and 10.
- `DISP-027` (the list of categories) and the lines of versions 9 and 10 that name what a checker evaluates: `LIFE-051`, `LIFE-056`.
- Version 9's old and new part of a refund, against `DISP-083` to `-087`: T1 to T6.
- `ENGINE-RUN-234`, `ENGINE-SETTLE` tables of operators and reserved bytes.

## Needs of areas not under this branch

Design §13 has them: refunds, the network's side with its five needs and for each whether it is given, corrected statements, a second rate, returned payments. Of the network's needs, all are given now.

## For the builders

`tests/run-start.rs:1513` uses 9 as an unknown version and `tests/world-check.rs:575` and `:1114` use 9 as an unknown kind; the last two change with version 11. The helper at `world-check.rs:1075` does too. The inspection adds the places that do change: `src/wire/record.rs:43`, `src/wire/plan.rs:93`, `src/proof/check.rs:502`, `src/world/params.rs:547`, `:613`, `:780`, `tests/wire.rs:675`, `:1637`, `:1647`, `:1705`, `:1729`; `tests/proof-core/versions.rs:108` uses 12 as unknown. I did not open these. The search was by number and may miss others. The oracle's `Params` gains `disputes_per_account`. An oracle built from the examples should also be run on `vectors.json`.

## Not verified

- No Rust was written, and no line was tested against a program. The models were not compared with the Rust oracle.
- Both models, the invariants, the examples and the checks come from one author; the invariants use the first model's arithmetic. Their agreement is weaker evidence than two strangers would give.
- That a credit never leaves an account worse off than without the purchase (§7.4) is not proved. 1,397 twins showed no case beyond the reasons of §7.4. Three accounts of earlier runs without an exact reason (seeds 2170, 2788, 2813) had claims above their part (`DISP-112`); the check names that now.
- `disputes-refunds-examples.md` was worked by hand and no program gives its values.
- The digest of the set `disputes` comes from the Python generator alone.
- Of 18 errors that the inspection planted in prose and requirement lines, one was noticed by a script. Nothing was added against that.
- The joining with refunds and chargebacks (`DISP-142`, `-143`): the term is 0 here, so no run of mine exercises a bound at an ending.
- Kills and run times of the new suites, and the floors of the hostile sets, were not computed.
- Prose that `disputes_prose.py` does not read was checked by reading only. The changed world and engine lines were checked for wording by script and read once.
- Whether a real issuer would take each fork is not known; 1026.13 is silent on 1, 4, 6 and 8.

## The changed lines, before and after

`"before" -> "after"`, with a word of context on each side.

- ENGINE-TICK-031 [x]: "`../rules/approval-life-design.md` §5 prescribe" -> "`../rules/approval-life-design.md` §5 and with the design documents of the later versions up to `R` prescribe"
- ENGINE-RUN-144 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `Options::apply_version`" -> "8 or 11, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- ENGINE-RUN-146 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- ENGINE-RUN-148 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- ENGINE-RUN-036 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- ENGINE-RUN-228 [ ]: "with `R` 7 or" -> "with `R` 7, 8 or"; "7 or 8 and" -> "8 or 11 and"
- ENGINE-RUN-229 [ ]: "with `R` 7 or" -> "with `R` 7, 8 or"; "7 or 8 and" -> "8 or 11 and"
- ENGINE-RUN-234 [ ]: "rules versions 7 and" -> "rules versions 7, 8 and"; "7 and 8 and" -> "8 and 11 and"; "1 to 8." -> "1 to 8 and at version 11."
- ENGINE-OPS-091 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, the" -> "8 to 10, the"
- ENGINE-TICK-044 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- ENGINE-TICK-045 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, `Settlement`" -> "8 to 10, `Settlement`"
- PROOF-575 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8." -> "8 or 11."
- PROOF-577 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- PROOF-646 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 and" -> "8 or 11 and"
- PROOF-666 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, also" -> "8 and 11, also"
- PROOF-597 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- PROOF-1319 [ ]: "version than 7 and" -> "version than 7, 8 and"; "7 and 8, whatever" -> "8 and 11, whatever"
- PROOF-1375 [ ]: "version than 8, whatever" -> "version than 8 and 11, whatever"
- PROOF-1395 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- PROOF-1396 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- PROOF-1397 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- PROOF-1398 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, the" -> "8 to 10, the"
- RULES-LIFE-048 [ ]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)" -> "..= A × (2"; "slot_count − 1`) or" -> "A × (2 + C + N)`) or"
- RULES-INTEREST-012 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-018 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, the" -> "8 to 10, the"
- RULES-INTEREST-019 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-020 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-021 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-032 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-036 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-039 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-040 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-054 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-055 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-066 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-067 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-069 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-070 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-072 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-073 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-075 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-076 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-INTEREST-077 [ ]: "is 8 or higher," -> "is 8 to 10,"; "8 or higher, when" -> "8 to 10, when"
- RULES-LIMIT-048 [ ]: "version 8 or" -> "version 8 to 10, `INTEREST-077` or, in version 11 or"; "or higher, `INTEREST-077` give" -> "or higher, `DISP-133` give"
- RULES-WIRE-007 [x]: "If `1" -> "If the `slot_count` of the run, `1"; "C + N)`, evaluated" -> "C + N)` where the run parameter `R` is 10 or lower and `1 + A × (2 + C + N + D)` where it is 11 or higher, evaluated"
- RULES-WIRE-124 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- RULES-WIRE-013 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8), in" -> "8 or 11), in"
- RULES-WIRE-016 [x]: "`clearing_s` and `settled_s`) from" -> "`clearing_s` and `settled_s` and, where the run parameter `R` is 11 or higher, DISPUTE fields `claim_s` and `verdict_s`) from"
- RULES-WIRE-017 [x]: "When two" -> "Where the run parameter `R` is 10 or lower, when two"
- RULES-WIRE-030 [x]: "The card" -> "Where the run parameter `R` is 10 or lower, the card"
- RULES-WIRE-072 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-078 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-SETTLE-069 [x]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-SETTLE-070 [x]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-SETTLE-071 [x]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-SETTLE-072 [x]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-SETTLE-073 [x]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-STMT-045 [x]: "is 2 or higher," -> "is 2 to 10,"; "2 or higher, when" -> "2 to 10, when"
- RULES-STMT-046 [x]: "is 2 or higher," -> "is 2 to 10,"; "2 or higher, when" -> "2 to 10, when"
- RULES-INV-004 [ ]: "When a" -> "Where the run parameter `R` is 10 or lower, when a"
- RULES-INV-036 [ ]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- RULES-INV-037 [ ]: "is 3 or higher," -> "is 3 to 10,"; "3 or higher, when" -> "3 to 10, when"
- WORLD-005 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1 the" -> "§16.1 or §17.1 the"
- WORLD-007 [x]: "of `world::generate` give" -> "of `world::generate` of a rules version of 10 or lower give"
- WORLD-243 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- WORLD-244 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 11, an"
- WORLD-303 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 11, and"; "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 11, and"; "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 11, and"
- WORLD-305 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 11, then"
- WORLD-344 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 11, an"
- WORLD-345 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 11 parameters"
- WORLD-346 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 11 parameters"
- WORLD-374 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 11, an"
- WORLD-375 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 11 parameters"
- WORLD-376 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 11 parameters"
- WORLD-377 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 11 parameters"
- WORLD-409 [ ]: "than 5, 7 and" -> "than 5, 7, 8 and"; "7 and 8, an" -> "8 and 11, an"
- WORLD-410 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 have" -> "8 or 11 have"
- WORLD-411 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 have" -> "8 or 11 have"
- WORLD-412 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 whose" -> "8 or 11 whose"
- WORLD-085 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8), or" -> "8 or 11), or"
- WORLD-088 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 11, and"
- WORLD-091 [x]: "to 5, 7 and" -> "to 5, 7, 8 and"; "7 and 8 with" -> "8 and 11 with"
- WORLD-100 [x]: "The card" -> "Where the rules version is 10 or lower, the card"
- WORLD-216 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1, or" -> "§16.1 or §17.1, or"
- WORLD-273 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-276 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-278 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 11 has"
- WORLD-279 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 11 lacks"
- WORLD-358 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-359 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 11 has"
- WORLD-360 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 11 lacks"
- WORLD-361 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 manifest" -> "8 or 11 manifest"
- WORLD-381 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-382 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-383 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 11 has"
- WORLD-384 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 11 lacks"
- WORLD-385 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 manifest" -> "8 or 11 manifest"
- WORLD-423 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-424 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-425 [ ]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8 has" -> "8 and 11 has"
- WORLD-426 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 11 lacks"
- WORLD-427 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 has" -> "8 or 11 has"
- WORLD-429 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, and" -> "8 or 11, and"
- WORLD-280 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 and" -> "8 and 11 and"
- WORLD-313 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8." -> "8 and 11."
- WORLD-325 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, then" -> "8 or 11, then"
- WORLD-109 [x]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, and," -> "8 or 11, and,"; "it is 7 or" -> "it is 7, 8 or"; "7 or 8, and W23" -> "8 or 11, W23"; "it is 8, that" -> "it is 8 or 11, and W24 and W25 where it is 11, that"
- WORLD-113 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if" -> "8 and 11, if"
- WORLD-121 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if" -> "8 and 11, if"
- WORLD-128 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if," -> "8 and 11, if,"
- WORLD-223 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 11, `world::check`"
- WORLD-225 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, when" -> "8 and 11, when"
- WORLD-281 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 is" -> "8 or 11 is"
- WORLD-282 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-283 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-284 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 11, a"
- WORLD-285 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 11, a"
- WORLD-286 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 11, `world::check`"
- WORLD-388 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 11, a"
- WORLD-389 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, where" -> "8 and 11, where"
- WORLD-437 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, if" -> "8 or 11, if"
- WORLD-438 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, if" -> "8 or 11, if"
- WORLD-439 [ ]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 11, `world::check`"
- WORLD-312 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 11, `world::check`"
- WORLD-132 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, or" -> "8 and 11, or"
- WORLD-150 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `payments`" -> "8 or 11, `payments`"
- WORLD-289 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 11, `world::mutate`"
- WORLD-445 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 11, `world::mutate`"
- WORLD-364 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 base" -> "8 or 11 base"
- WORLD-394 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 base" -> "8 or 11 base"
- WORLD-447 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 base" -> "8 or 11 base"
- WORLD-191 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8 and" -> "8 and 11 and"
- WORLD-194 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `payments`" -> "8 or 11, `payments`"
- WORLD-468 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8, it" -> "8 or 11, it"
- WORLD-469 [ ]: "version than 7 and" -> "version than 7, 8 and"; "7 and 8, an" -> "8 and 11, an"
- WORLD-470 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 have" -> "8 or 11 have"
- WORLD-471 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 have" -> "8 or 11 have"
- WORLD-472 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 whose" -> "8 or 11 whose"
- WORLD-503 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-504 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, the" -> "8 or 11, the"
- WORLD-507 [ ]: "`rules_version` is 7 or" -> "`rules_version` is 7, 8 or"; "7 or 8 lacks" -> "8 or 11 lacks"
- WORLD-508 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 has" -> "8 or 11 has"
- WORLD-509 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 the" -> "8 or 11 the"
- WORLD-510 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, and" -> "8 or 11, and"
- WORLD-511 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-512 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, if" -> "8 or 11, if"
- WORLD-513 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-514 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-515 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, when" -> "8 or 11, when"
- WORLD-516 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-517 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-518 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 11, `world::check`"
- WORLD-519 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, if" -> "8 or 11, if"
- WORLD-520 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, if" -> "8 or 11, if"
- WORLD-524 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 11, `world::mutate`"
- WORLD-526 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 base" -> "8 or 11 base"
- WORLD-527 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 11, `world::mutate`"
- WORLD-548 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8 and" -> "8 or 11 and"
- WORLD-558 [ ]: "version than 8, an" -> "version than 8 and 11, an"
- WORLD-559 [ ]: "version 8 have" -> "version 8 or 11 have"
- WORLD-560 [ ]: "version 8 have" -> "version 8 or 11 have"
- WORLD-561 [ ]: "version 8 with" -> "version 8 or 11 with"
- WORLD-569 [ ]: "version is 8, `world::generate`" -> "version is 8 or 11, `world::generate`"; "`nc-gym-card-oracle` model the rules" -> "`nc-gym-card-oracle` model that rules"; "the rules version 8, the" -> "that rules version, the"
- WORLD-584 [ ]: "version is 8, the" -> "version is 8 or 11, the"
- WORLD-585 [ ]: "`rules_version` is not 8" -> "`rules_version` is neither 8"; "not 8 has" -> "neither 8 nor 11 has"
- WORLD-586 [ ]: "is 8 lacks" -> "is 8 or 11 lacks"
- WORLD-587 [ ]: "version 8 has" -> "version 8 or 11 has"
- WORLD-589 [ ]: "version is 8, and" -> "version is 8 or 11, and"
- WORLD-590 [ ]: "version is 8, `world::check`" -> "version is 8 or 11, `world::check`"; "for every other data" -> "for every data"; "data record as" -> "data record of the kinds 2 to 8 as"
- WORLD-591 [ ]: "version is 8, if" -> "version is 8 or 11, if"
- WORLD-592 [ ]: "version is not 8," -> "version is neither 8"; "is not 8, `world::check`" -> "is neither 8 nor 11, `world::check`"
- WORLD-596 [ ]: "version 8 base" -> "version 8 or 11 base"
