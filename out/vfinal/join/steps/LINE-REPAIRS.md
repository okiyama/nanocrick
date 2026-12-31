# Older lines that were false on the joined line

`cc/line`, from `30b58cd5` to **`bfd00922`**. Checked against the line with versions 1 to 10, 12, 17, 20 and 21. Nothing is taken from version 19.

## Named by the inspectors and the author of version 19

| Line | Finding | Now |
|---|---|---|
| `WORLD-007` | false from 9 on: `slot_count` also has the refund places | "of rules version 8 or lower". From 9 on `WORLD-199` refuses a `slot_count` that is too large, and world design §5.2 has the formula |
| `WORLD-100` | the same | "8 or lower". From 9 on `WORLD-798` |
| `ENGINE-TICK-031` | false from 6 on. **Also at 5 by the letter:** a cycle close sets `cycle_requests` to 0 (`TICK-035`) | "4 or 5", with bytes 42 to 43 of the AUTH slots excepted at 5 |
| `WORLD-287` | **not false here.** "None for any other value but" lists 5 to 10, 12, 17, 20 and 21, and each of these has a line of its own. It was false on the author's branch, where only 5 was named | unchanged |

## Found beside them

I searched the engine and world lines that name no version and claim an exact result. These were false too.

| Line | Finding | Now |
|---|---|---|
| `ENGINE-TICK-001` | says "exactly as `rules-design.md` §6.1 to §6.6" for every version; false at the latest from 12 on, where a TICK also ends tokens | "3 or lower". Every version from 4 on has its own line |
| `ENGINE-OPS-016` | from 8 on an opening also writes the rate (`OPS-133`) | "7 or lower" |
| `ENGINE-OPS-020` | from 10 on the record leg also writes byte 1 (`OPS-173`, `-427`) | byte 1 excepted from 10 on |
| `ENGINE-OPS-062` | at 17 `card.limit` sets `op_scratch[2]` for a late answer (`OPS-358`) | the late answer excepted |
| `WORLD-216` and world design §2.3 | the list of sections with accepted values ended at §17.1 | §18.1, §20.1, §25.1, §28.1, §29.1 added |

No marker changed: each `[x]` line now claims less than before, but for `WORLD-216`, which names more versions; a version that is not built does not count for the marker.

**Not covered.** The 623 proof lines that the author of 19 did not read, I did not read either. My search went by words ("exactly as", "no other byte" and the like), not line by line.

## For step 13: version 7's lines have new numbers

1. **`renumber.py` already handles it.** I ran `plan`, `apply` and `verify` for `cc/v13-text` at `fa07907b` in a throwaway clone: it moves the lines that 13 took over from version 7 along with 13's own, so all 34 stand under the line's numbers, and `verify` finds digits alone changed.
2. **So step 13 must merge the renumbered copy and never the branch itself,** and must run `plan --only v13-text` first, since the plan still holds the older head `c73777bb`.
3. **Three lines need reading by hand at the merge,** because the line has other words there: `ENGINE-RUN-274`, `PROOF-397`, `WORLD-109`; and where both sides bound a line, the lower end holds (table in version 13's page).

## Checks

`joined_check.py`: no errors. `lines` of all seven document scripts and `facts` of `complete` and `tokens`: ok. Proof §6.6, and all files outside `docs/intent/gym/card-year/`, unchanged.

## Example rows, found by the joined models

Three rows of the example pages were false on the line and are corrected with the joined models: `legs` in F25 (version 10), `R = 21` in E35 (version 20), and `flags` of S62 played at version 17. Reasons, and the rows that become false when 13, 16, 18, 19 or 22 joins, are in `../model-task/PART-1.md`.
