# ---- refunds-specs: header and words
r(F,'Worked examples: `refunds-examples.md`. Markers','Worked examples: `refunds-examples.md`, and together with interest `refunds-interest-examples.md`, whose names begin with RI. Markers','decision 6')
r(F,'`SWITCH-…` and `REFUND-…` abbreviate','`SWITCH-…`, `STANDIN-…`, `INTEREST-…` and `REFUND-…` abbreviate','header')
r(F,'A line of the other files that says "`R` is 7", "7 or 8", "8 or lower", "2 to 8", "3 to 8" or "5 to 8" has a counterpart here for 9 and higher; every other line that holds at version 7 holds at version 9 as well.','A line of the other files that says "`R` is 8", "7 or 8", "8 or lower", "2 to 8" or "3 to 8" has a counterpart here for 9 and higher, which the last table names, and a line that cites such a line means the counterpart where `R` is 9 or higher. Every other line that holds at version 8 holds at version 9 as well.','decision 1; no line says "5 to 8" any more')
r(F,'except these: `REFUND-007` binds the pipeline,','except these: `REFUND-007` and `REFUND-093` bind the pipeline (a model that can start from a table can be held to `REFUND-093` too),','as INTEREST-065')
r(F,'\nAll sums are evaluated on exact integers.\n','''- *Charged*, *free* and the *full-balance test* are those of `interest-specs.md`.

All sums are evaluated on exact integers.

**The recount with refunds.** `REFUND-095` compares the table with the count that the paragraph *The recount* of `interest-specs.md` defines, in which refunds change what follows. The count reads no REFUND slot and neither field of `REFUND-022`: what a refund gives back follows from the ingress. Of an account `a`:

- A *counted* refund is the first accepted `REFUND` record for its REFUND slot, when an effective TICK stands after it. The step of the first such TICK credits it, after the refunds with a lower number that the step credits as well.
- A step is *in* cycle `c` when it comes after the one that cut `statement(a, c − 1)`, where `c > 0`, and not after the one that cut `statement(a, c)`, where that is cut.
- The *new part* of a counted refund is what `REFUND-039` or `REFUND-040` gives when its step is in cycle `c`. Posted in the current cycle are then the taken parts of the approval that steps in cycle `c`, up to and including this one, take in; posted earlier are those that steps before cycle `c` take in; `T` and `T_new` are summed over the counted refunds credited before it. The rest of its amount is its *old part*.
- A counted refund counts from day `p / DAY_NS` on, `p` being that of its step, as a payment does.
- Of the parts that a step in cycle `c` takes in for one approval, `x` in all, the amount `max(0, H − (L − x))` is owed from day `p / DAY_NS` on and only the rest from day `(S − 1) / DAY_NS` on. `L` is the sum of the taken parts of the approval, and `H` that of the new parts of the counted refunds that name it, over the steps in cycle `c` up to and including this one.
- `G(d)` is the greater of 0 and all that is owed on day `d` less the payments and the counted refunds that count on it. `B(d)` is the greater of 0 and the sum of parts that the paragraph gives for it, each owed from the day said here, less the new parts, as far as they count on day `d`, of the refunds credited by steps after the one that cut `statement(a, c − 1)`; for `c = 0`, of all refunds.
- `l` is the greater of 0 and `z.new_balance` less the old parts of the refunds credited by steps after the one that cut `z` that count on day `z.due_day`. It stands in place of `z.new_balance` where the paragraph says when a cycle loses grace, and in `Q(c)`.
''','decision 5, VI5')

