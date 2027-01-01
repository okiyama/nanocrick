# Items to carry into fix rounds that have not started

Kept by the coordinator. An item is struck when it has been sent.

## From the year-change text's fix round (`cc/year-change-text` `14d2f2ed`), 30 December 19:28

Its rule for "which versions a year may change between" now tells *possible* from *offered*, and condition 4 asks that every value that can stand at `E` means the same in the newer version. Sentences in other texts that know only the pair 4 to 5 and become untrue:

- `account-openings-design.md:153` (`cc/openings-text`): sent to its fix round.
- `stand-in-complete-design.md:302` (`cc/standin2-text`): sent to its fix round.
- `entry-limits-design.md:267` (`cc/entry-text`): **for its fix round** (the table says: no; approvals of the first part lack their mark; the reason is to stand in both texts).
- `tokens-design.md` §11 (`cc/v12-text`): **for its fix round** (the table says: possible, not offered; 0 says that no token was issued).

## From the front-of-the-path fix round (`cc/fop-text` `6f4a22e4`, 30 December 20:20): the rule changed

A leg that fails the keyed check is now a dead letter, in time or late: `card.edge` rejects it at operator 0 before any account state is touched (no engine change); no log entry, no request number moved, no limit used; response code 8 is free again. The old rule is the other side of its fork 1. A second look by its inspector is asked for. The end of `fop/text/FOR-INSPECTOR.md` lists the touched sentences of four texts:

