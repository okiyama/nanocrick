# Rules version 24, an account that changes during the year: for the inspector

Branch `cc/changes-text`, base `cc/v7-text` at `8836746e`, head `@@HEAD@@`, not pushed. Worktree `/home/julian/Projects/nanocrick-changes-text`. Documents and Python only. Source: the decision draft on `cc/sk-account-changes` at `d54a2d63`.

Read in this order: `rules/account-changes-design.md`, `rules/account-changes-examples.md` (N2, N9, N10, N13, N15, N20, L3, L9, L21, L22, R1, R3, R7 to R11), `rules/account-changes-specs.md`, `decisions/account-changes.md`; then engine §12, world §16, proof §18.

## Where my reading differs from the rulings page or the draft

1. **Comment 52(a)(1)-3.ii is in neither.** When a limit is lowered in the first year of an account, fees above 25% of the lower limit are waived or credited. Nothing follows here, because the late fee is the only fee and is exempt (1026.52(a)(2)(i)). A later area that adds a fee has to look at a cut. Design §12 and §13.1 say so.
2. **Comment 11(a)-2 is in neither, and bears on question 9.** A refund of a credit balance is measured when it is due, and debits that have arrived by then count. The allowance after a cut (design §12) therefore speaks of open holds only, which are not yet debits.
3. **1026.55(b)(7)** (an index that is replaced) is one more case in which an issuer may raise a rate. The omission of rate changes stands as ruled.
4. **The draft's test for a used-up request limit is not enough.** Version 5's text compares the count with the limit for equality. After a limit is lowered below the count that test lets every request through. The new lines say `<` and `>=` (`CHANGE-042`, `-043`; engine design §12.1). The oracle's code has `>=` already (`oracle/src/legs.rs:220`); `card.limit` has to be looked at.
5. **The set of the generator had to change.** With the values I first wrote, four of the eight floors were 0. `changes_world.py` found it; the values in world §16.1 are measured.
6. **"Overtaken" exists only inside one window.** A request number below `window_base` is a repeat whatever the limit. My first counter for the floor "overtaken requests after a removal" looked at `limit_next` and stayed 0.

## What was run

Python 3, `nice -n 15`, load above 50, no run spans a suspend (the last ended at 15:12 on 30 December). In `gym/card-year/third-model/account-changes/`:

@@RUNS@@

`lines_check.py [bounds]` and `sections_check.py` in this folder compare the documents with the base:

@@LINES@@

## Claims to check

- The highest number of a kind holds, whatever the order, as long as no change is refused (`CHANGE-045`). Beyond two empty places it does not: N9 and N10 have the same three records and differ by a TICK.
- Three records pin a limit for the run with `Q = 8`, and `Q / 3` rounded up in general; `changes_prose.py` tries every smaller set for `Q` 1 to 12.
- `LIMIT_SET` stays as it is and never undoes a numbered change (R3, R5, R6, O3).
- Without a numbered change and without a `LIMIT_SET` of 65,535 the versions 7 and 24 give one table (`CHANGE-044`).
- `old_value` and `held_before` are read by no rule. They are there for the credit-balance area.

## What changed against the draft, and why

- The answer to "what does a place that was refused count as": not empty, but it does not raise the highest number taken. The draft left it open. Counted as empty, three refused changes would block an account for good.
- The stored day is that in which the window ends, the rule of payments.
- The generator's rates of the draft (repeats and exchanges in ordinary streams) became mutation kinds, as version 7 does it.
- "Remove" is stored as 65,535 also where a `LIMIT_SET` wrote that value, because the slot does not say who wrote it. So the equality with version 7 has that one exception (R7, R8).

## Numbers taken

Record kind 21; slot kind CHANGE; run setting `changes_per_account` (`Q`); `CHANGE-001` to `-060`; VG1 to VG7; HR-G1 to HR-G11; `ENGINE-OPS-090` to `-097`; `ENGINE-TICK-044` to `-048`; `ENGINE-SETTLE-095`, `-096`; `ENGINE-RUN-236` to `-243`; `WORLD-549` to `-614`; `PROOF-1374` to `-1420`; draw concern 16, stream rank 8, property W23, mutation kinds 69 to 79; engine design §12, world design §16, proof design §18. The lanes written side by side take the same next numbers in the engine, world and proof leaves (openings does); the merge has to renumber one of them. No response code and no byte of an existing slot is taken. No break was found, so `BREAKS.md` is untouched.

## Shared-file changes to revisit at a merge

- `card-year-design.md`: §4 id plan, §5 path, §6 a paragraph, §8.1 Regulation B, §8.2 seven hashes and dates, §10 a row.
- `rules/rules-design.md`: §1 (table, two paragraphs), §2.1, §2.3, §2.4, §3.2, §3.4 (test 11), §4 zones, §6.1 (new step 3.3), §7, §9 to §11, §14, §17.
- The id plan: `slot_count` grows behind the approvals. A version between 7 and 24 that adds slots moves the CHANGE slots, and with them every slot number in the examples.
- `RULES_VERSIONS`, the version lists in engine, world and proof, and `8 ..= 23` in `ENGINE-RUN-231`: each version between adds its number.
- `unknown_kind` offers 22 at version 24.
- Step order: changes come after everything a step does for its closed days and before `open_to_buy`. An area that adds work there has to say on which side it stands.
- `LIMIT-042` lists every byte that settlement writes.