# ---- lines that now stand on version 8
r(F,'`F` is in `0 ..= 65,535`, every other run parameter is in the range that `LIFE-040` gives for `R = 7`, and','`F` is in `0 ..= 65,535`, every other run parameter is in the range that `INTEREST-001` gives for `R = 8`, the four stand-in parameters included, and','decision 1')
r(F,'except that `R` is 7 in one and 9 in the other, whose `F` is 0','except that `R` is 8 in one and 9 in the other, whose `F` is 0','decision 1')
r(F,'which are 0 in the run with `R = 7`.','which are 0 in the run with `R = 8`.','decision 1')
r(F,'except that `R` is 7 in one and 9 in the other, whose `F` is greater than 0','except that `R` is 8 in one and 9 in the other, whose `F` is greater than 0','decision 1')
r(F,'other than 1, 2, 3, 4, 5, 6, 8 and 11, then','other than 1, 2, 3, 4, 5, 6, 7, 8 and 11, then','decision 7: ADVICE is a kind at 9')
r(F,'shall keep bits 2, 6 and 7 of `APPROVAL.legs`','shall keep bits 6 and 7 of `APPROVAL.legs`','bit 2 is the advice')
r(F,'within `0 ..= N × 99,999,999` and `LEDGER.posted_balance` (`i64` at byte 0) within `−(65,535 + F) × 99,999,999 ..= 32 × N × 99,999,999 + C × 65,535`.','within `0 ..= N × 99,999,999`, `LEDGER.posted_balance` (`i64` at byte 0) at or above `−(65,535 + F) × 99,999,999` and below `2^58`, and `LEDGER.interest_sum` (`i64` at byte 40) at or above 0 and below `2^63`.','decision 4')
r(F,'other than those that `LIFE-070` names for `R = 7` and, for a `REFUND`, bytes 0 and 4 to 19, and these only as an AUTH, a LIMIT, a LIFE or a REFUND line states.','other than those that `INTEREST-012` names for `R = 8` and, for a `REFUND`, bytes 0 and 4 to 19, and these only as an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST or a REFUND line states.','decision 4')
r(F,'from the order that `LIFE-072` gives for `R = 7`, with','from the order that `INTEREST-019` gives for `R = 8`, with','decision 3')
r(F,'other than those that `LIMIT-042` names for `R = 7`, bytes 32 to 35 and 51 of APPROVAL slots, and bytes 48 to 50 and 52 to 59 of REFUND slots, and these only as a SETTLE, STMT, LIFE, LIMIT or REFUND line states.','other than those that `INTEREST-039` names for `R = 8`, bytes 32 to 35 and 51 of APPROVAL slots, and bytes 48 to 50 and 52 to 59 of REFUND slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, INTEREST or REFUND line states.','decision 4')
r(F,'the conditions of `LIFE-096` hold for the account','the conditions of `INTEREST-040` hold for the account','decision 4')
r(F,'plus `STATEMENT.late_fee` (`u16` at byte 42) less `STATEMENT.payments`','plus `STATEMENT.late_fee` (`u16` at byte 42) plus the interest of the cycle (`INTEREST-041`) less `STATEMENT.payments`','decision 5')
r(F,'shall equal the value that `INV-002` computes for `R = 7` less','shall equal the value that `INTEREST-066` computes for `R = 8` less','decision 5')
r(F,'shall satisfy what `INV-003` demands for `R = 7`, with the equation of `REFUND-059` in place of the one for `new_balance` there (V3).','shall satisfy what `INTEREST-067` demands for `R = 8`, with the equation of `REFUND-059` in place of the one for `new_balance` there and `i(c)` as the interest of the cycle (V3).','decision 5')
r(F,'the value that `INV-004` computes for `R = 7` less','the value that `INV-004` computes for `R = 8` less','decision 5')
r(F,'the bytes that `INV-013` names for `R = 7` shall be zero','the bytes that `INTEREST-068` names for `R = 8` shall be zero','decision 5')
r(F,'the past-due marks shall satisfy `INV-031` as it reads for `R = 7`, with','the past-due marks shall satisfy `INTEREST-070` as it reads for `R = 8`, with','decision 5')
r(F,'shall satisfy `INV-036` and `INV-037` as they read for `R = 7`, with','shall satisfy `INV-036` and `INV-037` as they read for `R = 8`, with','decision 5')
r(F,'it shall evaluate VR1 to VR5 beside the invariants that `LIFE-113` names, with V2, V3, V4, V13, V20, V24 and V25 in the form of `REFUND-062` to `REFUND-067`, and name VR6','it shall evaluate VR1 to VR5 beside the invariants that `INTEREST-077` names, with V2, V3, V4, V13, V20, V24 and V25 in the form of `REFUND-062` to `REFUND-067` and VI2 in that of `REFUND-094`, name as skipped what `INTEREST-077` does, and name VR6','decision 5')
r(F,'is reported as a violation of V13 (`INV-013`) alone.','is reported as a violation of V13 (`INV-013`, and `INTEREST-068` where `R` is 8) alone.','INV-013 ends at 7')

