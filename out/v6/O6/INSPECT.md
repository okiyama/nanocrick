# O6 inspected: the oracle lane of rules version 6

Inspector's page for the branch `cc/v6-oracle` at `eddd4645` (the oracle `gym/card-year/oracle`, crate
`nc-gym-card-oracle`, taken from `cc/v6` at `a3964d8f`). Written on 2 January 2027 by a fresh inspector who
read the rules design of version 6 and the oracle's code before the author's pages. Scripts, patches and logs
are under `inspect/` beside this page. Nothing on the lane's branch was changed, nothing was committed or
pushed.

## Verdict

**Merge.** As far as my evidence reaches, the oracle is right at rules version 6 and is written from the rules
leaf: 24 hand-settled cases of my own, 24 as worked by hand; the whole suite 704 passed, 0 failed, from a
clean build with the machine alone; 51 of 63 plants of my own red under the tests `MARKS.txt` names, and 4 of
the 12 others red under other tests of the suite. I found no defect of the oracle and nothing that has to
change on the branch before the merge.

The verdict has one open end, and it is the first finding: **eight plants that stayed green under their
named tests were built but not run against the whole suite**, because the shared slots were shut for most of
the morning and the coordinator ended the work. Until they are run it is not known whether a test sees them.
If one stays green, that is a gap in the tests of a line, not a defect of the oracle: for five of the eight
my hand cases settle the same behaviour and the oracle has it right. The commands are in the section "Built
and not run".

Counts: hand cases 24 of 24 right (14 tests). Plants under their named tests: 63, of them 51 red and 12
green; of the 12 green, 4 seen by the whole suite, 8 not run. Ten more plants at version 6 alone against the
whole suite: 10 red. The 37 left-out tests at version 6: 37 red as the author says, 8 of them green once two
writes of version 6 are taken out. Whole suite: 704 passed, 0 failed.


## Findings, in order of weight

1. **Eight plants are green under the tests that `MARKS.txt` names for their lines, and unrun against the
   rest.** Places: `gym/card-year/oracle/src/settle.rs:282` (I20), `:298` (I22), `:200` (I24), `:166` (I25),
   `:253` (I32), `:184` (I54), `src/legs.rs:215` (I33), `src/plan.rs:68` (I42); the lines are in the table of
   section C. How to see it: `inspect/plants/<id>/result` has the named tests, all `ok`; the whole-suite run is
   the command in "Built and not run". What it costs if left: for `STANDIN-063`, `-066`, `-068`, `-069`, `-071`
   and for `LIFE-011`/`-017` at 6, the row of `MARKS.txt` says more than is shown, because its plant is one
   defect and mine is another on the same line. Four plants of the same kind that I could still run (I12,
   I15, I17, I18) were all seen by tests that `MARKS.txt` does not name, so I expect most of the eight to go
   red; I42 I expect to stay green, rightly (finding 8).
2. **`9df4fb09` lowered five floors of the tests of version 6 after the code was in, four of them without
   need.** Place: `gym/card-year/oracle/tests/standin.rs:596, 666, 690, 823, 861`. How to see it: `git show
   9df4fb09`, and my measuring variant M01 (`inspect/plants/M01/`), which makes each floor report its count:
   `network_next` written 53,744 times (floor 100, before 1,000); 216 barriers (20, before 40); 759 dead
   letters at the first version (100, before 200); 385 changed at the first seed (50, before 100); and for
   `each_record_changes_its_own_bytes_and_the_counters_stay_within_their_limits` 59 approvals of the
   network, 45 resets, 645 kept, 840 advices (floors 50, 30, 100, 100; before 300, 50, 500, 100). The commit
   says openly that the floors are "set below what was found". What it costs: the test of the bytes each
   record may change at 6 stands nine approvals above a floor that was cut to a sixth; a later change of the
   drawn streams can thin it to nothing that counts without a red test. The four floors that the counts
   still clear can go back to what they were. The second agent's test at barriers meets far more (666 open
   approvals of the network by his count), so no line hangs on this today.
3. **`SETTLE-009`, `-057`, `-058` are in O6's list by mistake** (section E.2). Place:
   `docs/intent/gym/card-year/rules/rules-specs.md`, the three lines; `LINES-BY-LANE.md` §4. Cost: three
   lines stay open at the join that no lane can prove at 6. Not this lane's to correct.
4. **Two behaviours of the oracle have no sentence, and tests stand on them** (sections B and E.3): the
   order in which the four parameters are refused (`src/plan.rs:108-121`; the test
   `a_stand_in_parameter_outside_its_range_is_named` asserts it under `@spec PROOF-1354`, which does not state
   it), and that `from_table` takes a table no model made (`src/lib.rs:139-150`; the tests of `STANDIN-037`,
   `-038` and `-051` use such tables). Cost: a later author who reads §9.1 strictly may change either and
   turn tests of other lines red. The sentences belong in proof-design §9.1.
5. **The sentence of example S64 is wrong, its table right** (section E.4; `stand-in-examples.md:880`). Cost:
   a reader expects the kill case over S64 to show a lost sum by an outcome. The rules leaf's to correct.
6. **`at_version_6` never switches its flag off** (`src/at_six.rs:27-30`, `tests/at_six/mod.rs` the same;
   section D). Cost: none with a harness that gives each test its own thread; wrong results without a word
   under one that does not.
7. **The list of left-out tests has one wrong label, and three halves of tests were dropped that could run
   at 6** (section E.1, rows 14 to 16). Two lines on a malformed `PAYMENT` (`WIRE-132`, `WIRE-133`) are held
   at 6 by one run each. Cost: thin, not missing.
8. **`PROOF-597` cannot be broken in one direction today.** Its text allows versions up to 21; the oracle
   accepts 1 to 6. My plant I42 (version 20 accepted) breaks nothing the line says, and its three named
   tests stay green. The author says the same under his smaller points. Cost: none now; the line is proved
   again with each version.
9. **In the first part of `MARKS.txt`, "a test that cites the line" says little.** The 69 example tests
   share one block of `@spec` comments (`tests/standin.rs:26-45`) that names nearly every stand-in line, so
   any example that goes red "cites" the line of any plant. What holds a line is the plant, and a second
   plant on another side of the line (mine) is what showed which tests see it.


## A. Hand-settled cases

The cases are tests of my own, `inspect/insp_hand.rs` (14 tests, copied into `gym/card-year/oracle/tests/` of my
clone, with a record builder and a CRC of my own; `h00` shows that the builder writes the 128 bytes and the CRC
`0xEB725BA7` that `STANDIN-025` prints). They use only `Params`, `Model::new`, `Model::from_table`, `push`,
`slots` and `record_crc`. Each value in the column "by hand" was worked out from `stand-in-design.md`,
`stand-in-specs.md` and the earlier rules pages before the run, and stands in the test as the expected value.