## Forks taken, for Julian

1. **How far a change may run ahead: two missing numbers.** The issuer numbers its changes. If one arrives while more than two before it are missing, it is refused for good. *Rests on* no source; it is a guess. A greater number believes a wrong message sooner; a smaller one loses more good changes when messages are lost. *Case:* limit 90,000 by change 0; changes 1 to 3 lost; change 4 (80,000) is refused and the limit stays 90,000 until the issuer repeats one of 1 to 3. *To reverse:* one constant, but under a new version number, since the version says which messages are believed.
2. **Eight changes for an account in a run.** Also a guess. It is a setting; another number costs 64 bytes for each account and place.
3. **A refused change stays refused** when the gap fills later. Letting it wait would apply it months later. *To reverse:* a rule of one line, and the examples N9, N11, N14, N20.
4. **A limit lowered below what is owed.** The account owes 60,000 and holds 20,000 under a limit of 100,000; the limit becomes 70,000. *Taken:* the approval stands, 80,000 are owed after clearing, nothing can be spent until the debt is below 70,000, no fee. *Else:* the cut waits until debt and holds fit (a cardholder avoids it by spending), or the approval is taken back (the merchant has it all the same, and 90,000 can be owed). *Rests on* 12 CFR 1026.56(b)(2) for paying without a fee. No past-due mark depends on it: the minimum payment follows from the balance alone.
5. **A cut takes effect at the next settlement step**, up to an hour later. A purchase in between is approved under the old limit (L9). At once would need the change in the account's own slot, where two bytes are left.
6. **Payout of a credit balance after a cut.** Limit 100,000, 5,000 in credit, 20,000 held, cut to 10,000: by the limit in force the cardholder gets 0; *taken:* 5,000, because the holds from before the cut are measured by the old limit. *The price:* with 5,000,000 in credit, 5,000,000 held and a cut to 0, 100,000 are paid and later owed. It is written as a need of the credit-balance area. This and fork 3 are the ones I am least sure of.
7. **A removed request limit** means that no request is declined for its number any more, also one that a later request overtook. That holds for the stored value 65,535 whoever wrote it, so an account whose old record set 65,535 behaves otherwise at 24 than at 7 (R7, R8).
8. **No letter after a cut.** Regulation B asks for a notice within 30 days (12 CFR 1002.9(a)). The card year records none and says so.

## Not verified

- No Rust was run or built. Nothing of version 24 exists in code.
- The world text was checked by a Python generator that writes records only: no manifest, no digest of a manifest, and none of the kinds 1 to 68 over `changes`. The floor of `hostile-changes` (`PROOF-1384`) was not measured.
- The mutant table (proof §18.7) names what the Python misreadings break. The Rust mutants are for the code lane.
- Not guarded by any script: sentences without a number, the figures taken from a source, and most numbers in the engine, world and proof lines.
- The 48,468 cents of the appendix are recomputed under one reading: 47,500 for a cycle of 31 days at 24% / 365.
- The needs of other areas (design §12) were written from their texts as they stand on their branches; none of them was played together with this version.

## Rust tests that read changed files, and places for the builders

- `tests/proof-errors.rs:164` reads proof design from "The suite must be able to fail" to the next chapter; that part is unchanged. `tests/proof-core/versions.rs:606` reads world lines that name scale `release`; none was added or changed. Both are for the inspector to run. No other test reads a document I changed (search for `docs/intent` in `tests/`, `src/`, `oracle/`).
- `RULES_VERSIONS`, `RecordKind`, `SlotKind`, `fields`/`reserved`/`byte_name`, `RunParams`, `RunConstants::new` and the id plan: `tests/wire.rs`, `tests/run-start.rs`, `tests/run-assemble.rs`, `tests/ops/declarations.rs`.
- The comparison `cycle_requests = request_limit` in `card.limit`: `src/ops/`, `tests/ops/`.
- Step order and write set: `src/settle/settlement.rs`, `tests/settle.rs`.
- `MUTATION_KINDS`, `Rules::of(6)` as the example of an unknown version, `set_rules_version`: `tests/world-params.rs`, `tests/world-mutate.rs`, `src/world/edited/tests.rs`.
- `src/proof/check.rs` (VL2, VL4, VL5 in another form), `src/proof/compare.rs` (names of slots), the suite counts in `tests/proof-core/`.

## Bounded lines, before and after

136 lines, of which 69 are `[x]` and stay so, by the practice of versions 5 and 7: a longer list of versions leaves the marker. No line lost its marker and none is new as `[x]`. Only the changed words are shown, with their neighbours; `lines_check.py bounds` prints this list.

@@BOUNDS@@