# ---- new lines
W='Where the run parameter `R` is 9 or higher, '
Bar=W+'when a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, with `m` the smaller of `LEDGER.cycles_closed` (`u16` at byte 24) and `C`, '
day='when a settlement step processes a closed day `d`, '
new_interest=[
(84,W+day+'the card year shall add to `LEDGER.interest_sum` (`i64` at byte 40) of every account whose `AUTH.status` (`u8` at byte 0) is 1 and whose `LEDGER.grace` (`u8` at byte 57) is not 0 before the day\'s due tests the greater of 0 and `LEDGER.posted_balance − u`, with `posted_balance` (`i64` at byte 0) as it stands before the day\'s due tests, so that the refunds credited by then are in it, and `u` that of `REFUND-086` (examples RI6 and RI12).'),
(85,W+day+'the card year shall add to `LEDGER.interest_sum` (`i64` at byte 40) of every account whose `AUTH.status` (`u8` at byte 0) is 1 and whose `LEDGER.grace` (`u8` at byte 57) is 0 before the day\'s due tests the greater of 0 and `LEDGER.cycle_purchases − n − u`, with `cycle_purchases` (`i64` at byte 16) as it stands before the day\'s cycle closes, `n` the sum of `REFUND.new_part` (`u32` at byte 56) over the account\'s credited refunds whose `REFUND.credited_cycle` (`u8` at byte 50) equals `LEDGER.cycles_closed` (`u16` at byte 24) at that point, and `u` that of `REFUND-086`, whatever the old parts of the refunds are (examples RI2, RI9 and RI11).'),
(86,W+day+'the card year shall take as `u` 0 when `S = (d + 1) × DAY_NS`, and otherwise the sum, over the account\'s approvals to which the step posted an amount `x`, of the lesser of `x` and `APPROVAL.last_cycle_posted − h`, with `last_cycle_posted` (`u32` at byte 32) as it stands after the postings of the step and `h` the sum of `REFUND.new_part` (`u32` at byte 56) over the refunds credited in the current cycle, by this step or an earlier one, that name the approval, and take the same approvals, amounts and refunds for the days after a cycle close of the account in the step (examples RI8, RI11 and RI12).'),
(87,W+'when a settlement step credits refunds to an account, the card year shall have them taken into the additions of `REFUND-084` and `REFUND-085` for every day the step closes, days before the timestamp of a refund included (example RI8).'),
(88,W+'when a settlement step processes a closed day that is the `STATEMENT.due_day` (`u32` at byte 32) of the last statement of an account, the card year shall take the full-balance test of the statement as failed when what is left of it is greater than `LEDGER.cycle_payments` (`i64` at byte 48), and as not failed otherwise, equality and a rest of 0 included, also when its `STATEMENT.new_balance` (`i64` at byte 16) is greater than `cycle_payments` (examples RI1, RI3, RI4 and RI5).'),
(89,W+day+'and the full-balance test of an account\'s last statement `z` is made on that day and fails, and bit 0 of `LEDGER.grace` (`u8` at byte 57) is 0, the card year shall add `(l − LEDGER.cycle_payments) × (z.due_day + 1 − z.cut_day)`, with `l` what is left of `z`, to `LEDGER.interest_sum` (`i64` at byte 40), after the addition of day `d` (examples RI2, RI5 and RI7).'),
(90,W+'when the full-balance test of a closed day is made, the card year shall take into what is left of the statement every refund that the same step or an earlier one credited since the statement was cut, also when the timestamp of the refund lies after the end of the due day.'),
(91,W+'when a step credits a refund to an account after the step that closed the `STATEMENT.due_day` (`u32` at byte 32) of its last statement, the card year shall leave bit 1 of `LEDGER.grace` (`u8` at byte 57) unchanged until the account\'s next cycle close, also when nothing is left of the statement after the refund.'),
(92,W+'when a step credits a refund, the card year shall give back no interest: it subtracts nothing on behalf of the refund from `LEDGER.interest_sum` (`i64` at byte 40), and `LEDGER.posted_balance` (`i64` at byte 0) falls by the refund\'s amount alone, whatever the purchase has cost on the days that earlier steps closed (examples RI2 and RI6).'),
(93,W+'when a run ends after a barrier and goes on from the table committed there, the card year shall take what the running cycle of each account carries from its slots alone (`LEDGER.interest_sum`, `LEDGER.grace`, `AUTH.rate`, the last statement, the two fields of `REFUND-022` and the REFUND slots), and produce the table, the egress and the dead letters of a run that did not end, at every later barrier.'),
]
new_inv=[
(94,W+'when a CHECKPOINT is accepted in any stream (a barrier), the marks of grace shall satisfy `INTEREST-072` as it reads for `R = 8`, with the *tested balance* of a statement in place of its `STATEMENT.new_balance` (`i64` at byte 16) in every comparison: the greater of 0 and that `new_balance` less the old parts of the account\'s credited refunds whose `REFUND.credited_cycle` (`u8` at byte 50) is one more than the index of the statement and whose bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) is clear (VI2).'),
(95,Bar+'`STATEMENT.interest_sum` (`i64` at byte 56) of each `statement(a, c)` with `c < m` shall equal `Q(c)`, and `LEDGER.interest_sum` (`i64` at byte 40) equal `Q(m)`, by the count that the paragraph *The recount with refunds* defines (VI5).'),
]
line=lambda n,x:f'- [ ] **NC-GYM-CARD-RULES-REFUND-0{n}** — {x}\n'
r(F,'## REFUND: what a step changes\n','## REFUND: interest\n\n'+''.join(line(*x) for x in new_interest)+'\n## REFUND: what a step changes\n','decision 2')
r(F,'\n## REFUND: the invariant checker\n',''.join(line(*x) for x in new_inv)+'\n## REFUND: the invariant checker\n','decision 5')
rows=[('WIRE-007','002'),('WIRE-030','008'),('SETTLE-049','055'),('SETTLE-069','048'),('SETTLE-070','048'),('SETTLE-071','049'),('SETTLE-072','050'),('STMT-045','046, 047'),('INV-004','064'),('INV-036','067'),('INV-037','067'),('LIFE-051','017'),('LIFE-056','023'),
('INTEREST-001','003'),('INTEREST-004','007'),('INTEREST-012','028'),('INTEREST-018','024'),('INTEREST-019','034'),('INTEREST-020','084, 086'),('INTEREST-021','085, 086'),('INTEREST-028','086'),('INTEREST-032','089'),('INTEREST-039','054'),('INTEREST-040','056'),('INTEREST-065','093'),('INTEREST-066','062'),('INTEREST-067','059, 063'),('INTEREST-068','065'),('INTEREST-070','066'),('INTEREST-072','094'),('INTEREST-075','095'),('INTEREST-077','078')]
T[F]=T[F].rstrip('\n')+'\n\n## Lines that end at version 8\n\n| Line | Its counterpart where `R` is 9 or higher |\n|---|---|\n'+''.join(f'| `{a}` | '+', '.join(f'`REFUND-{x}`' for x in b.split(', '))+' |\n' for a,b in rows)
LOG.append((F,'(none)','table "Lines that end at version 8"','as stand-in-specs.md has them'))

