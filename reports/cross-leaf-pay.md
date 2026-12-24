# Cross-leaf audit of the payments delta (rules version 2)

Read at `1b57894` of `~/projects/nanocrick-cy-payments`, base `980cbd5`. The last world commit is included. Ids are given without `NC-GYM-CARD-`.

**Counts: 2 contradictions (0 blocking), 2 gaps (0 blocking), 3 forks (0 blocking).**

None of them changes a byte of a table, an egress file or a dead-letter file on a stream any leaf generates. F1 is the one that costs time if left: the mutant suite would end with exit 1.

## Contradictions

### C1. Whether a pipeline assembled without a manifest file checks parameter ranges

- Rules, preamble "Who is bound" of `rules-specs.md`: "a pipeline assembled directly from parameters that were never read from a manifest checks no range."
- ENGINE-RUN-149: "If `run_constants` is given a `Manifest` with a run parameter or a derived `slot_count` that `rules-design.md` §2 does not accept, then it shall return `CARD-E-MANIFEST` (exit code 65)." ENGINE-RUN-145 and RUN-016 make `assemble` go through it.
- Scenario: `assemble` with a `Manifest` built in memory whose `approvals_per_account` is 0. By the rules text it returns a pipeline; by the engine it returns 65.
- Fix: rules. Replace the clause by "a pipeline assembled directly gets the same refusals from `run_constants`".

### C2. `cycles_closed` above `C`

- RULES-STMT-052: "if `LEDGER.cycles_closed` … of an account is 0 or greater than `C` when a closed day is processed … the card year shall make no due test for the account on that day." The preamble says the pipeline satisfies every line.
- ENGINE-TICK-012: "If, at an effective TICK, `cycles_closed` of any account exceeds `C`, then `Settlement` shall panic before it writes any byte."
- Scenario: a direct test of `Settlement` on a table with `cycles_closed = C + 1`. One team asserts "no due test, the step finishes", the other a panic. No stream reaches this state.
- Fix: rules. Drop "or greater than `C`" from STMT-052 (the state is excluded by the invariants), or exempt the pipeline there.

## Gaps

### G1. `check` and `report` on an image with a manifest of an unknown rules version

- The manifest reader accepts such a manifest (WORLD-280). PROOF-533 requires `check_inputs`, which refuses it, for run directories only. The output lines (PROOF-174, 578, 579, 586, 592, 657) speak of versions 1 and 2.
- Scenario: `card-year check IMAGE --manifest FILE` with `rules_version = 3`. Refused with 65, or judged as version 1 with exit 0?
- On `cc/card-year`, `src/proof/check_cmd.rs` calls `run_constants` in this branch, which gives 65 by ENGINE-RUN-146. No line protects that.
- Fix: proof. One line: given an image and a manifest, both commands take the constants from `run_constants` and end with its error.

### G2. No tier runs the world tests of the scale `release`

- WORLD-307 and WORLD-308 (both over the set `year`): "the test … belongs to the scale `release`."
- `proof-design.md` §15: the release tier is `cargo run --release -p nc-gym-card -- attack all`, which runs the suites of proof only; `cargo test` is the fast tier. No proof suite runs `year` below the scale `long` (PROOF-622), and none evaluates these two properties.
- Scenario: the world team marks both tests ignored in the fast tier, as its lines say. Nothing then runs them, and a `year` that misses its approval band is not noticed.
- Fix: proof. §15 adds to the release tier the command that runs the world leaf's release tests, for example `cargo test --release -p nc-gym-card -- --ignored`, and world names the same mechanism.

## Forks

### F1. The edge's test of a PAYMENT address, and the mutant that removes half of it

- `engine-design.md` §3.1: "A `PAYMENT` is well addressed when its `account_slot` is an AUTH slot and `account_slot + A = domain_id`." `rules-design.md` §3.4 instead requires `domain_id` to be a LEDGER slot, and the same sum. The two are equivalent, so both are right as behaviour.
- `proof-design.md` §11.2 has the mutant "The check that `domain_id` is a LEDGER slot is left out", caught by the rejected case `domain_id` 5 (PROOF-640).
- Fork: an edge written from §3.1 has no such check to remove. An edge that makes both checks survives its removal, because `account_slot` 3 is no AUTH slot. In both, the mutant suite cannot reach its expected result.
- Fix: engine. §3.1 states the test as rules §3.4 does: kind of `domain_id`, then the sum, and no separate test of `account_slot`.

### F2. Where the mutant "A payment is taken at `R = 1`" is made

- ENGINE-OPS-038 (`card.edge`) and OPS-040 (`card.network`) both keep kind 5 out at version 1. The mutant table does not name the operator.
- Made in `card.network` it is unreachable behind the edge, and P1 at `R = 1` passes. Made in `card.edge` the record is missing from the dead letters, and the case fails as wanted.
- Fix: proof. The table says "in `card.edge`".

### F3. `run --rules-version 2` on a directory whose manifest has version 3

- PROOF-646 gives `CARD-E-STREAM-DIFFERS`. PROOF-540 with ENGINE-RUN-036 gives `CARD-E-MANIFEST`. Both exit 65, so only the code name differs.
- Fix: proof. PROOF-646 applies to a manifest that `check_inputs` accepts.