My run parameters (none is the author's): `A = 3`, `START_DAY = 21,200` (17 January 2028), `DAYS = 20`
(`C = 2`), `N = 24`, `I = 2`, `R = 6`, `RUN_TAG = 0x5EED0606`, late fees 2,900 and 3,900, `HOLD_DAYS = 3`,
`STANDIN_TIMER_MS = 1,500`, `STANDIN_MAX_AMOUNT = 7,000`, `STANDIN_DAY_SUM = 16,000`, `STANDIN_DAY_COUNT = 3`.
Account 0 (limit 50,000, issuer 1) and account 1 (limit 10,000, issuer 2) are opened at 02:00 of the first day;
account 2 is never opened. "net" is (`standin_sum`, `standin_count`, `network_next`, `window_next`,
`decision_log`, `holds_window`) of an AUTH slot; an approval is (`legs`, `state`, `response`, `flags`, `hold`,
`posted`, `settled_s`). Cases H5 and H14/H15 use runs of one account with other limits, given in the row.

| Case | What is sent | By hand | Oracle |
|---|---|---|---|
| H1a | account 0, request 0, 5,000, answer after 1,500 ms (exactly the timer) | in time; issuer approves, code 1, emitted; net (0, 0, 1, 1, `0x1`, 5,000) | the same |
| H1b | request 1, 5,000, answer after 1,501 ms | late; network approves, code 6, emitted; net (5,000, 1, 2, 2, `0x61`, 5,000): nothing held in the window | the same |
| H2a | request 2, 7,000 (exactly the greatest amount), never answered | code 6, emitted; sum 12,000, count 2 | the same |
| H2b | request 3, 7,001, late | code 7, not emitted; counters unchanged, `network_next` 4 | the same |
| H3a | request 4, 4,001, late (sum would be 16,001) | code 7; counters unchanged | the same |
| H3b | request 5, 4,000, late (sum exactly 16,000, third approval) | code 6, emitted; net (16,000, 3, 6, 6, `0x677661`, 5,000) | the same |
| H3c | request 6, 1 cent, late | code 7 (sum and number both used up) | the same |
| H4 | account 2, never opened: requests 0 to 2 of 100 late, request 3 late, request 4 in time | three approvals of the network, emitted (it does not know the account); the fourth declined 7; the one in time declined by the issuer with 3; net (300, 3, 5, 5, `0x37666`, 0) | the same |
| H5 | one account; timer 0 with all limits 0; then limits (5, 5, 0), (5, 0, 5), (0, 5, 5), (5, 5, 1) | answer after 0 ms is in time at timer 0, after 1 ms late; a limit of 0 never approves, each of the three alone; 5 cents with amount 5, sum 5, number 1 is approved and the next cent is declined | the same |
| H6 | account 1 (issuer 2), request 2 sent to issuer 1, never answered | not routed: code 4 whatever the answer time; counters 0; `network_next` 3 | the same |
| H7 | account 1: request 5 late; request 3 late; request 4 in time; request 1 late | 5 approved (6); 3 declined 7, a higher number has passed; 4 is the issuer's to decide, code 1, emitted, 200 held; 1 declined 7; net (200, 1, 6, 6, `0x617470`, 200) | the same |
| H8 | request 5 of account 1 again, with another amount | a repeat: no egress, no byte of the table changes | the same |
| H9 | record legs whose answer time differs from that of the request; a record leg with record byte 84 not zero; a request with byte 127 not zero | the answer time of a record leg changes nothing; the other two are dead letters with reason 11, op 0, and leave the approval untouched | the same |
| H10 | record legs for requests 0 to 3 of account 0 and 4, 5 of account 1; advices for request 1 (amount 1), 5 (no record leg), 3 (a decline), and for request 7 of account 2, which nobody made; TICK at 12:00 of the first day | request 1: OPEN, hold 5,000 (the amount of the request, not of the advice), `settled_s` 129,600, `legs` 5; request 2: PENDING, response 6, no hold; request 3: DECLINED; request 5: PENDING (`legs` 4); account 0 `confirmed_holds` 10,000, `open_to_buy` 40,000; account 1 `open_to_buy` 9,800; counters as before, the step closes no day; approval 7 of account 2 holds the bit 4 alone; `recon_breaks` 0 | the same |
| H11 | a late request of 1 cent at 13:00; TICK at midnight; a late request of 7,000 at 01:00 | the first is declined 7, the counters of the day stand; the step at midnight sets sum and count to 0 for all three accounts, the unopened one too, and leaves `network_next`; the second is approved again | the same |
| H12 | TICK one second before three days after the step at noon; TICK at the third day's noon; TICK at the next midnight | after 259,199 s the holds stand; the step at the full term closes no day and expires nothing; the next midnight makes them EXPIRED, `settled_s` 432,000, holds 0, `open_to_buy` 38,499 and 9,850; the unadvised approval and the advised one without a record leg stay PENDING past the term | the same |
| H13 | clearings of 5,001 for the advised request 1, of 6,500 for request 2 with its advice in the same window, of 150 for request 5 of account 1 before any advice; the advice for that one a window later | request 1 CLEARED with `OVER_CLEARED`; request 2 confirmed and CLEARED in one step, no flag; request 5 of account 1 CLEARED with `NO_APPROVAL`, and the late advice sets the bit and heals nothing; `posted_balance` 11,501 and 150; `open_to_buy` 33,499 and 9,650 | the same |
| H14 | one account, defaults of the page, sixteen requests fill the log; request 16 late, 100; its record leg; TICK | beyond the log the network approves: sum 300, count 3, nothing emitted, no log entry; the step gives it response 15 and DECLINED; `recon_breaks` 1 (two approvals of the issuer without a record leg) | the same |
| H15 | the same account with a request limit of 3: request 0 late, 1 and 2 in time, 3 in time, 4 late (100), 5 late (30,000) | the late request counts for the limit; request 3 gets 5; request 4: the limit refuses but the network's approval stands (6, emitted); request 5: the network's 7 stands; `cycle_requests` 3, `limit_next` 6; the reset at the day's end leaves `cycle_requests` | the same |
| H16 | one stream without answer times and without advices, at `R = 5` and at `R = 6` (22 records, both kinds of decline, a limit, clearings, three steps, two CHECKPOINTs) | every outcome equal; the tables equal but for `network_next`, which is 0 at 5 and equals `window_next` at 6; at 5 an answer time and an `ADVICE` are dead letters with reason 11 | the same |
| H17 | run parameters at their edges | 4,294,967,294 / 99,999,999 / 99,999,999 / 255 accepted, all four 0 accepted, no order among the limits; 4,294,967,295, 100,000,000 (twice) and 256 refused with the parameter's name; versions 0 and 7 refused; at 5 the four fields are not judged | the same |
| H18 | advices that are refused: `domain_id` other than `approval_slot`; an AUTH slot; the account of another; account slot 0; record byte 80 not zero; amount 0 and 100,000,000; kind 8; a clearing with an answer time; an advice stamped at `END_NS` | each a dead letter with reason 11, op 0; amount 99,999,999 accepted; the approval keeps the bit of the one good advice alone | the same |
| H19 | `from_table` with the image of a CHECKPOINT at 13:00 (counters 16,000 and 3), then the rest of the day | the same table at midnight as the run that never stopped; a CHECKPOINT with the old `sequence_id` is a dead letter with host reason 9; a table one byte short is an `Err` | the same |
| H21 | example S64 after its CHECKPOINT, from the image, from the image without the two counters, from the image without `cycle_requests` (section E.4) | the state row of 11:00 as the page has it; without the counters every outcome is the same and only AUTH bytes 32, 33 and 38 differ at the end; without the count of the limit request 2 is approved | the same |

All 24 rows came out as worked by hand: the 14 tests pass, 0 fail (`inspect/logs/hand.log`; run with the machine alone, see the section on where runs were made). To run them again: copy `inspect/insp_hand.rs` to `gym/card-year/oracle/tests/` of a clone at `eddd4645` and run `cargo test -p nc-gym-card-oracle --test insp_hand`. The design has no year that changes from 5 to 6 to be built now, so the "version change" case of the brief is H16 (the two versions side by side over one stream) and the observation below.

One observation outside version 6 as it is built (`h20`, printed, not judged): a table of a run at version 5
handed to a model of version 6 through `from_table` has `network_next` 0 below `window_next`. The run printed: after the change the AUTH slot has (`standin_sum`, `standin_count`, `network_next`, `window_next`) = (0, 0, 0, 2); a late request 2 is approved by the network and `network_next` becomes 3. The
year that changes from 5 to 6 is in the text (`year-change-design.md`, `SWITCH-054` on) and not to be built
yet (`LINES-BY-LANE.md` §9), so this is nothing against the lane; whoever builds that change must level
`network_next` at the change and cannot take `from_table` as it is for it.

## B. Is the oracle written from the rules alone?

I read `stand-in-design.md` and `stand-in-specs.md` whole, then `plan.rs`, `record.rs`, `legs.rs`, `settle.rs`
and `lib.rs`, before the author's pages. Every constant, every order and every branch that version 6 added to
the five files has a sentence or a line in the rules leaf or in proof-design §9.1, with two exceptions, both of
which the author names himself (section E.3):

1. **The order in which the four stand-in parameters are refused** (`gym/card-year/oracle/src/plan.rs:108-121`):
   after `HOLD_DAYS`, in the order timer, amount, sum, count, the number of slots last. No sentence states it.
2. **What `Model::from_table` refuses** (`gym/card-year/oracle/src/lib.rs:139-150`): parameters that `new`
   refuses and a table of another length; it accepts any content and any `epoch`. No sentence states it.

Things I looked for and did not find: a tie-break among the three limits of the network (the code tests
number, amount, sum, count in one conjunction and gives one code, 7, so no order shows); arithmetic other than
"on exact integers" (`legs.rs:243-250` adds in 64 bits, as `STANDIN-037` and `STANDIN-038` say); a default for a
stand-in parameter inside the oracle (there is none; the defaults 2,000 / 20,000 / 50,000 / 5 stand only in the
test helper `at_six`); a response code, a flag or a byte that the rules do not name.

## C. Plants

63 plants of my own, each one replacement in `gym/card-year/oracle/src` at a place and with a defect that I
chose before I opened the author's plant scripts (`inspect/plants-def.sh`; the patch of each is
`inspect/plants/<id>/patch.diff`). 39 break a stand-in line (I01 to I39), 5 a `PROOF` line of version 6 (I41
to I45), 19 an older line or a held `PROOF` line at version 6 alone (I46 to I64). Each was built apart
(`inspect/plants-build.sh`) and run under the tests that `MARKS.txt` names for the lines it breaks, and no
others (`inspect/plants-run.sh`; for part 1 of `MARKS.txt` those are the first four tests that went red under
the author's plant). I read the first message of every red plant: each is red for the behaviour planted,
none for a time limit or a panic elsewhere.

**51 red, 12 green.** A green plant under the named tests is not yet an unheld line: the named tests are
four of many. For each green plant I built the whole suite with the same patch (`inspect/greens-whole.sh`);
four were run in a shared slot before the work was ended.

| Green plant | Line | Under the whole suite | Which line is unheld |
|---|---|---|---|
| I12 | `STANDIN-043` (late and not routed is counted by the limit) | 2 red of 704: `s55_a_late_request_with_the_wrong_issuer_at_a_limit_that_is_used_up`, `the_page_is_run_whole` | none; held by example S55 alone |
| I15 | `STANDIN-051` (a request below the window changes nothing) | 9 red, among them `s17`, `s19`, both tests at barriers | none |
| I17 | `STANDIN-062` (advised, no record leg: waits) | 5 red: `s37_a_missing_record_leg`, `s52`, `a_pending_approval_of_the_network_is_confirmed_when_it_is_advised_and_…`, the barriers, the page; and my H10, H12 | none |
| I18 | `STANDIN-059` (the hold is the amount of the request) | 3 red: `s69_advice_and_smaller_clearing_in_one_window`, `a_pending_approval_of_the_network_…`, the page; and my H11, H12 | none |
| I20 | `STANDIN-063` (an advised decline of the network is DECLINED) | **not run** | not known; my H10 has the case and the oracle is right |
| I22 | `STANDIN-066` (a late advice takes no flag back) | **not run** | not known; my H12 (H13d) has the case and the oracle is right |
| I24 | `STANDIN-068` ("however many days it closes") | **not run** | not known |
| I25 | `STANDIN-069` (an ignored TICK leaves the counters) | **not run** | not known |
| I32 | `STANDIN-071`, `SETTLE-017`, `-018` (a break in a window whose log holds a 6 is counted) | **not run** | not known; my H14 has the case and the oracle is right |
| I33 | `STANDIN-047`, `-053` (an approval of the network is emitted, whatever its amount) | **not run** | not known; the plant needs an amount that 7 divides, and the drawn streams have none (1, 100, 5,000, 10,000, 20,000, 20,001, 30,000); my H2a (7,000) has one |
| I42 | `PROOF-597`, `WIRE-124` | **not run** | none expected: the plant breaks nothing the line says (finding 8) |
| I54 | `LIFE-011`, `LIFE-017` at 6 (a term ends after its full length, not a second earlier) | **not run** | not known; the seven named runs at 6 step on whole days, where a second does not show; my H12 steps one second before the term and the oracle is right |

One thing the author's page doubts and a plant of mine answers: he found no plant that the assertion of VS5
(`STANDIN-077`) catches before that of VS6. I34 (a request in time taken for late once the day's number is
used up) is caught by VS5's own assertion: "VS5: seed 1, record 102, …" in
`the_barriers_of_a_stream_that_meets_the_conditions_hold_vs4_vs5_and_the_flags_as_well`.

All 63, in the order of their ids. "Red of run" counts the named tests; a line id with `RULES-STANDIN-0xx`
in `MARKS.txt` is written `STANDIN-0xx` here.

| Plant | Place | What the plant does | Lines it breaks | Named tests: red of run | First red test, or what saw it |
|---|---|---|---|---|---|
| I01 | `src/legs.rs:240` | the timer is one millisecond longer: an answer after timer + 1 ms is in time | STANDIN-033 STANDIN-031 | 3 of 8 | `s07_one_amount_on_its_limit_and_one_a_cent_above` |
| I02 | `src/legs.rs:247` | a late request one number below `network_next` is approved | STANDIN-035 | 3 of 4 | `s65_a_request_number_that_needs_two_bytes` |
| I03 | `src/legs.rs:248` | the greatest amount is the larger of `STANDIN_MAX_AMOUNT` and `STANDIN_DAY_SUM` | STANDIN-036 | 4 of 4 | `s07_one_amount_on_its_limit_and_one_a_cent_above` |
| I04 | `src/legs.rs:249` | the sum test reads `sum < STANDIN_DAY_SUM`, without the amount of the request | STANDIN-037 STANDIN-076 | 5 of 7 | `s09_a_declined_request_uses_nothing_up` |
| I05 | `src/legs.rs:250` | a day count of 0 is read as 1 | STANDIN-038 | 2 of 5 | `s14_a_limit_of_0` |
| I06 | `src/legs.rs:250` | the count test stops one approval early (`count + 1 < STANDIN_DAY_COUNT`) | STANDIN-039 | 2 of 7 | `the_page_is_run_whole` |
| I07 | `src/legs.rs:256` | the third approval of a day counts twice | STANDIN-040 STANDIN-074 | 1 of 7 | `s08_a_sum_that_ends_exactly_on_the_limit` |
| I08 | `src/legs.rs:252` | a decline of the network adds one cent to `standin_sum` | STANDIN-041 | 4 of 4 | `s08_a_sum_that_ends_exactly_on_the_limit` |
| I09 | `src/legs.rs:260` | `network_next` is not raised by a request that is not routed | STANDIN-042 STANDIN-073 | 4 of 7 | `s05_a_late_request_with_the_wrong_issuer_number` |
| I10 | `src/legs.rs:241` | a late request that is not routed raises `standin_count` | STANDIN-030 | 4 of 4 | `s05_a_late_request_with_the_wrong_issuer_number` |
| I11 | `src/legs.rs:206` | a decline of the network at a used-up request limit becomes code 5 | STANDIN-044 | 3 of 4 | `s70_declined_by_the_network_at_a_request_limit_that_is_use` |
| I12 | `src/legs.rs:108` | a late request that is not routed is not counted by the request limit | STANDIN-043 STANDIN-045 | **0 of 4: green** | green; seen by other tests of the suite (table above) |
| I13 | `src/legs.rs:216` | a decline of the network (code 7) adds its amount to `holds_window` | STANDIN-049 | 1 of 4 | `s20_a_late_request_overtaken_by_a_higher_number` |
| I14 | `src/legs.rs:202` | an approval of the network beyond the log is emitted | STANDIN-052 | 4 of 4 | `s22_a_request_beyond_the_decision_log` |
| I15 | `src/legs.rs:186` | a repeat of a request raises `standin_count` | STANDIN-051 | **0 of 4: green** | green; seen by other tests of the suite (table above) |
| I16 | `src/legs.rs:143` | an advice sets its bit only while the approval is PENDING | STANDIN-054 STANDIN-055 | 2 of 9 | `the_page_is_run_whole` |
| I17 | `src/settle.rs:284` | an advised approval of the network is confirmed without its record leg | STANDIN-062 STANDIN-058 | **0 of 7: green** | green; seen by other tests of the suite (table above) |
| I18 | `src/settle.rs:290` | the hold of a confirmed approval of the network is the clearing amount when a clearing is there | STANDIN-059 STANDIN-060 | **0 of 6: green** | green; seen by other tests of the suite (table above) |
| I19 | `src/settle.rs:295` | `settled_s` is not set when an approval of the network is confirmed | STANDIN-061 | 4 of 4 | `s32_before_its_own_request` |
| I20 | `src/settle.rs:282` | an advised decline of the network stays PENDING | STANDIN-063 | **0 of 4: green** | green; whole suite not run |
| I21 | `src/settle.rs:318` | a clearing of an unadvised approval also gets `OVER_CLEARED` | STANDIN-065 STANDIN-085 | 2 of 6 | `s38_a_clearing_above_the_approved_amount_advised_and_not_a` |
| I22 | `src/settle.rs:298` | an advice in a later step takes `NO_APPROVAL` back | STANDIN-066 | **0 of 1: green** | green; whole suite not run |
| I23 | `src/settle.rs:337` | the term of an advised hold is twice `HOLD_DAYS` | STANDIN-067 | 3 of 3 | `s61_an_advised_hold_that_has_ended_cleared_for_more` |
| I24 | `src/settle.rs:200` | the counters are reset only by a step that closes exactly one day | STANDIN-068 | **0 of 5: green** | green; whole suite not run |
| I25 | `src/settle.rs:166` | an ignored TICK resets the counters | STANDIN-069 | **0 of 4: green** | green; whole suite not run |
| I26 | `src/settle.rs:217` | the reset sets `network_next` of an account that is not open to 0 | STANDIN-070 | 1 of 4 | `s25_stand_in_approves_for_an_account_that_is_not_open` |
| I27 | `src/record.rs:286` | record byte 127 is not judged at version 6 | STANDIN-012 STANDIN-017 | 2 of 5 | `an_advice_and_a_clearing_are_zero_from_record_byte_80_on` |
| I28 | `src/record.rs:312` | an advice with category code 0 in its payload is refused | STANDIN-023 | 3 of 3 | `s42_malformed_advices_and_answer_times` |
| I29 | `src/record.rs:286` | a record leg with `answer_ms` 4,294,967,295 is refused | STANDIN-013 STANDIN-014 | 4 of 5 | `a_resumption_that_loses_the_counters_the_log_or_the_limit_` |
| I30 | `src/plan.rs:110` | `STANDIN_DAY_COUNT` above 255 is refused at version 4 as well | STANDIN-008 PROOF-1355 | 1 of 4 | `a_stand_in_parameter_outside_its_range_is_named` |
| I31 | `src/plan.rs:122` | `STANDIN_MAX_AMOUNT` above `STANDIN_DAY_SUM` is refused | STANDIN-005 | 1 of 4 | `a_stand_in_parameter_outside_its_range_is_named` |
| I32 | `src/settle.rs:253` | a break of the comparison is not counted when the window's log holds a 6 | STANDIN-071 SETTLE-017 SETTLE-018 | **0 of 7: green** | green; whole suite not run |
| I33 | `src/legs.rs:215` | an approval of the network whose amount is a multiple of 7 is not emitted | STANDIN-047 STANDIN-053 STANDIN-078 STANDIN-083 | **0 of 7: green** | green; whole suite not run |
| I34 | `src/legs.rs:240` | a request in time is taken for late when the day's number is used up | STANDIN-077 STANDIN-031 | 1 of 6 | `the_barriers_of_a_stream_that_meets_the_conditions_hold_vs` |
| I35 | `src/settle.rs:288` | an approval of the network of 20,000 or more is DECLINED at the confirm rule | STANDIN-080 STANDIN-058 | 4 of 6 | `a_resumption_that_loses_the_counters_the_log_or_the_limit_` |
| I36 | `src/settle.rs:342` | an approval of the network that expires keeps its hold | STANDIN-084 STANDIN-067 | 4 of 4 | `s61_an_advised_hold_that_has_ended_cleared_for_more` |
| I37 | `src/settle.rs:282` | at version 6 a recorded request with code 5 stays PENDING | STANDIN-082 STANDIN-063 | 1 of 6 | `the_barriers_of_any_stream_hold_the_relations_of_version_6` |
| I38 | `src/legs.rs:212` | at version 6 an approval of the issuer for an account with a request limit is not emitted | STANDIN-083 | 1 of 3 | `the_barriers_of_any_stream_hold_the_relations_of_version_6` |
| I39 | `src/settle.rs:293` | at version 6 a DECLINED approval gets a hold of 1 | STANDIN-079 STANDIN-064 | 6 of 6 | `s07_one_amount_on_its_limit_and_one_a_cent_above` |
| I41 | `src/plan.rs:114` | a `STANDIN_DAY_SUM` out of range is named `STANDIN_MAX_AMOUNT` | PROOF-1354 STANDIN-003 | 2 of 2 | `s44_run_parameters` |
| I42 | `src/plan.rs:68` | rules version 20 is accepted | PROOF-597 WIRE-124 | **0 of 3: green** | green; whole suite not run |
| I43 | `src/lib.rs:148` | `from_table` leaves the WORLD slot at zero | PROOF-1377 | 1 of 5 | `a_model_from_a_table_goes_on_in_every_example_at_every_rec` |
| I44 | `src/lib.rs:149` | `from_table` takes `epoch − 1` for the last CHECKPOINT | PROOF-1377 | 1 of 5 | `a_model_from_a_table_knows_the_epoch_of_its_barrier` |
| I45 | `src/plan.rs:123` | the timer is 2,000 ms whatever the parameter says | PROOF-1353 STANDIN-031 | 1 of 7 | `s04_a_timer_of_0` |
| I46 | `src/plan.rs:91` | at version 6 a bad `LATE_FEE_FIRST` is named `LATE_FEE_REPEAT` and the other way round | PROOF-1065 | 2 of 2 | `from_version_4_on_an_amount_above_65_535_is_named_whether_` |
| I47 | `src/plan.rs:102` | at version 6 a term of 3,661 days is accepted | PROOF-1205 LIFE-001 | 3 of 3 | `at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_` |
| I48 | `src/settle.rs:139` | at version 6 `last_statement` leaves the late fee out of the minimum | PROOF-1067 | 3 of 3 | `at_version_5_the_last_statement_asks_for_the_late_fee_as_w` |
| I49 | `src/plan.rs:82` | at version 6 `N = 65,535` is refused | PROOF-206 | 1 of 4 | `parameters_at_both_ends_of_every_range_are_accepted_and_gi` |
| I50 | `src/plan.rs:83` | at version 6 a bad `START_DAY` is named `DAYS` | PROOF-207 | 3 of 4 | `at_version_4_every_other_parameter_is_judged_as_at_version` |
| I51 | `src/plan.rs:96` | (version 6 alone) a `LATE_FEE_FIRST` above 65,535 is accepted | WIRE-141 | 2 of 2 | `from_version_4_on_an_amount_above_65_535_is_named_whether_` |
| I52 | `src/settle.rs:414` | (version 6 alone) the look back for an earlier late fee covers five cycles, not six | SETTLE-070 | 1 of 1 | `a_missed_minimum_costs_the_first_or_the_repeat_amount_or_t` |
| I53 | `src/settle.rs:483` | (version 6 alone) the minimum of a statement leaves the late fee out | STMT-059 INV-030 | 4 of 4 | `every_barrier_of_pseudo_random_years_at_versions_4_and_5_h` |
| I54 | `src/settle.rs:184` | (version 6 alone) the term of a hold is one second shorter | LIFE-017 LIFE-011 | **0 of 7: green** | green; whole suite not run |
| I55 | `src/settle.rs:184` | (version 6 alone) a term that is over ends at a step that closes no day | LIFE-016 | 4 of 4 | `l25_a_term_that_is_over_waits_for_a_step_that_closes_a_day` |
| I56 | `src/settle.rs:489` | (version 6 alone) a cycle close does not start the count of requests again | LIMIT-039 | 5 of 5 | `k24_a_step_that_closes_two_cycles_starts_the_count_again` |
| I57 | `src/legs.rs:207` | (version 6 alone) a request beyond its limit for an account that is not open gets code 5, not 3 | LIMIT-029 LIMIT-028 | 3 of 4 | `a_request_meets_every_case_of_the_limit_test_with_every_ca` |
| I58 | `src/settle.rs:527` | (version 6 alone) `open_to_buy` leaves the confirmed holds out | SETTLE-050 | 1 of 1 | `the_open_to_buy_of_every_account_is_derived_again_at_every` |
| I59 | `src/settle.rs:304` | (version 6 alone) a clearing of exactly the approved amount gets `OVER_CLEARED` | SETTLE-040 STANDIN-081 | 3 of 3 | `an_approved_request_and_its_clearing_are_confirmed_and_cle` |
| I60 | `src/settle.rs:363` | (version 6 alone) credited payments are not added to the payments of the cycle | SETTLE-061 | 4 of 4 | `each_statement_lists_the_payments_credited_since_the_one_b` |
| I61 | `src/record.rs:270` | (version 6 alone) a payment number of 65,535 is accepted | WIRE-131 WIRE-130 | 1 of 2 | `a_payment_is_judged_at_version_3_as_at_version_2_and_taken` |
| I62 | `src/legs.rs:121` | (version 6 alone) a second clearing of an approval is taken like the first | AUTH-046 | 2 of 2 | `record_and_clearing_legs_in_either_order_repeated_or_orpha` |
| I63 | `src/settle.rs:398` | (version 6 alone) payments of exactly the minimum fail the due test | STMT-045 STMT-046 | 5 of 7 | `owed_numbers_are_no_money_to_a_due_test_or_a_statement` |
| I64 | `src/settle.rs:195` | (version 6 alone) the days are closed (due test, fee, cycle close) before the payments of the window are credited | LIFE-009 SETTLE-061 | 5 of 9 | `the_expiry_stands_beside_the_payments_the_late_fee_and_the` |


## D. Do the runs "at version 6" run at version 6?

The second agent's 228 tests in modules `version_6` ("runs at 6" below) call an old test inside
`at_version_6`, which sets a flag on the test's thread; while it is set, `new_model` and `at_6` read every
parameter set of versions 1 to 5 as one of version 6, with fees 0 for a test of version 1 or 2, `HOLD_DAYS`
3,660 for a test below 4, and the stand-in parameters 2,000 / 20,000 / 50,000 / 5
(`gym/card-year/oracle/src/at_six.rs`, `tests/at_six/mod.rs`). By reading, every old test file makes its
models through `new_model` and its steps and plans through `at_6`; I found no direct `Model::new`,
`apply_tick` or `Plan::derive` left in them.

By plants: 19 of mine break an old rule **at version 6 alone** and leave versions 1 to 5 as they are (I46 to
I64 in the table of section C; for example "at 6 a cycle close does not start the count of requests again",
"at 6 the minimum of a statement leaves the late fee out", "at 6 `N = 65,535` is refused"). Each was run under
the runs at 6 that `MARKS.txt` names for its line. **18 of the 19 went red, and every red test is a run at
6**; no run at 6 that should have seen its plant stayed green for want of version 6. The one that stayed
green (I54) is green because of the second boundary of a term, not because of the version: see section C.
The ten plants X01 to X10 (section E.1), also at version 6 alone and run against the whole suite, were seen
by 40 to 54 runs at 6 each where they touch a cycle close. So the runs at 6 do run at 6.

Three limits of the device, none a defect:

1. No record of an old test carries an answer time, so in a run at 6 the network never answers. The runs at
   6 show that version 6 leaves the old rules alone where the issuer answers; what the old rules do beside an
   answer of the network is shown by the tests of version 6 only.
2. `at_version_6` switches its flag on and never off (`at_six.rs:29-32`). It is right only because the test
   harness gives every test a thread of its own, which the helper says in a comment. The toolchain here (rustc 1.99.1) does so; a run with `--test-threads=1` was built and not run. A guard that
   clears the flag when the test ends would make it independent of the harness.
3. With `HOLD_DAYS` 3,660 and fees of 0 for the older tests, a run at 6 of a test of version 1, 2 or 3 never
   meets an expiry, and one of version 1 or 2 never a late fee. That is what keeps those tests' numbers, and
   it means their runs at 6 say nothing on expiry or fees beside the old rule.


## E. The author's open points

### E.1 The 37 old tests that have no run at version 6

The author left 37 old tests without a run at version 6 and named for each the first assertion that fails
there (`late/exclude.tsv`, six reasons G1 to G6). I gave all 37 such a run in my clone (a module `insp_37` at
the end of each file, `inspect/excluded-twins.sh`) and ran them twice: as the head is (E0), and with the two
writes of version 6 that the reasons G2 and G3 name taken out of the oracle (E1: a request does not write
`network_next`, a step does not reset the two counters). E0: 37 red of 37, as the author says. E1: 8 green,
29 red. For one test I went a step further (E2). I then read the first message of each run and, for the
sample below, the test. "Hides" means: a line that is owed at 6 loses its only proof.

| # | Old test (reason the author gives) | What E1 and the reading show | Rightly left out? Hides a line? |
|---|---|---|---|
| 1 | `y16_an_account_with_a_limit_beside_one_without` (G3) | green in E1: the SHA-256 of the table at every epoch of the version 5 example is the one of version 5 once `network_next` is not written | rightly; hides nothing |
| 2 | `y1_a_limit_beside_holds_a_late_fee_and_an_owed_payment` (G3) | green in E1, the same | rightly; hides nothing |
| 3 | `the_requests_of_the_worked_example_leave_its_log_and_holds_before_the_first_settlement_step` (G3) | green in E1 | rightly; hides nothing |
| 4 | `in_a_hostile_stream_a_leg_changes_only_the_bytes_of_its_kind_in_the_slot_it_addresses` (G3) | green in E1 | rightly; hides nothing |
| 5 | `a_request_and_limit_next_on_different_sides_of_32_768_compare_as_numbers_without_a_sign` (G3) | green in E1 | rightly; hides nothing |
| 6 | `the_greatest_request_number_fills_limit_next_without_wrapping` (G3) | green in E1 | rightly; hides nothing |
| 7 | `a_payment_to_an_account_that_is_not_open_is_taken_and_touches_neither_its_limit_nor_its_log` (G3) | green in E1 | rightly; hides nothing |
| 8 | `at_version_3_only_a_tick_changes_the_bytes_of_the_late_fee_and_the_reserved_bytes_stay_zero` (G3) | green in E1 | rightly; hides nothing |
| 9 | `every_vector_of_the_two_models_ends_with_their_bytes` (G3) | red in E1 at the vector "seed 9", whose `R` is 4: at 6 its `LIMIT_SET` records are taken, at 4 they are dead letters. A second reason behind the first. E2, which skips the vectors of `R = 4`, stops at the next one, "seed 10" of `R = 5`, on two dead letters: a third reason (an answer time or an advice, refused at 5). Not followed further: E3 is built and not run | rightly; hides nothing |
| 10 | `the_worked_example_gives_every_slot_it_names_at_every_step_it_shows` (G3) | red in E1: bytes 41 to 63 of a statement are not zero; the example is of version 1, which has no minimum payment. A second reason, of the kind G1 | rightly; hides nothing |
| 11 | `in_a_hostile_stream_with_payments_a_leg_changes_only_the_bytes_of_its_kind_in_its_slot` (G3) | red in E1: LEDGER byte 37, the owed payment numbers of version 3. A second reason, of the kind G4 | rightly; hides nothing |
| 12 | `a_step_changes_no_byte_outside_the_fields_that_settlement_owns` (G2) | red in E1: "AUTH byte 42 changed", the count of requests that a cycle close starts again from version 5 on. A second reason. It was the only old test of `SETTLE-049` | rightly; `SETTLE-049` is held at 6 by the test of version 6 the author names (my plant X05: three tests red, that one among them) |
| 13 | `a_step_of_version_2_…`, `a_step_of_version_3_changes_no_byte_outside_the_fields_that_settlement_owns` (G2) | red in E1 at the same byte 42 | rightly; hide nothing |
| 14 | `a_payment_with_every_fault_gets_the_reason_of_the_first_check_and_each_repair_reveals_the_next` (G4) | the reason given is not the one that fails: the test runs at versions 1 and 2, and at 6 its half of version 1 expects a payment to be an unknown kind (`tests/payments.rs:430-439`). That is reason G1 | rightly, for that half; its half of version 2 (the order of the checks on a payment) could have run at 6 with one `runs_at_6()`, as three other tests do. The lines it cites that are owed have other tests at 6 |
| 15 | `a_recorded_request_with_any_other_code_becomes_declined_and_holds_nothing` (G6) | code 6 is an approval at 6; the codes 7 to 15 of its loop are lost with it | rightly; `STANDIN-063` holds the other codes at 6 (see plant I20 for how well) |
| 16 | `a_cycle_close_starts_the_count_of_its_account_again_and_of_no_other` (G5) | fails on its half of version 4; its half of version 5 is lost with it | rightly; `LIMIT-039` is held at 6 by five other runs (plant I56) |
| 17 | `every_barrier_of_pseudo_random_years_at_version_2_holds_v19_to_v23` (G4) | V21 and V22 in the form of version 2 | rightly; the test of versions 4 and 5 has a run at 6 (plant I53, four red) |
| 18 | `a_cycle_close_copies_the_ledger_to_the_next_statement_and_empties_the_cycle` (G1) | STATEMENT bytes 44 and 45, the minimum of version 2 | rightly, and see below |

So the classification by the first failing assertion is right in 36 of 37 (row 14 has the wrong label and the
right outcome), and of the eleven tests of G3 eight fail at 6 for the one byte pair named and nothing else. In
six of the sample a second reason stands behind the first; each is a rule of a later version, none a defect.

**What the 37 do take with them.** Ten lines that name no version and are `[x]` have, among the old tests,
only tests of the 37: `STMT-009`, `-014`, `-016` to `-019`, `-022` to `-024` and `-026` (what a cycle close
writes into a statement; `inspect/logs/excl-lines.tsv`). They are not in O6's list, so the lane owes nothing
for them, and no run at 6 cites them. They are held at 6 all the same: I broke seven of these writes at
version 6 alone (plants X01 to X04, X08 to X10: purchases, previous balance, closing day, the emptied count,
status, due day, the emptied purchases) and ran the whole suite against each; 41 to 58 tests went red each
time, nearly all of them runs at 6 of old tests. The other side of the same look: the two lines on a
malformed `PAYMENT` that lost their tests with the 37 hang on one run at 6 each. With a payment number of
65,535 accepted at 6 (X06, `WIRE-132`) and with bytes 70 to 127 of a payment not judged at 6 (X07,
`WIRE-133`), exactly one test of 704 goes red, the run at 6 of
`a_payment_is_judged_at_version_3_as_at_version_2_and_taken_up_to_five_numbers_late`. That is enough, and it
is thin.


### E.2 `SETTLE-009`, `SETTLE-057`, `SETTLE-058`: the author is right

The three lines read, in `docs/intent/gym/card-year/rules/rules-specs.md` at `eddd4645`: `RULES-SETTLE-009`
"Where the run parameter `R` is 3 or lower, …", `RULES-SETTLE-057` "Where the run parameter `R` is 4 or lower,
…", `RULES-SETTLE-058` "Where the run parameter `R` is 3 or lower, …". Each also has an inner clause "where `R`
is 2 or higher" (or 3), which bounds it from below, not from above. Their texts are the same, byte for byte, at
`e09a6038`, where they were `[x]`:

```
for id in 009 057 058; do for c in e09a6038 eddd4645; do git -C ~/projects/nanocrick show $c:docs/intent/gym/card-year/rules/rules-specs.md | grep "RULES-SETTLE-$id\*\*" | sed 's/^- \[.\] //' | sha256sum; done; done
```

So none of the three asks anything at `R = 6`. `T6/reopened.txt` has them as "first version 6, no end", and
`LINES-BY-LANE.md` §4 lists them with "to: no end" and O6 in the oracle's column: both are wrong for these three.
What holds at 6 in their place is `RULES-LIFE-009` (the order of a step, "4 to 6"), `RULES-STANDIN-072` (the
bytes a step may change at 6) and `RULES-LIFE-026` ("4 to 6"), and those three are in O6's list and have rows
in `MARKS.txt`. The oracle owes nothing for the three. They were opened on `cc/v6` in error; the correction
(close them again on the evidence of versions 1 to 4, and take them out of §4) is the text lane's and the
joining lane's, not this lane's. Cost if left: a line stays `[ ]` at the join with no lane that can prove it at
6, because there is nothing to prove.

### E.3 The two unclear lines, and the proposed `PROOF-1380` and `PROOF-1381`

**The order of the four parameters (the author's U-1).** My reading of `proof-design.md` §9.1 ("The model
judges the rules version first, then the others in the order of the table there, and the number of slots
last"): the sentence gives an order to the parameters that are rows of the table of `rules-design.md` §2.1.
The four of version 6 are not rows of it; §2.1 names them in a sentence below the table and sends the reader
to `stand-in-design.md` §2. So the text states no order for them, and `PROOF-1354` asks only that the error
names "the parameter". What the author built (after `HOLD_DAYS`, in the order of the stand-in table, slots
last) is what I would have built, and it is the only order that keeps "the rules version first" and "the
number of slots last" true. But the oracle's test `a_stand_in_parameter_outside_its_range_is_named` asserts
that order under `@spec PROOF-1354`, which is more than the line says. Cheaper to reverse: the built order with
its test, as the author says; taking it back is one deleted assertion, and nothing outside the oracle's own
tests depends on it (no byte, no cent, one word of a message). The same gap exists for every later version
whose parameters are named below the table and not in it (9, 14, 17, 20), so the sentence that closes it
should not name version 6 alone. A text a fresh author would write in §9.1: "…then the others in the order of
the table there, then the parameters that a version's own design brings, version by version and in the order
of that design's table, and the number of slots last."

**What `from_table` refuses (the author's U-2).** My reading: `PROOF-1377` and §9.1 define the function for
one input only, the bytes that `slots` gave after an accepted CHECKPOINT, with the parameters of that model and
the `sequence_id` of that CHECKPOINT. The signature returns a `Result`, so some input must give `Err`, and the
text does not say which. The built choice (parameters that `new` refuses, with `new`'s message; a length other
than `slot_count × 64`; nothing else) is the narrowest one that explains the `Result`, and I would have built
the same. One thing the author's page does not say and that matters more than the two refusals: **the
oracle's own tests rely on the other half of the choice**, that a table no model ever produced is accepted and
the rules are applied to its bytes as they stand. The tests of `STANDIN-037`, `-038` (sums above any limit),
of `STANDIN-051` (`network_next` below `window_next`) and the tests in `standin_lines.rs` "on tables made by
`from_table`" hold their lines on such tables. Under the strict reading of `PROOF-1377` that is use outside
the contract.

On the two proposed lines: `PROOF-1380` ("If `Model::from_table` … is given parameters that `Model::new`
refuses, then it shall return the error that `Model::new` returns for them") is a line a fresh author would
write: one condition, one observable result, no history. `PROOF-1381` ("… accepted parameters and a table
whose length is not `slot_count × 64` bytes, then it shall return an error and no model") needs two small
repairs to be read cold: "`slot_count`" is a method of a model that does not exist yet at that point, so say
"the number of slots of a model of those parameters, times 64"; and "an error and no model" says one thing
twice for a `Result`. A fresh author would add a third line or a clause for what is accepted, because tests
stand on it: "It judges neither the content of the table nor `epoch`; the model applies the rules to the bytes
as they stand." Cheaper to reverse: not writing the lines now, as the author chose. The test
`a_model_is_not_made_from_a_table_of_another_size_or_with_parameters_that_are_refused` holds the built
behaviour without a `@spec`; writing the lines later is one commit in the proof leaf, and un-writing lines that
another lane has begun to rely on is not.

### E.4 Break "O-1": the sentence of example S64

Checked by reading and by a run (hand case H21). `stand-in-examples.md`, S64, says: "After the resumption
request 1 needs `standin_sum`, request 2 the request limit and payment 0 the mark in the LEDGER." The table has
request 1 at 30,001 cents with `STANDIN_MAX_AMOUNT` 20,000: the network declines it for its amount, whatever
the sum holds. With one approval of 20,000 in the image, a request within 20,000 passes `STANDIN_DAY_SUM`
50,000 whether the sum came back (40,000 at most) or not, so no request that this image allows can need the
sum. The sentence is wrong and the table is right, as the author says. H21 runs the stream of S64 three
times after the CHECKPOINT: from the image, from the image with `standin_sum` and `standin_count` set to 0,
and from the image with `cycle_requests` set to 0. All three came out as worked by hand: from the whole image the state row of 11:00 is the page's; without the two counters every outcome is the same and the tables differ at the end in AUTH bytes 32, 33 and 38 alone; without the count of the limit request 2 is approved and emitted. The proposed new sentence points to S41, which is
the right example: there request 2 of 10,001 is declined only if the sum of 40,000 came back. Cost if left: a
reader of S64 believes that the kill case over S64 shows by an outcome that the sum survives a stop; it shows
it only by the two counters in the last state row.

## F. Order of work

`git log a3964d8f..eddd4645` has twelve commits. By the files each one touches (`git show --stat`):

| Commit | Rule files (`lib`, `plan`, `record`, `legs`, `settle`) | Other files | What it is |
|---|---|---|---|
| `8996f5bb` | `lib.rs` | 17 test files | the interface alone: four fields of `Params`, and a `from_table` that returns `Err("from_table is not built")`; the new fields in every old `Params` literal |
| `dcf7bdc1` | none | none of the oracle | merge of `cc/v6`: documents |
| `29191cc1` | none | 4 test files | the tests of version 6, alone |
| `d3ff90b7` | none | 2 test files | three corrections of those tests, and more tests |
| `deae5b55`, `9505555d`, `dc91864c`, `f7f317d8` | `plan.rs`; `record.rs` and `legs.rs`; `settle.rs`; `lib.rs` | none | the rules |
| `9df4fb09` | none | `tests/standin.rs` | the drawn streams, and five lowered counts (finding 4) |
| `d07ba746` | `lib.rs`, by the two lines `#[cfg(test)] mod at_six;` | 9 | unit tests run again at 6 |
| `bc5cd27c`, `eddd4645` | none | 15 and 2 | tests through the interface run again at 6; the relations at a barrier |

**Were failing tests committed alone before the code?** Yes. I built `29191cc1` in a clone of its own and ran
all 17 programs (`inspect/logs/tests-alone-29191cc1.log`): 382 passed, 92 failed, every failure in `standin`
(81 of 84) and `standin_lines` (11 of 12); 83 of the panics name "rules_version is 6, none of 1, 2, 3, 4 and
5" and 5 say "from_table is not built". The four tests of version 6 that pass there need no rule of version 6
(a version above 6 is refused; three tests of versions below 6). That is the author's count.

Two things a reader of the history should know. First, `d3ff90b7` (the three corrections) and the four code
commits carry the same minute, 1 January 23:17: the corrections were made after the first run of the code had
shown three red tests, and were then committed before the code. I read all three against the text and they
are mistakes of the tests, not of the oracle: an ignored TICK is counted in `WORLD.ticks_ignored`; a
`domain_id` past the table is refused by a host check before any check of an advice; an approval beyond the
log is not emitted. Second, at `f7f317d8`, with all the code in, one test was still red
(`each_record_changes_its_own_bytes_and_the_counters_stay_within_their_limits`, by the author's own log of
`dc91864c`), and `9df4fb09` made it green by changing the test (finding 4).

**Do the test-only commits change code that is not a test?** No. `git diff 9df4fb09 eddd4645 --
gym/card-year/oracle/src/{plan,record,legs,settle}.rs` is empty; `lib.rs` differs by the two lines named
above; `at_six.rs` is compiled for tests only. Beside the lines where `Model::new(` became `new_model(`, the three commits removed eleven lines from existing
files, each a direct call (`apply_tick`, `last_statement`, `Plan::derive`, a pointer to `Model::new`) that now
goes through `at_6` or `new_model`:

```
for c in d07ba746 bc5cd27c eddd4645; do git show --format= -U0 $c -- gym/card-year/oracle | grep '^-[^-]' | grep -v 'Model::new(\|^-use '; done
```

**Did a test name disappear or change?** No. `cargo test -p nc-gym-card-oracle -- --list` gives 378 names at
`a3964d8f` and 704 at `eddd4645` (`inspect/logs/names-base.txt`, `names-head.txt`, as "program: name"); every
one of the 378 is among the 704 (`comm -23 names-base.txt names-head.txt` prints nothing). Of the 326 new
names 228 are in a module `version_6` and 98 are tests of version 6 (86 in `standin`, 12 in `standin_lines`).


## G. The whole suite once

`cargo test -p nc-gym-card-oracle` in a clone made for this run alone (`git clone --shared`, detached at
`eddd4645`, no changed file, no `target` directory), with the machine alone through the two locks and under
`prlimit --core=1:1`: **704 passed, 0 failed, 0 ignored, in 18 programs** (17 and the doc-tests), exit 0. That
is the author's count. Alone from 07:08:57 to 07:09:49 on 2 January 2027 (the build took 9.6 s of it). Log:
`inspect/logs/whole-exclusive.log`; the script is `inspect/whole.sh`.

```
clock before: 2027-01-02T07:08:02 back 0 worst 0.000 s forward>1s 0 mono/raw 1.00000 load 17.36
clock after:  2027-01-02T07:09:02 back 0 worst 0.000 s forward>1s 0 mono/raw 1.00000 load 18.80
```

The load figure is the one-minute mean of the runs that ended just before mine; the clock did not step back.


## Which runs were made with the machine alone and which in a shared slot

The brief asked for the plants in shared slots. For the first 100 minutes no slot opened: a workspace gate and
then five more runs of other lanes had the machine alone one after the other, and a waiting exclusive run
keeps the turnstile of `slot.sh` shut. I asked the coordinator, who allowed one turn with the machine alone,
fifteen minutes at most, the whole suite first. The turn took 7 minutes 49 seconds (07:08:57 to 07:16:46):

| Run | How | Log |
|---|---|---|
| the whole suite (task G) | machine alone, first in the turn, its own log | `inspect/logs/whole-exclusive.log` |
| the 14 tests of the hand cases | machine alone, same turn | `inspect/logs/hand.log` |
| the 63 plants under their named tests, and the measuring variant M01 | machine alone, same turn | `inspect/logs/alone-rest.log`, `inspect/plants/<id>/run.log` |
| the 37 left-out tests at version 6, as they are (E0) and with two writes taken out (E1) | machine alone, same turn | `inspect/plants/E0`, `E1` |
| the two listings of names | machine alone, same turn (they run each program with `--list`) | `inspect/logs/names-*.txt` |
| the commit with the tests alone, `29191cc1` | machine alone, same turn | `inspect/logs/tests-alone-29191cc1.log` |
| the ten plants X01 to X10 against the whole suite | machine alone, same turn | `inspect/plants/X*/run.log` |
| the whole suite against four of the plants that stayed green (WI12, WI15, WI17, WI18), and the vectors variant E2 | shared slots, afterwards (asked 07:18, got a slot 08:23) | `inspect/logs/greens-whole.log`, `inspect/plants/WI*/`, `E2/` |
| the whole suite against the other eight green plants; E3; the one-thread run | **not run** (section "Built and not run") | none |

Before the turn I took my waiting requests out of `slot.sh`; a guard (`inspect/once.sh`) let each piece run
once, in a slot or in the turn, whichever came first. Nothing ran twice. All builds were compile-only
(`--no-run`, niced, four jobs), in my own clones under `~/projects/cy-scratch/insp-o6-U3rnVZ`.


## What I did not verify

- **The eight plants of finding 1 against the whole suite** (next section).
- **The vectors of version 5 to their end at version 6.** E2 (the two writes out, vectors of `R = 4` skipped)
  went past "seed 9" and stopped at "seed 10", a vector of `R = 5`: two dead letters fewer at 6 than the
  vector has. By reading that is the third thing version 6 changes: an answer time or an `ADVICE`, which
  version 5 refuses with reason 11. E3 takes those two out as well; it was built and not run.
- **Whether the runs at 6 hold when the harness runs one test after the other** (`--test-threads=1`): built,
  not run. With rustc 1.99.1 each test has a thread of its own, so I expect no difference.
- The author's own plants (74 and 167) were not run by me: the brief asked for plants of my own.
- `STANDIN-076` to `-085` at barriers: three of my plants fall on them (I04 on 076, I33 on 078 and 083, I59
  on 081); I04 and I59 are red, I33 is among the unrun. I made no plant for 077, 079, 080, 082, 084, 085
  beyond what I34, I37 and I38 show by the way (all three red in the tests at barriers).
- The 37 left-out tests: I read 18 in the sense of section E.1 and the first message of all 37 in both runs;
  I did not follow the other 19 past their first message.
- `cargo test -p nc-gym-card` against this oracle, any card-year leg, the pipeline, the world: not mine, and
  not opened.
- `third-model/`: not read, but for two lines that a grep of mine printed (next section).


## Built and not run

The programs I had built for these were removed with my scratch clone. Everything needed to build them again
is under `inspect/`: the patches (`inspect/plants/<id>/patch.diff`) and the scripts. With
`I=~/projects/nanocrick-notes/out/v6/O6/inspect` and a scratch directory `D` of your own under
`~/projects/cy-scratch` (check `df -h /mnt/c` first):

```
git clone --shared ~/projects/nanocrick $D/repo && git -C $D/repo checkout --detach eddd4645
cp -r $I/plants $D/plants
# 1. the eight green plants against the whole suite (compile: about a minute; no slot needed)
$I/greens-whole.sh $D/repo $D/plants I20 I22 I24 I25 I32 I33 I42 I54
# then, each line a piece for a shared slot (about 40 s a plant)
~/projects/slot.sh timeout 590 $I/plants-run-whole.sh $D/plants WI20 WI22 WI24 WI25
~/projects/slot.sh timeout 590 $I/plants-run-whole.sh $D/plants WI32 WI33 WI42 WI54
# result: $D/plants/W<id>/result ("FAILED name" or "ok name"), log: $D/plants/W<id>/run.log
```

A plant counts as seen when a test that checks the planted behaviour is `FAILED`. To have my hand cases in
the same run, copy `$I/insp_hand.rs` to `$D/repo/gym/card-year/oracle/tests/` before the build; their tests
are named `h…`, and they are not the suite.

```
# 2. E3: the vectors of version 5 at version 6 with the four things of version 6 taken out
cd $D/repo && git apply $I/plants/E3/patch.diff && CARGO_BUILD_JOBS=4 nice -n 10 cargo test -p nc-gym-card-oracle --no-run --test request_limit_vectors
~/projects/slot.sh timeout 300 cargo test -p nc-gym-card-oracle --test request_limit_vectors insp_37 -- --nocapture > $D/e3.log 2>&1
git -C $D/repo checkout -- gym/card-year/oracle
# green: all 113 vectors of R = 5 give their bytes at 6; red: the message names the vector and what differs
# 3. one test after the other
cd $D/repo && cargo test -p nc-gym-card-oracle --no-run
~/projects/slot.sh timeout 300 cargo test -p nc-gym-card-oracle -- --test-threads=1 > $D/threads.log 2>&1
# expected: 704 passed, 0 failed
```


## What I saw by accident, and what I did that the rules do not allow

I opened no file under `gym/card-year/src/` or `gym/card-year/tests/`, no diff of them, no listing of their
contents, and nothing of the branches `cc/v6-pipe` and `cc/v6-world`. What reached me all the same:

- `ls gym/card-year/` in my clone printed the names of its top entries (`BREAKS.md Cargo.toml README.md
  RESULTS.md fixtures mutants oracle rerun.sh src tests third-model`), names only.
- `git show --stat dcf7bdc1` (the merge of `cc/v6`) named `gym/card-year/third-model/stand-in/standin_docs.py`.
- `ps` and `pgrep -af flock` (to see why my runs waited) printed other lanes' command lines: paths of scratch
  directories and of scripts (`alone-gate.sh`, `alone-digests.sh`, `runner.sh`, `pack.sh`), and once the
  argument `plant LATE-STAGES=a_life_of_the_version` of another lane's run. No rule and no source line.
- A grep of `proof-design.md` for "judges" printed sentences of the proof leaf that name functions of the
  world and engine leaves (`WorldParams::validate`, `Options::validate`). That is design text, which I may
  read; I say it because the names are the pipeline's.
- Two greps of mine, made to learn the rules version of a vector that an oracle test reads, printed the
  first 90 characters of two lines of `gym/card-year/third-model/mid-year-rule/vectors.json` (the names
  "seed 9" and "seed 10" and their run parameters), and an `ls` beside them printed the file names of that
  directory (`judge.py`, `limit_a.py`, `limit_b.py`, `limit_check.py`, `limit_examples.py`,
  `limit_invariants.py`, `limit_streams.py`, `limit_world.py`, `vectors.json`). That directory is not
  pipeline code and is not among what I was told to read. I opened none of the files.
- The author's `FOR-INSPECTOR.md` quotes one path under `gym/card-year/src/proof/` (his own accident).

What I did against the rules of this machine: one `python3` process of a fraction of a second ran outside
`light.sh` (a mistaken fallback in a shell line that edited my own script; it read nothing and wrote nothing).
No other Python ran.

What I changed that I did not create: nothing. Three background tasks and three small waiting scripts of my
own were ended by me, by their process ids, when the coordinator changed how my runs were to be made.
