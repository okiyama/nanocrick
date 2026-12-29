# World lane of rules version 4: notes

Worktree `/home/julian/Projects/nanocrick-v4-world`, branch `cc/v4-world`, base `4f817f79`.

## Forks decided

1. **The version the world names to `wire`.** `wire::RULES_VERSIONS` ends at 3 on this branch, and `RunConstants::new` and
   `classify` refuse or misread 4. `Rules::wire_version()` gives `wire` the lower of the version and the highest one `wire`
   follows. Record kinds, ids and times are equal at versions 3 and 4, so the bytes are right, and when `wire` follows 4 the
   helper gives 4 without an edit. The other reading, editing `src/wire/consts.rs`, is the pipeline lane's and would let
   `run` accept a version it does not follow. Cheaper to reverse: this one; after the merge `wire_version()` can become
   `version()` in four callers.
2. **`mutate` refuses `Rules::Unknown`** instead of asking `RULES_VERSIONS`, for the same reason.
3. **A request cut in two by a TICK (W19).** `world-design.md` §7.1 makes the second leg a request of its own, and the
   nearest earlier request is the one a clearing names. So the term counts from the second leg.
4. **Kind 46 touches the clearing alone.** §8.3 names no partner, so an application that has changed the request does not
   keep its clearing from moving.
5. **`approvals_never_cleared` is 0 in memory at versions 1 to 3** and has no line there, like the payment counts at version 1.

## Compile sites outside the lane's files

- `gym/card-year/tests/proof-core/support.rs`: a `WorldCounts` literal has `approvals_never_cleared: 0`.
- `src/proof/**`: none.

## For the text

- WORLD-244 speaks of "another rules version than 2 and 3"; WORLD-304 does not name `V4`; WORLD-216 does not name §2.6;
  the list of WORLD-339 lacks 383 to 385; WORLD-368 covers version 3 only. The design's §11 and the later lines were followed.
- `world-design.md` §8.3 cited step 4 of §8.1 for a refusal that is step 5. Corrected on this branch.

## For the merger and the other lanes

- Pipeline: `RULES_VERSIONS` to 4, `HOLD_DAYS` from `params.rules.holds()`, and in `src/run/constants.rs` the late fee amounts
  of `Rules::V4` (the match there takes `V3` alone and gives a version 4 run 0 and 0; use `rules.late_fees()`).
  Until then `run` refuses a version 4 manifest with 65.
- Proof: the names `expiry`, `hostile-expiry` and `hostile-expiry-clearing_after_expiry` in the fixture list and the command
  line; V26 to V30; `check` and `report` at version 4.
