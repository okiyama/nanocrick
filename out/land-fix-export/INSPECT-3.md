MERGE

Closure check of `INSPECT-2.md` on `cc/land-fix-export` at `30ce9e8f`, 29 December 2026. All eight blocking items and the three other findings are closed. Every plant of mine now fails a test. Under `src/` only two `@spec` comments changed, and my earlier hand cases, run again on a build of this head, gave the same answers as before. Lines are in `proof-specs.md`, the design is `proof-design.md`.

## The items

| Item | Closed by |
|---|---|
| 1, order steps 7 and 8 | The exit-1 judgement is out of the list: "an image older than the last recorded epoch is no refusal: the judgement or the report with exit 1 comes after all of these". Seen: older image, no `egress.bin`, `check` 66 |
| 2, 994 against 023 and 1022 | 994: "a complete line `changed` after its first line". Seen: `changed` as first line, `CARD-E-EVIDENCE` from `export`, `check`, `report` and `compare` |
| 3, 1016 with `--epoch` | 1156 keeps `CARD-E-IMAGE-FOREIGN` before `NC-E-INVARIANT`, and the rule of reading applies to 1016. Seen: `check --epoch` 65, `export --epoch` 70 |
| 4, 720, 722, 742 | the rule of reading (next section) |
| 5, README B-103 | "every command that reads `epochs.tsv` refuses one of that name" |
| 6, 1024 | "the same `life` and `epoch` lines"; `two_readings_are_the_same_by_their_lines_their_unfinished_end_and_their_refusal` holds both clauses and the case of the format line alone |
| 7, `--epoch` | 1156 and the rule of reading |
| 8, `--previous` and kept images | steps 7 and 8 of the design, the end of 1154, new 1157, and the exception in 536 and in design `:142` |
| Other 1, unreadable `epochs.tsv` | named in 1154 and design step 6; a row in the table test |
| Other 2, devices | rows with a link to `/dev/null` in both tests |
| Other 3, two commits with failing tests | history, nothing to close |
| `mitigated`, §12.1 | the definition now covers a break of any class closed in part |

## Does the rule of reading make the lines true?

Yes, for each line and state I had reported.

| Line | State | Seen | Why the line now holds |
|---|---|---|---|
| 720, 722, 742 | good last image, other file damaged with another world's header | `check`, `report` 65 | step 4 applies |
| 720, 722, 742 | `sp.b` a directory | 74 | step 2 applies |
| 1003 | `sp.b` a directory, `export --epoch 9` | 74 | step 2 applies |
| 1004 | epoch 3 nowhere, foreign `sp.b`, `check` | 65 | step 4 stands before it |
| 1012 | foreign `sp.b`, `check --epoch 9` | 65 | step 4 applies |
| 536 | kept image of another slot count | 1, failed check | excepted by name, 1157 |
| 1014 | no `dlq.bin`, foreign or unreadable kept image, or foreign `--previous` | 65, 74, 65 | steps 7 and 8 stand before it |
| design, "with `--epoch` as without" (`:155`) | one foreign epoch twice, `check --epoch 9` | 65 | step 4 stands before it |
| design, *One epoch by name* (was `:172`) | damaged file with another world's header, `check --epoch 9` | 65 | step 4 applies |

Where the damage carries no foreign header, 720, 722, 742, 1012 and the design's sentence hold as written: exit 0, and the line for the damaged file is printed.

The rule says nothing false that I found. I read the lines on `export`, `check` and `report` for one that names an earlier refusal and contradicts the order, and found none. The rule stands in both documents and says the same in each.

## Plants

Scratch clone of `30ce9e8f`, `proof-core` and `proof-check` whole, under the machine lock. Same plants as in `INSPECT-2.md`; J1 and J2 are new. "Table" is `order::of_any_two_conditions_the_earlier_one_of_the_design_is_what_the_command_says`.

| Plant | Tests that fail |
|---|---|
| none | none (233 and 29 passed) |
| I1 `epochs.tsv` before the images, with a manifest | 4: the three of last time and the table |
| I2 unreadable `epochs.tsv` before the images | the table |
| I3 sinks before `NOT-LAST` | the table, `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state` |
| I4 refusals of a growing file count as different | `two_readings_are_the_same_...` |
| I5 unfinished line not compared | `two_readings_are_the_same_...` |
| I6 character device opened | the table, `an_epochs_file_that_is_no_regular_file_...` |
| J1 `check` looks at `dlq.bin` before `egress.bin` | the table alone, so no older test held this pair |
| J2 `export` takes `command.lock` before it judges the file to write | the table and 4 in `files` |

## The table test (`order.rs`)

- **Order.** `ORDER` follows the design's ten steps, 1154 and 1156, sub-steps included. "A later epoch recorded" stands last. That is right for `check` and `report`, where it is exit 1; for `export` it is `NOT-LAST`, and no later step concerns `export`.
- **It runs the commands.** Each case copies a real run directory, puts it into both states and starts the binary five times. It compares the exit code, the code name and words on stderr, and whether a result was printed. A condition that does not concern a command must be passed over. J1 and J2 show that a wrong order in the program fails it.
- **Count.** 34 conditions make 561 pairs; less 53 it is 508, and with 34 single ones and the untouched directory 543, which the test asserts.
- **Reasons in `APART`.** All ten are true. "One refusal, of which the design gives no order" (header and tag of another run, in two files) is a real gap in the text, and harmless: both are 65 `CARD-E-IMAGE-FOREIGN`.

## For a break entry, not blocking

1. **1156 and 1005 against the design, one file with two faults.** `images/epoch-2.img` holds an image of another slot count and another epoch. `check --epoch 2` says `CARD-E-IMAGE-FOREIGN`, as the design's "the one that its header page gives comes first" requires. 1005 asks for `NC-E-SAVEPOINT-INVALID`, and 1156 names the two without an order between them. Both are 65.
2. **742 is now silent where no savepoint file is valid**, because a refusal applies there. `report` prints the lines all the same, and `a_report_without_a_valid_image_names_every_damaged_file_and_is_refused` holds it. 720 names that case itself; 742 could do the same.
3. **Step 1 does not mention a standard output that cannot be written** (74). The paragraph on standard output gives its place.

## What I ran

- The two test binaries, unplanted and under eight plants.
- The hand cases of `INSPECT-2.md` and eight more (`images/` unreadable or a file, both sinks missing, `--previous` not earlier with a missing sink, and others). All agree with the design's order.
- `round3/card-year.log`: at `30ce9e8f`, 2,522 passed, 0 failed, 17 ignored, exit 0, as claimed.
- `git diff ef62be98 30ce9e8f -- crates conformance` is empty; no `PROOF` id stands twice; no clause "unless an earlier refusal of ..." is left.

The first start of the hand cases failed (script not executable); I ran them again after the plants. No existing worktree was touched.

## Not verified

- The card-year leg and the author's own plants: logs read, not rerun. The workspace legs of the gate, which the author did not run at this head either.
- A refused memory request as one of a pair. The table has no such condition.
- `run` with `changed` as the first line, and the readings script of `INSPECT-2.md`: not repeated by hand at this head; the new test covers the readings.
