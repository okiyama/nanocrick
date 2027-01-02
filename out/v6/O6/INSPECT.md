# O6 inspected: the oracle lane of rules version 6

Inspector's page for the branch `cc/v6-oracle` at `eddd4645` (the oracle `gym/card-year/oracle`, crate
`nc-gym-card-oracle`, taken from `cc/v6` at `a3964d8f`). Written on 2 January 2027 by a fresh inspector who
read the rules design of version 6 and the oracle's code before the author's pages. Scripts, patches and logs
are under `inspect/` beside this page. Nothing on the lane's branch was changed, nothing was committed or
pushed.

@@VERDICT@@

## Findings, in order of weight

@@FINDINGS@@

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
| H1a | account 0, request 0, 5,000, answer after 1,500 ms (exactly the timer) | in time; issuer approves, code 1, emitted; net (0, 0, 1, 1, `0x1`, 5,000) | @@R@@ |
| H1b | request 1, 5,000, answer after 1,501 ms | late; network approves, code 6, emitted; net (5,000, 1, 2, 2, `0x61`, 5,000): nothing held in the window | @@R@@ |
| H2a | request 2, 7,000 (exactly the greatest amount), never answered | code 6, emitted; sum 12,000, count 2 | @@R@@ |
| H2b | request 3, 7,001, late | code 7, not emitted; counters unchanged, `network_next` 4 | @@R@@ |
| H3a | request 4, 4,001, late (sum would be 16,001) | code 7; counters unchanged | @@R@@ |
| H3b | request 5, 4,000, late (sum exactly 16,000, third approval) | code 6, emitted; net (16,000, 3, 6, 6, `0x677661`, 5,000) | @@R@@ |
| H3c | request 6, 1 cent, late | code 7 (sum and number both used up) | @@R@@ |
| H4 | account 2, never opened: requests 0 to 2 of 100 late, request 3 late, request 4 in time | three approvals of the network, emitted (it does not know the account); the fourth declined 7; the one in time declined by the issuer with 3; net (300, 3, 5, 5, `0x37666`, 0) | @@R@@ |
| H5 | one account; timer 0 with all limits 0; then limits (5, 5, 0), (5, 0, 5), (0, 5, 5), (5, 5, 1) | answer after 0 ms is in time at timer 0, after 1 ms late; a limit of 0 never approves, each of the three alone; 5 cents with amount 5, sum 5, number 1 is approved and the next cent is declined | @@R@@ |
| H6 | account 1 (issuer 2), request 2 sent to issuer 1, never answered | not routed: code 4 whatever the answer time; counters 0; `network_next` 3 | @@R@@ |
| H7 | account 1: request 5 late; request 3 late; request 4 in time; request 1 late | 5 approved (6); 3 declined 7, a higher number has passed; 4 is the issuer's to decide, code 1, emitted, 200 held; 1 declined 7; net (200, 1, 6, 6, `0x617470`, 200) | @@R@@ |
| H8 | request 5 of account 1 again, with another amount | a repeat: no egress, no byte of the table changes | @@R@@ |
| H9 | record legs whose answer time differs from that of the request; a record leg with record byte 84 not zero; a request with byte 127 not zero | the answer time of a record leg changes nothing; the other two are dead letters with reason 11, op 0, and leave the approval untouched | @@R@@ |
| H10 | record legs for requests 0 to 3 of account 0 and 4, 5 of account 1; advices for request 1 (amount 1), 5 (no record leg), 3 (a decline), and for request 7 of account 2, which nobody made; TICK at 12:00 of the first day | request 1: OPEN, hold 5,000 (the amount of the request, not of the advice), `settled_s` 129,600, `legs` 5; request 2: PENDING, response 6, no hold; request 3: DECLINED; request 5: PENDING (`legs` 4); account 0 `confirmed_holds` 10,000, `open_to_buy` 40,000; account 1 `open_to_buy` 9,800; counters as before, the step closes no day; approval 7 of account 2 holds the bit 4 alone; `recon_breaks` 0 | @@R@@ |
| H11 | a late request of 1 cent at 13:00; TICK at midnight; a late request of 7,000 at 01:00 | the first is declined 7, the counters of the day stand; the step at midnight sets sum and count to 0 for all three accounts, the unopened one too, and leaves `network_next`; the second is approved again | @@R@@ |
| H12 | TICK one second before three days after the step at noon; TICK at the third day's noon; TICK at the next midnight | after 259,199 s the holds stand; the step at the full term closes no day and expires nothing; the next midnight makes them EXPIRED, `settled_s` 432,000, holds 0, `open_to_buy` 38,499 and 9,850; the unadvised approval and the advised one without a record leg stay PENDING past the term | @@R@@ |
| H13 | clearings of 5,001 for the advised request 1, of 6,500 for request 2 with its advice in the same window, of 150 for request 5 of account 1 before any advice; the advice for that one a window later | request 1 CLEARED with `OVER_CLEARED`; request 2 confirmed and CLEARED in one step, no flag; request 5 of account 1 CLEARED with `NO_APPROVAL`, and the late advice sets the bit and heals nothing; `posted_balance` 11,501 and 150; `open_to_buy` 33,499 and 9,650 | @@R@@ |
| H14 | one account, defaults of the page, sixteen requests fill the log; request 16 late, 100; its record leg; TICK | beyond the log the network approves: sum 300, count 3, nothing emitted, no log entry; the step gives it response 15 and DECLINED; `recon_breaks` 1 (two approvals of the issuer without a record leg) | @@R@@ |
| H15 | the same account with a request limit of 3: request 0 late, 1 and 2 in time, 3 in time, 4 late (100), 5 late (30,000) | the late request counts for the limit; request 3 gets 5; request 4: the limit refuses but the network's approval stands (6, emitted); request 5: the network's 7 stands; `cycle_requests` 3, `limit_next` 6; the reset at the day's end leaves `cycle_requests` | @@R@@ |
| H16 | one stream without answer times and without advices, at `R = 5` and at `R = 6` (22 records, both kinds of decline, a limit, clearings, three steps, two CHECKPOINTs) | every outcome equal; the tables equal but for `network_next`, which is 0 at 5 and equals `window_next` at 6; at 5 an answer time and an `ADVICE` are dead letters with reason 11 | @@R@@ |
| H17 | run parameters at their edges | 4,294,967,294 / 99,999,999 / 99,999,999 / 255 accepted, all four 0 accepted, no order among the limits; 4,294,967,295, 100,000,000 (twice) and 256 refused with the parameter's name; versions 0 and 7 refused; at 5 the four fields are not judged | @@R@@ |
| H18 | advices that are refused: `domain_id` other than `approval_slot`; an AUTH slot; the account of another; account slot 0; record byte 80 not zero; amount 0 and 100,000,000; kind 8; a clearing with an answer time; an advice stamped at `END_NS` | each a dead letter with reason 11, op 0; amount 99,999,999 accepted; the approval keeps the bit of the one good advice alone | @@R@@ |
| H19 | `from_table` with the image of a CHECKPOINT at 13:00 (counters 16,000 and 3), then the rest of the day | the same table at midnight as the run that never stopped; a CHECKPOINT with the old `sequence_id` is a dead letter with host reason 9; a table one byte short is an `Err` | @@R@@ |
| H21 | example S64 after its CHECKPOINT, from the image, from the image without the two counters, from the image without `cycle_requests` (section E.4) | the state row of 11:00 as the page has it; without the counters every outcome is the same and only AUTH bytes 32, 33 and 38 differ at the end; without the count of the limit request 2 is approved | @@R@@ |

