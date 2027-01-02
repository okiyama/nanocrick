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

@@HAND@@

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