# ---- refunds-design
r(H,'`mid-year-rule-design.md` (rules version 5, the request limit), `approval-parts-design.md` (rules version 7, reversal and clearing in parts)\nSpecs','`mid-year-rule-design.md` (rules version 5, the request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest-design.md` (rules version 8, interest)\nSpecs','decision 1')
r(H,'Up to version 7 no message does this','Up to version 8 no message does this','decision 1')
r(H,'Version 9 is version 7 with **refunds**.','Version 9 is version 8 with **refunds**.','decision 1')
r(H,'is the core of this document (§7.3, §7.4).','is the core of this document (§7.3, §7.4), and what it does to interest follows from that (§11).','decision 2')
r(H,'**Beside version 7.** A run with `R = 9` and `F = 0` and one with `R = 7`','**Beside version 8.** A run with `R = 9` and `F = 0` and one with `R = 8`','decision 1')
r(H,'from 4 to 5, does not exist for this version.','from 4 to 5, does not exist for this version, nor does a change between the two parts of a year (`year-change-design.md`).','decision 10')
r(H,'65,535 payments and `F` refunds are the most an account can receive.','65,535 payments and `F` refunds are the most an account can receive. From above it is bounded as in version 8, below `2^58` (`interest-design.md` §5): a refund only lowers it.','decision 4')
r(H,'The step keeps the order of `approval-parts-design.md` §7 and gains one item. For each account: window close, approvals, payments, **then the waiting refunds in ascending number**; then the closed days with their due tests and cycle closes; then open-to-buy.','The step keeps the order of `interest-design.md` §6.1 and gains one item. For each account: window close, approvals, payments, **then the waiting refunds in ascending number**; then the closed days, each with the day\'s addition to the sum of daily balances, its due tests and its cycle closes; then open-to-buy.','decision 3')
r(H,'Version 9 has no test that asks for the full balance. A version with a grace period has one, and §11 says what it has to read.','The full-balance test of `interest-design.md` §6.3 therefore asks whether the payments since the cut reach what is left of the statement (§11).','decision 2')
r(H,'It goes on showing the minimum it was cut with, also when less is required, and nothing tells the cardholder so.','It goes on showing the minimum it was cut with, and the new balance that is to be paid to avoid interest, also when less is enough, and nothing tells the cardholder so.','INTEREST-060 shows a date for the new balance')
r(H,'`new_balance = previous_balance + purchases + late_fee − payments − refunds`. `refunds` is no field:','`new_balance = previous_balance + purchases + late_fee + interest − payments − refunds`. `interest` is that of the cycle (`interest-design.md` §6.4), and `refunds` is no field:','decision 5')
r(H,'V1 to V30, VL1 to VL5 and VP1 to VP8 hold in version 9 as in version 7, seven of them in this form:','V1 to V30, VL1 to VL5, VS1 to VS6, VP1 to VP8 and VI1 to VI6 hold in version 9 as in version 8, nine of them in this form:','decision 5')
r(H,'| V13 | leaves out bytes 32 to 35 and 51 of APPROVAL, and covers','| V13 | leaves out bytes 32 to 35 and 51 of APPROVAL as well, and covers','decision 5')
r(H,'refunds of the next cycle that do not carry `AFTER_TEST` |\n','refunds of the next cycle that do not carry `AFTER_TEST`. V20 reads bit 0 of `flags`, as in version 8 |\n| VI2 | reads the *tested balance* in place of `new_balance`: what is left of the statement after the same old parts (`NC-GYM-CARD-RULES-REFUND-094`) |\n| VI5 | counts with the refunds of the ingress (§8.1, `NC-GYM-CARD-RULES-REFUND-095`) |\n','decision 5')
r(H,'The tested amount can be read from a table long after the test,','VI3 needs no other form. Who misses what is required has paid less than what is left, so a failed test of the minimum is a failed test of the full balance here too.\n\nThe tested amount can be read from a table long after the test,','decision 5, VI3')
r(H,'In a run with `R <= 8` a checker neither evaluates nor names VR1 to VR8.\n','''In a run with `R <= 8` a checker neither evaluates nor names VR1 to VR8.

### 8.1 The recount with refunds

VI5 counts `interest_sum` from the records (`interest-design.md` §8.1). In version 9 the refunds are among them, and what a refund gives back is worked out from the ingress as well: no other invariant judges `new_part` from below, so the count does not take it from the slot.

- A refund counts from day `p / DAY_NS` on, `p` being the effective TICK before the one that credits it, as a payment does.
- What one step takes in and gives back at once is owed from that same day, so that the two cancel out on every day. The rest of what it takes in is owed from its posting day.
- `G(d)`, what the account owes on day `d`, has the refunds taken off, and `B(d)`, the new purchases, the new parts.
- What is left of the statement stands in place of its `new_balance`, in the test and in the unpaid part.
''','decision 5')
r(H,'**Wrong programs that satisfy every invariant.** Among them are these. The comparison with the oracle finds them, and the examples named state the right values:','**Wrong programs that satisfy every invariant read from tables alone.** Among them are these. The comparison with the oracle finds them, and the examples named state the right values. A checker that has the ingress finds some of them as well: the recount (§8.1) works out the new parts by itself, so a wrong one shows where it changes a sum of daily balances.','VI5 counts the new parts')
r(H,'and the invariants can only bound it from above.','and what a table shows can only bound it from above.','VI5')
r(H,'A version 9 stream is well formed when it has the properties of `approval-parts-design.md` §10, and its refunds these:','A version 9 stream is well formed when it has the properties of `interest-design.md` §10, and its refunds these:','decision 1')
r(H,'| Request limit (version 5) | None: a refund is no request (RF49) |\n','| Request limit (version 5) | None: a refund is no request (RF49) |\n| Stand-in (version 6) | An approval by the network is refunded like any other: what counts is what was posted, also when that was before the advice. A refund is no request, so the counters of the network stay as they are |\n','decision 11')
a=t(H).index('**Interest** charges by the balance of each day'); b=t(H).index('**Chargebacks** take money for a purchase')
r(H,T[H][a:b],'''**Interest (version 8)** charges by the balance of each day and grants grace to an account that pays its statements in full. Its rules stand in version 9 as `interest-design.md` has them, but for what follows. The numbers in brackets are lines of `refunds-specs.md`.

1. *The balance of a day.* A refund lowers it from the day in which its window ends. When one step closes several days, the refund counts on all of them, as a payment does (087). A day of a charged cycle adds `max(0, posted_balance − u)`; the refunds are in the balance already (084).
2. *A cycle that is free of interest so far* sums up its new purchases only, less the new parts of the refunds credited in the cycle, and never less than 0: a day adds `max(0, cycle_purchases − n − u)`, `n` being the sum of those new parts (085). Old parts are not taken off there: they come off what is left of the statement.
3. *The test of the full balance* asks whether the payments since the cut reach what is left of the last statement, not its `new_balance` (088). It sees the refunds that the test of the minimum sees (090), and a refund that comes after it does not bring grace back (091).
4. *The unpaid part* that is charged for the days up to the due day when grace is lost is what is left less the payments (089).
5. *Nothing spills over.* An old part can be larger than what is left of the statement. The statement is then covered, grace is kept and the sum of the free cycle is dropped (085, 088).
6. *No interest is given back.* What was charged on a purchase before its refund stays, as a late fee does (092).
7. *Fresh money that came back at once is taken off once* (086). Behind missing TICKs a step closes days that lie before what it has just posted, and that fresh amount is left out of them. Items 1 and 2 have already taken off a refund of it, so of the fresh amount only what the refunds left is left out. For each purchase the new parts give back what earlier steps posted in the cycle first, and then the fresh amount. Of an amount `x` that the step posted there remain `x − max(0, h − (last_cycle_posted − x))`, which is `min(x, last_cycle_posted − h)`, `h` being the new parts of the refunds that name the purchase and were credited in the current cycle. `u` is the sum of these rests, and 0 on the day that ends with the step. With 30,000 owed and a purchase of 20,000 that comes back in the same late step, each closed day counts 30,000 and not 10,000 (RI11, RI12). When the step closes a cycle and further days, `u` stays the same on these: the balance has the purchase and its refund in it as before.

`refunds-interest-examples.md` works these through.

**A run that ends in the middle of a cycle** goes on from its table alone, as in version 8 (`interest-design.md` §8.2). What a cycle carries has two more places here: the two fields on an approval (§5.2) and the REFUND slots (093).

''','decision 2; INTEREST-065 names a list of slots')
r(H,'| §1, beside version 7, and a version for a whole run |','| §1, beside version 8, and a version for a whole run |','decision 1')
r(H,'| §7.6, days of a statement | 076 |\n','| §7.6, days of a statement | 076 |\n| §11, interest | 084 to 093 |\n| §8, VI2 and VI5, and §8.1 | 094, 095 |\n','new lines')
r(H,'| §8, the checker | 078 to 082 |\n','| §8, the checker | 078 to 082 |\n\nThe last table of `refunds-specs.md` names the lines of the other files that end at version 8 because of version 9.\n','new table')