@@HANDSUM@@

One observation outside version 6 as it is built (`h20`, printed, not judged): a table of a run at version 5
handed to a model of version 6 through `from_table` has `network_next` 0 below `window_next`. @@H20@@ The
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

@@PLANTS@@

## D. Do the runs "at version 6" run at version 6?

@@D@@

## E. The author's open points

### E.1 The 37 old tests that have no run at version 6

@@E1@@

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
and from the image with `cycle_requests` set to 0. @@H21@@ The proposed new sentence points to S41, which is
the right example: there request 2 of 10,001 is declined only if the sum of 40,000 came back. Cost if left: a
reader of S64 believes that the kill case over S64 shows by an outcome that the sum survives a stop; it shows
it only by the two counters in the last state row.

## F. Order of work

@@F@@

## G. The whole suite once

@@G@@

## Which runs were made with the machine alone and which in a shared slot

@@WHERE@@

## What I did not verify

@@NOT@@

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
- The author's `FOR-INSPECTOR.md` quotes one path under `gym/card-year/src/proof/` (his own accident).

What I did against the rules of this machine: one `python3` process of a fraction of a second ran outside
`light.sh` (a mistaken fallback in a shell line that edited my own script; it read nothing and wrote nothing).
No other Python ran.

What I changed that I did not create: nothing. Three background tasks and three small waiting scripts of my
own were ended by me, by their process ids, when the coordinator changed how my runs were to be made.