- **Tokens (`cc/v12-text`)** changes most: five examples, and its rule that the number is judged before the presentation. **For its fix round.**
- **Entry limits (`cc/entry-text`):** its sentences on a request that fails the check; and a design point: without a key, requests typed or swiped above the credit are still believed and logged (sixteen silence the account until the next settlement; one with the run's last number kills it for the run), and limits by entry method help only if they stop a request before it is logged, which that text does not do. **For its fix round: can its first operator refuse such a request before the log, and at what price to an honest cardholder.**
- **Card numbers (`cc/numbers-text`)** and **stand-in completed (`cc/standin2-text`):** sent to their running fix rounds.
- `fop/RULINGS-FOP.md`: the decline order is corrected when the second look is in.
- For the joining step: 24 of its ids are now gaps, and later texts cite some of them.

## From the disputes inspection

- Chargebacks (`cc/cb-text`) is written on `78a76198`, which has the fault "money claimed again comes off twice"; its inspection must say which of its rules rest on `DISP-071`, `074`, `075`, `084`.

## Contradictions found while the register's third issue was compiled (30 December, 19:45)

Each goes to the fix round or inspection named; the register has the entries.

- **Payments (`cc/pay-text`, being written):** the rulings page says the costlier years are 10 of 5,000, the text says 639 of 6,000; and rulings page and text differ on money of a payment that is held. **For its inspection:** which is right, from the inspector's own model; the rulings page is then corrected.
- **Front of the path (fix round running):** if forged requests come to be refused at intake, the decline order on `fop/RULINGS-FOP.md` no longer holds as written. The author's page must restate the order; the rulings page is then corrected.
- **Refunds and disputes:** a refund after a dispute credit can repay one purchase twice until both texts are on one line (join step 11; "a ruling is needed" in `join/MERGE-ORDER.md`). **Ruled at 20:35 (coordinator's working reading; Julian has not seen it): the surplus rule.** A refund is credited in full; a dispute credit is taken back only by what refunds and credits together are above the posting. The reason: it is the same figure read in both orders. A dispute that ends after a refund credits at most what is left of the posting; a refund that comes after a dispute credit must leave the same total, or the cardholder's money depends on which arrived first (600 posted, refund 300 then a dispute upheld for 300: 600 back; the lesser rule in the other order: 300 back). The other reading (the lesser of refund and credit, proposed by the inspection of version 11) is the fork: it presumes that a refund answers the disputed matter, as a merchant's side would argue with "credit already issued"; that argument belongs to the exchange of version 23, where the merchant's side can make it. Case in cents for the register: 60,000 posted, 30,000 credited after a dispute, a refund of 40,000: surplus takes 10,000 back and the cardholder has 60,000; lesser takes 30,000 back and leaves 40,000. (An earlier line here, written at 19:45, named the lesser rule; it is replaced.)
- **Disputes and chargebacks** differ on a credit taken back: **for the chargebacks inspection and join step 23.**
- **Kinds of authorization (`cc/v13-text`, under inspection):** the text lets a final amount be raised by a further request, against the draft's question 9 (only estimates can be changed). **For its fix round:** the author states which and why; the working reading stays "only estimates" unless the text shows a case that needs the other.
- **Tokens' rulings page** contradicted the text on whether the cause of a decline can be read from the table: corrected on the page (it cannot; only the data stream tells).
- **Author's and inspection pages with unfilled placeholders** (account changes, chargebacks, credit balance; card numbers, openings, stand-in completed, tokens, disputes inspections): each is filled when its agent hands back; the coordinator checks by search for `@` placeholders before a page is called final.

A note on times: headings the coordinator wrote between 18:50 and 19:45 on 30 December carried guessed clock times up to ninety minutes ahead; they were corrected to the commit times at 19:50.

## For the joining steps (traps the authors named)

- **Second rate (`cc/rate-text` `5b8305a6`):** do not rerun its `shared_edits.py`; it would undo the fix round. (Step 16 should delete or disarm the script on the line and say so.)
- **Version 7's vectors:** the 170 `approval-parts` vectors lack stand-in; no version 7 oracle is tested with them until rewritten (model lane).
- **Front of the path:** 24 ids are gaps after its fix round; later texts cite some.

## Open figures between texts (30 December, 21:05)

- **Example RD3** (a refund and a dispute on one purchase): the refunds text (version 9, §11) says 110,000, `disputes-refunds-examples.md` (version 11) says 80,000. **Settled: 80,000** (the disputes inspector's second look, under the surplus rule; that inspector withdrew the lesser rule and agrees with the surplus rule). The refunds text's §11 changes at join step 11, or in its own second look if its inspector reaches it first.
- **Openings (`cc/openings-text`):** up to 108 of its 110 new ids collide with a sibling branch (they move by script); its fix round's first commit is `26567cd3`; the inherited start-of-term line comes through the line (`LIFE-117` of version 7).

## Sent (30 December, 21:23)

Fix rounds started from the inspectors' pages as they stood (each complete but for its Rust run): kinds of authorization (13), tokens (12), acquirers (19). The items above for tokens (the changed rule of version 10; the mid-year sentence) and for kinds of authorization (a final amount raised by a further request) went with them. Entry limits' items went with its fix round at about 20:49. Still to send when their inspections report: payments (15), credit balance (14), chargebacks (23), account changes (24).

A class of fault to tell every remaining fix round: an old `[x]` line that names no version, or says "or higher", and forbids what the new version does. It has blocked versions 7, 9, 11, 12, 13, 16, 17, 19, 21, 22 and the year change. The inspector of version 13 wrote a script that holds every such line against the right tables of the examples (`v13/text-inspect/model/old_lines_v13.py`); the joining steps should run its kind at every step.

## Version 9 is final (31 December, 12:08)

Second look: MERGE at `cc/v9-text` `0a0e6de1`. For join step 11 (disputes onto the line): refunds design §11, line 337, "only the rest of the disputed amount comes off as well" becomes "no more comes off beside it than what the statement still charges for the purchase" (RD3 is 80,000; both inspectors get it); `DISP-142` cites `REFUND-083`. Not blocking, for the code lane of version 9: need 7 misses a late step that also cuts a statement (the inspector's page, "Second look").

## Statement (22) passed its second look (15:39, 31 December): for the joins of 11 and 22

MERGE at `cc/statement-text` `10478aff`. To settle where disputes (11) and the statement (22) meet, from the statement inspector's "Second look":
- `DISP-145` is still not enough for a moved payment: it needs two cycles (entry and correction), and the payment must leave the cycle it entered. As worded, example J1's right balance comes out wrong.
- Late payments on the corrected statement count in disputes but not in the statement text.
- One sum rule is needed: `late_sum` or `DISP-079`.
- An order is needed between "places" (where another correction enters) and disputes.
The first of these also went to the disputes inspector's third look.

## For the joined line, from the acquirers fix round (16:09, 31 December)

The acquirers author says `WORLD-007`, `WORLD-100` and `ENGINE-TICK-031` are still wrong on `cc/line` (lines that name no version and are false from version 9 or later), and found `WORLD-287` false as well. To check and repair on the line at the next joining turn, before the second family.

Confirmed by the acquirers inspector's second look (16:19, 31 December): on `cc/line` `WORLD-007`, `WORLD-100` and `ENGINE-TICK-031` are still wrong; `TICK-031` must say 4 or 5, not 4 to 6. Also for the line: `RULES-SETTLE-051` to `-054` never say which bank the request uses (false from version 19; the acquirers text repairs them, the join carries it).

## A hole between credit balance (14) and chargebacks (23), for the owner and the last join (16:59, 31 December)

From the credit balance inspection: charges posted after their hold has ended: each of the two texts leaves that case to the other. Neither author designs it; the credit balance author writes the smallest case and what each text does today. To settle at the last join or by the owner.

## Version 13 passed its third look (17:08, 31 December): for join step 13

MERGE at `cc/v13-text` `e26ff640`; the text is final. For the join: the start of term (arrives with version 7's fix on the line), moved ids and double ids (`moved.py` beside `out/v13/text/FOR-INSPECTOR.md` is safe; pass it the head of `cc/line`, its default is older). One wording for the joining agent to carry: fork 12 says invariant VK10 "would have to go" under the wider late-reversal rule; the inspector says VK10 could be weakened to bounds instead, so the sentence is too strong. The owner's paragraph is in the inspector's "Third look".

## Payments (15) and the statement (22), for the last join (17:13, 31 December)

From the payments inspection: if a corrected payment comes back (is returned), neither text says what happens to the interest given back; and HISTORY is too short once a payment is moved three days or more. The payments author writes both as open questions with their smallest cases.

## Chargebacks (23) passed its second look (17:14, 31 December): fit to join, not a base for code before it is joined with the passed disputes text

At `cc/cb-text` `ad75ea3f`. Held for one last author round **once the disputes text has passed its fourth look** (so that it is done once, against the final disputes layout):
1. Reword `CHARGEBACK-129`: over `cc/v11-text` `df5829d6` it changes accounts without any order (1,170,000 for 990,000), and no example shows it.
2. Add the inspector's worked example, a pair with two claims. The author's list of readers of the old DISPUTE slot misses six, among them `ENGINE-TICK-060` and `chargebacks_b.py`.
3. Give DV11 the "left" of `CHARGEBACK-040`.
4. The value check does not read `CHARGEBACK-128` and `-129` at all; of 11 new planted wrong values in lines it claims to read, 5 pass.
5. "An open chargeback bars a claim" (costs the cardholder 60,000 plus a late fee) is caught by RB37 to RB40 and by no invariant: add the invariant or say why none can.

## Break numbers clash between version 4 and version 5 (17:27, 31 December): for the merge of v4 into v5

On `cc/v4` (`feaac24e`): B-105 "five suites could be left out of cargo test", B-106 "attack errors could build its pipeline without assemble", B-107 "run --fresh and compare removed files and then refused a manifest of rules version 4". On `cc/v5-join` (`cad10849`): B-105 is that last one, B-106 "run blames the partition for a manifest of a rules version it does not know", B-107 "check reports violations over a correct run of rules versions 3, 4 and 5". At the merge the version 5 entries B-106 and B-107 take the next free numbers (B-108, B-109 if version 4 has added none by then), and version 5's B-105 is version 4's B-107. The version 5 inspector lists the clashes exactly.

## Credit balance (14) and account changes (24): a payout after a cut of the limit

From the account changes inspection: the payout rule after a cut can still pay 50,000 and leave 60,000 owed on a limit of 10,000; neither text has a requirement line for it. The account changes author writes the fork with readings and prices; to settle at the last join.

## A claimed fault in the final disputes text's checker (17:51, 31 December)

From the chargebacks author (`out/chargebacks/text/NEED-OF-DISPUTES.md`, last section): DV11 (`DISP-152`) raises a false alarm when an account is opened, or the claimed part arrives, between the TICK that refused a claim and the CHECKPOINT. Four looks at the disputes text did not see it. Sent to the joining agent (to check, and if real to repair on the line within step 11, under its own heading in `steps/11.md`) and to the chargebacks inspector (to confirm independently). `cc/v11-text` `d7646ce1` is not changed.

## Chargebacks (23) is final at `cc/cb-text` `89e4048e` (17:57, 31 December): for join step 23

Third look: fit to join. For the step:
- `CHARGEBACK-129` needs no new byte if `credited_on` holds the verdict's day; that needs a version 23 form of `DISP-066` and `DISP-130`. If that is refused: a `u16` in DISPUTE bytes 36 to 39 (not granted), or 895,000 for 920,000 behind missing TICKs.
- The author's list of readers of the old DISPUTE slot, plus `DISP-066`.
- The value check is still weak: of five wrong values planted in lines it does not read, four are noticed by nothing (109 of 219 lines unread by it).
- RB65 and RB47 alone catch the last two wrong programs that pass every invariant.
- DV11's false alarm in the disputes text is confirmed real by this inspector; repaired on the line at step 11.

## Credit balance (14) is final at `cc/v14-text` `14b43681` (18:41, 31 December): for join step 14

Second look: MERGE. Two small things for the step: `PAYOUT-116` needs a colon; one price in the author's note on fork 1 is from the old seed of the set `credits`. The floor of that set holds with seed 2 (smallest row 6) and would not with seeds 1, 3 or 17 (2, 1, 2): recheck it if the generator changes. Not verified by the inspector: 197 of the 237 long older lines the author read only in part. The hole of charges without a covering hold: call 38 in `CALLS-IN-MESSAGES.md`.

## The joined model's second part is ready to land on the line (18:55, 31 December)

Branch `cc/line-model` at `9f23718f` (from `f0302cba`; it changes only `gym/card-year/third-model/joined/` and the five `vectors.json` of front of the path, tokens, stand-in completed, entry limits and card numbers; checked). Page: `out/vfinal/join/model-task/PART-2.md`. For the joining agent's next turn, after steps 11 and 13:
1. Merge `cc/line-model` into `cc/line`.
2. Land the example rows the page gives: for eight misreadings that escape every current example (`LIFE-086`, `LIFE-119`, `STANDIN-125`, `-132`, `-151`, `INTEREST-031`, `REFUND-041`, `REFUND-086`; W01 covers `ENTRY-029`); W01 to W11; T1 to T14 and U1.
3. The set `standin-parts`: the drafted lines with the three changed values that fill row 5 of its floor; the five wrong programs show.
4. Lift the "stale" marks from the five vector files; the two old scripts failed because their inputs changed later, not by the join.
5. Thin, to state on the line: versions 10 to 21 have streams but no generated world; few streams cover interest in a charged cycle.
Not verified by the model agent: no Rust; the project's invariants on the new worlds and vectors; the page readers on the new rows; part 1's full `examples` run at the end.

## Account changes (24) is final at `cc/changes-text` `495d6b45` (19:25, 31 December): for join step 24

Third look: MERGE. The coordinator's stop condition was not met: version 14 alone also pays 0 in L24 (`PAYOUT-037`, `-049`, HR-C2; its CB15), and version 24 can never pay less than version 14 alone. For the step: the decision page should give the figure for extensions of version 13 (the worked case overpays 50,000; two bytes cannot fix it); two swapped words in `CHANGE-070` that no check notices; the author's list of version 14 lines that get a new form at 24 is complete; `LIFE-117` arrives with the line (L5, L17, R1, R13 rest on it). Not rerun by the inspector: the author's `payouts`, `misreadings`, `compare`, `order`.

## Every text of the line is final (19:25, 31 December)

| Version | Branch | Head |
|---|---|---|
| 6 stand-in | `cc/v6-text` | `0228d4dd` (on the line) |
| year change | `cc/year-change-text` | `79daa218` (on the line) |
| 7 reversal, parts | `cc/v7-text` | `de7851bc` (on the line) |
| 8 interest | `cc/v8-text` | `01e71e5e` (on the line) |
| 9 refunds | `cc/v9-text` | `0a0e6de1` (on the line) |
| 10 front of the path | `cc/fop-text` | `7d730d73` (on the line) |
| 11 disputes | `cc/v11-text` | `d7646ce1` (step 11 running; DV11 repaired on the line) |
| 12 tokens | `cc/v12-text` | `e80b6235` (on the line) |
| 13 kinds of authorization | `cc/v13-text` | `e26ff640` (step 13 running) |
| 14 credit balance | `cc/v14-text` | `14b43681` |
| 15 payments | `cc/pay-text` | `1e0409fd` |
| 16 second rate | `cc/rate-text` | `8a5eca49` |
| 17 stand-in completed | `cc/standin2-text` | `16ac06d9` (on the line) |
| 18 openings | `cc/openings-text` | `10ed4274` |
| 19 acquirers | `cc/acq-text` | `aabfb6c0` |
| 20 entry limits | `cc/entry-text` | `97918035` (on the line) |
| 21 card numbers | `cc/numbers-text` | `98b5c0b0` (on the line) |
| 22 statement | `cc/statement-text` | `eeabad44` |
| 23 chargebacks | `cc/cb-text` | `89e4048e` |
| 24 account changes | `cc/changes-text` | `495d6b45` |

Join order left: 11, 13 (running), 14, 15, 16, 18, 19, 22, 23, 24; then the last join and the questions between texts collected in this page.