# ---- refunds-interest-examples
E='refunds-interest-examples.md'
a=t(E).index('Design: `refunds-design.md` §11.'); b=t(E).index('**The run of every example**')
r(E,T[E][a:b],'Specs: `refunds-specs.md`, and `interest-specs.md` for what version 9 leaves as it is. Design: `refunds-design.md` §11. These are examples of version 9 as it stands. Every value follows from the requirement lines; no example adds a rule.\n\n','decision 6')
r(E,'and an annual rate of 36.50% for account 0. At that rate','and an annual rate of 36.50% for account 0, `rate` 3,650 on its opening. At that rate','decision 12')
r(E,'Run: `R = 9` with interest.','Run: `R = 9`.','decision 1: version 9 has interest',12)

# ---- refunds-examples
X='refunds-examples.md'
r(X,'`LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`.','`LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`. "Run" always names `R`.','decision 12')
r(X,'- `ACCOUNT_OPEN` for slot 1, limit 1,000,000, cycle day 1, stamped','- `ACCOUNT_OPEN` for slot 1, limit 1,000,000, cycle day 1, `rate` 0, stamped','decision 12')
r(X,'- Every request goes to issuer 1.\n','- Every request goes to issuer 1. `answer_ms` is 0 on both legs of each: the issuer answers in time.\n','decision 12')
r(X,'A statement line shows the fields that refunds touch;','A statement line shows the fields that refunds touch, and of `STATEMENT.flags` bit 0 (`PAST_DUE`) alone. Bit 1 (`NO_GRACE`), `STATEMENT.interest_sum`, `LEDGER.interest_sum` and `LEDGER.grace` are kept at a rate of 0 too. They are not stated here and follow from the lines on interest in `refunds-specs.md` and `interest-specs.md`;','at R = 9 flags has NO_GRACE at a rate of 0 too; asked for by the caller')
r(X,'Run: `R = 7`.','Run: `R = 8`.','decision 1')
r(X,'Version 7 knows no kind 11, and its table ends with slot 16.','Version 8 knows no kind 11, and its table ends with slot 16.','decision 1')
r(X,'| 7 | 4 | 65,536 | 2 | accepted |\n| 8 | 4 | 4 | 2 | refused |\n| 6 | 4 | 4 | 2 | refused |\n','| 8 | 4 | 65,536 | 2 | accepted |\n| 7 | 4 | 65,536 | 2 | accepted |\n| 6 | 4 | 4 | 2 | accepted |\n| 10 | 4 | 4 | 2 | refused |\n','decision 13')
r(X,'Version 7 does not read `F`.','A version below 9 does not read `F`.','decision 1')
r(X,'| 9 | 7 | refused |\n','| 9 | 10 | refused |\n| 9 | 8 | refused |\n| 9 | 7 | refused |\n','decisions 1 and 13')
r(X,'| 7 | 9 | refused |\n','| 8 | 9 | refused |\n| 7 | 9 | refused |\n','decision 1')