## Junction 1: the rules version, value by value

One source: the manifest line `rules_version`, held in `params.rules`. Operators and `Settlement` read it from the run constants; the oracle gets it as a parameter.

| Value and place | Who refuses | Result |
|---|---|---|
| 1 or 2 | nobody | runs under that version |
| flag 0, 3, not a number | argument parser, before any file (PROOF-577) | 64 |
| flag absent | nobody (PROOF-576) | version of the set or fixture |
| flag with `--fixture` | argument parser (PROOF-647) | 64 |
| `set_rules_version(0 or 3)` | world (WORLD-243) | 64 |
| `generate`, `validate` with 0 or 3 | world, first of all checks (WORLD-305, 235) | 64, names `rules_version` |
| manifest line absent, not a number, `01`, above `u32` | manifest reader | 65; from `start`, `CARD-E-MANIFEST` (ENGINE-RUN-035) |
| manifest 0 or 3, lines of version 1 | the reader accepts (WORLD-280, 313) | see the next five rows |
| the same, `start` and `check_inputs` | engine, before length and hash of the ingress (RUN-036) | `CARD-E-MANIFEST`, 65 |
| the same, `assemble`, `run_constants`, `check_images` | engine (RUN-145, 146, 148) | `CARD-E-MANIFEST`, 65 |
| the same, base of `mutate` | world (WORLD-132) | 65 |
| the same, `world::check` | nobody; judged as version 1 (WORLD-312) | a report |
| the same, `check` or `report` on an image | not stated | G1 |
| manifest 1 or 3 with payment lines, 2 without | manifest reader (WORLD-278, 279) | 65 |
| oracle `Model::new` with 0 or 3 | oracle (PROOF-597) | an error naming `rules_version` |
| directory of the other version | `run`: PROOF-646; `generate`: WORLD-085 | 65 `CARD-E-STREAM-DIFFERS`; 64 |
| image tagged under the other version | engine (RUN-147), proof (PROOF-537) | `CARD-E-IMAGE-FOREIGN`, 65 |

## Clean

- **2, version 1 bytes.** I compared every reworded line with its old text. Manifest text, directory name, slot bytes, mutation kinds, digest, printed texts and checker output are all limited by version. Only the set `year` changes meaning, and nothing pins the old one.
- **3, PAYMENT record.** Offsets, widths, reason 11 with operator 0, CRC rule, exact sum and byte ownership agree in rules, engine, world and proof.
- **4, minimum, due test, mark.** All leaves take `STATEMENT.due_day` and end it with the TICK at 00:00 UTC of the next day. The order is credit, due test, cycle close. The three accounts, traced through both closes with my own model (balance 30,000, minimum 2,500, second cut on 2 February):

| Account | `past_due` after 24 January | Statement 1 `payments` | `new_balance` | Mark |
|---|---|---|---|---|
| pays 2,500 in the last window of the due day | 0 | 2,500 | 27,500 | no |
| pays 2,499 there | 1 | 2,499 | 27,501 | yes |
| pays 2,500 one day late | 1 | 2,500 | 27,500 | yes |

- The expected values of P0 to P21 and of the rejected cases follow from the rules. The marks of `calendar` agree for all 28 cycle days. The due day lies 23 to 26 days after the closing day, inside the 22 to 31 of WORLD-254.
- **5, interfaces.** Every function and type that one leaf uses from another is declared there with the same signature.
- **6, mutation kinds 34 to 45.** Effects agree with rules and proof, including the new wording of kind 35 (next payment in stream order).
- **7, fixtures.** Names, sizes and the 45 kinds agree. Run with the world author's Python generator, which reproduces the pinned hashes of `slice` and of the reference stream, `payments` meets every item of the floor in PROOF-629 to 634 and 663. Two items rest on one instance each: the whole balance below 2,500 (PROOF-663, WORLD-311) and the negative balance (PROOF-633). The busiest account has 113 of 192 approvals, and 147 at most over the seeds 1 to 20. The variant of WORLD-310 has 2 overtaken payments. `year` approves 94.7%.
- **8, ids.** 1,542 ids, no duplicate, none removed since the base, 249 new. The only id cited but not defined here is ENGINE-RUN-155 (`proof-design.md`, line 815). It exists on `cc/card-year` and says what proof expects.
- Lines with more than one requirement, none blocking: WORLD-242, 255, 277, 303, 304; PROOF-583, 584, 611; RULES-WIRE-023, INV-031, INV-033.
- **Golden texts.** PROOF-637 names five files. They are on `cc/card-year-pay` (`46e7190`), not on `cc/card-year`, which removed them on purpose in `b75ed92`. The proof team must start from the former.

## Not checked

- No Rust code of the delta was compared and no cargo command was run.
- `hostile-payments` with all 45 kinds in one request was not simulated. That each kind finds a target there rests on the world author's script, which I did not run.
- The generator behind the numbers of junction 7 is the world author's, so an error it shares with the world text would not show. The due-day traces and `calendar` use my own model.
- WORLD-308 in its new form (requests no CLEARING names) was not evaluated over `year`. With the generator's own decisions, each month has at least 107 requests declined for funds.
- PROOF-624 to 626 were not compared with the code on `cc/card-year`.
