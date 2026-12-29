# Lane L3a, the oracle: what the coordinator hands over

This page and `out/v3/RULINGS-V3.md` and `out/v3/INSPECT-ORACLE.md` are the only files of the notes directory the oracle's author reads. Everything else under `out/v3/` is closed to this lane, because the oracle has to stay independent of the pipeline and of the models other people wrote.

## Where the oracle stands

The oracle (`gym/card-year/oracle`, package `nc-gym-card-oracle`) follows rules versions 1, 2 and 3 as version 3 was first written: the late fee. An inspection of that code (`INSPECT-ORACLE.md`) found it fit to build on, with these points open:

- **N1.** No test holds the rule that the look back over six cycles for the repeat amount does not stop at a year's end. The rules text now has a worked example for it (find it in `rules-specs.md` / `rules-design.md` §10.3 by searching for the year's end). The inspection's case: example F11 with payments of 10,000 on 20 November and 20 December; the TICK at 25 January 2029 must charge 4,100, not 3,000 (`cycle_late_fee` 4,100, `posted_balance` 587,100).
- **N2.** PROOF-1065 asks for a refusal that names the field (`late_fee_first`, `late_fee_repeat`); `src/plan.rs` writes the names in capitals and names only the first when both are out of range. Read the line as it stands now and make the oracle agree.
- **N3.** No oracle test cites PROOF-1065, 1066 or 1067, though tests cover their content; 1067 hangs on one test.

## What the rules text has gained since the oracle was written

At rules version 3 a payment that a higher payment number has overtaken is credited when at most five numbers have overtaken it, and the statement text names the possible late fee. The rules text (`rules/rules-design.md`, `rules/rules-specs.md`) is the only source for how. It has worked examples (F21, F22, T1 to T12) with every value.

Tests of the oracle that rest on what the text said before, by the text lane's note:

- `oracle/src/settle/tests/late_fee.rs:884`, `oracle/tests/late_fee.rs:1240` and `:1268`: random payment numbers at versions 2 and 3, resting on the old wording of RULES-WIRE-145 and 146 (versions 2 and 3 give equal bytes). Read the lines as they stand now.
- `oracle/tests/late_fee.rs:1068` cites RULES-AUTH-051 and 053 at version 3; those lines are now narrowed to version 2.

## Lines whose meaning changed after `17de83e3`

The text lane is adding one more commit of corrections on `cc/v3-text`. The coordinator lists here any requirement line whose meaning changes in it:

- `cc/v3-text` is now at `01bd6217` (one commit after `17de83e3`, documents only); `cc/v3` is fast-forwarded to it. Merge it into your branch with `git merge cc/v3`.
- RULES-SETTLE-092 no longer mentions `payment_next`; RULES-SETTLE-063 still requires that field unchanged. Read both as they stand.
- Nothing else in the rules leaf changed meaning. (ENGINE-OPS-030 and PROOF-1176 changed; they are not the oracle's.)
