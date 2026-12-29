# Rules version 4, expiry of an approval: for the inspector

Branch `cc/v4-text`, base `0df5b169`, head `929f68be`, twelve commits, not pushed. The sections up to *Not verified* describe `1b6ad50c`; *After inspection* at the end says what changed since and gives the present numbers. Worktree `/home/julian/Projects/nanocrick-v4-text`. Documents and Python only; nothing outside `docs/intent/gym/card-year/` and `gym/card-year/third-model/approval-life/`. Source: `origin/claude/sk-approval-life` at `2d4b60e3`.

Read in this order: `rules/approval-life-design.md` (§5, §6), `rules/approval-life-examples.md` (L1, L4, L25 to L30), `rules/approval-life-specs.md`, `decisions/approval-life.md`, then the paragraphs on version 4 in the engine, world and proof designs.

## What was run

Python 3, in the worktree, no lock:

| Command (`check.py`) | Result |
|---|---|
| `examples` | both models equal on 32 of 32 sections, 1,187 values each |
| `compare 2000` | 2,500 streams (420 at version 3, 2,080 at version 4), 478,829 records, 131,633 barriers: 0 differences, 0 violated invariants; the equality of version 3 and version 4 with a term of 3,660 days held on every stream. Run before the last edit of `check.py`, which touched only `write`; models, invariants and streams are as committed |
| `misreadings 200` | 17 of 17 planted misreadings show as a difference on 250 streams; each also breaks at least one worked example |
| `write`, `vectors` | 240 vectors, 30,514 records, both models equal on all. 197 at version 4, 43 at version 3; 158 hold an expired approval, 84 a late clearing, 99 an owed payment, 7 a statement with a late fee, 6 both an expiry and a late fee |

By script, not in the repository: every number in the first result row of each example L1 to X1 raised by one is noticed (341 of 341); the eight planted images of `proof-design.md` §9.5 each break only the invariant of their row; all 130 new lines are cited by a design document and every full line id cited in backticks exists; no marker of an existing line changed; ids are unique.

No model disagreed with a hand-worked value, and no value of a kept example differs from the source.

## Claims to check

1. **The expiry step** (design §5): confirm, post, expire, then credit of payments. Only at a step that closes a day. Equality expires. The confirming step never expires the same approval, because its age is 0.
2. **What "nothing else changes" covers**: LIFE-015 names `posted`, `flags` and three LEDGER fields. LIFE-011 to 014 are the four writes.
3. **The late clearing** (LIFE-021 to 024): full amount, also above the limit, state stays 4, flags 4 or 6, `confirmed_holds` untouched.
4. **V26 to V30**: V26 to V28 need one table and `HOLD_DAYS`; V29 and V30 need an earlier table. Design §6 lists five wrong programs that pass all of them. The models showed three of these five; the text first named two.
5. **Version 3 and 4 agree while nothing expires** (LIFE-006, PROOF-1214). The models show it with a term of 3,660 days.
6. **The generator never makes a late clearing** (`world-design.md` §2.6, "Why the lag may not exceed the term"). This is an argument on paper; no stream was generated.
7. **The set `expiry` reaches its floor** (WORLD-397 to 402). Estimated by hand from its parameters, never generated. If it misses, the values of the set change and the floor stays.
8. **The mutated fixtures reach a late clearing** (PROOF-1219, 1220, WORLD-404). Same standing as 7.
9. **`L26-aimed`** (PROOF-1223): epochs and survivors 5, 8, 9, 12 were counted by hand.
10. **The engine needs no change**: `HOLD_DAYS` travels like the late fee amounts and only settlement reads it. Read from the design, not tried in code.

## Changed against the source, and why

- Cut to expiry. Reversal and parts stand only in the decision document, in the tables of areas and in the list of free bytes.
- Version 4 stands on version 3 as it is now: overtaken payments (`payments_owed`) and the late fee. The source models had neither the owed bits nor V22 for them; both models have them now, written in two different ways (model A from the set of numbers seen, model B by shifting the bits of the slot).
- The invariants module gained V6, V11 at version 3, V13, V20, V23, V24, V25 and the owed part of V22. The source did not evaluate them.
- Lines of versions 1 to 3 that version 4 widens are bounded in place ("Where `R` is 3 or lower") and have a counterpart in facet LIFE. The source had a table of replaced lines.
- The invariants are V26 to V30 and the house rules HR-L1 to HR-L3.
- Seven days are cited as a house rule. Published text gives none that was opened.
- Every tenth vector is a longer stream, so that late fees occur. In the source's form none did.
- Engine, world and proof text is new; the source had none.

**LIFE numbers, new from source:** 001←002, 002←004, 003←005, 004←006, 005←007, 006←008, 007←033, 008←034, 009 and 010←053 (order; conditions as the post rule left them), 011 to 015←057 to 061, 016←062, 017←063, 018←064, 019←065, 020←067, 021 to 024←068 to 071, 025←097, 026←098, 027←105, 028←102, 029←100, 030←103, 031←104, 032←101, 033←119, 034←116 and 125, 035←117, 036←127, 037←118. Dropped: 001 and 010, because `WIRE-124` and `WIRE-013` now name 4; 016, 032, 055, 056, 072, 073, 096, 115 and 122, because a line of the base already says it for every version from 3 on. The rest of the source's lines belong to reversal and parts.

**Examples:** L1 to L24 kept; L25 to L30 added (expiry on the day the clearing arrives; restart; late clearing above the limit; expiry and late fee in one step; longest term in a short run; longest term to its end). L20 is the shortest term. X1 and X2 are the source's X2 and X3 cut to expiry. All 32 were worked by hand from the text before any model ran.

## Forks taken

Each with the reading that is cheaper to reverse.

1. Existing lines are bounded in place, not listed in a table of replacements.
2. The specs headers say that "or higher" counts, for a marker, only the versions the program follows. Without this, `[x]` lines with "or higher" would claim version 4.
3. Expiry has its own design, specs and examples files under `rules/`.
4. LIFE is numbered from 001 without gaps.
5. The invariants continue at V26.
6. Settlement looks at all `N` approvals of every account at each step that closes a day. No timer index (ruling L6). Its cost is not measured.
7. World: `hold_days`, `uncleared_permille` (default 10, draw concern 12), the count `approvals_never_cleared`, property W19, mutation kind 46 `clearing_after_expiry`, and the small set `expiry`.
8. World: a term shorter than the number of lag weights is refused, so that a well-formed stream has no flag.
9. ENGINE-SETTLE continues at 087. The rulings page does not name this facet.
10. The table of areas is not renumbered; area 5 lands in two parts.
11. Seeded kills run over `expiry` at the scale `release`. Version 3 has no seeded kills over a stream of its own.
12. No new line in the output of `run`: only the names `EXPIRED` and `AFTER_END` on `states` and `flags`.

## Existing lines changed (108, no marker touched)

Bounds only, except WORLD-109 (W1 to W19), WORLD-242 and 303 (hold settings), WORLD-005 (§2.6), WORLD-239 (the set `expiry`), ENGINE-RUN-004 (`HOLD_DAYS` in the list) and PROOF-206 (`HOLD_DAYS` in the list).

- rules/rules-specs.md, 11: RULES-WIRE-124, RULES-WIRE-143, RULES-WIRE-013, RULES-WIRE-108, RULES-WIRE-111, RULES-SETTLE-009, RULES-SETTLE-048, RULES-SETTLE-058, RULES-INV-011, RULES-INV-018, RULES-INV-024
- engine/engine-specs.md, 32: ENGINE-OPS-045, ENGINE-OPS-051, ENGINE-OPS-052, ENGINE-OPS-053, ENGINE-OPS-054, ENGINE-OPS-030, ENGINE-OPS-048, ENGINE-TICK-001, ENGINE-TICK-020, ENGINE-TICK-021, ENGINE-TICK-024, ENGINE-TICK-026, ENGINE-TICK-027, ENGINE-TICK-028, ENGINE-TICK-029, ENGINE-TICK-030, ENGINE-SETTLE-080, ENGINE-SETTLE-081, ENGINE-SETTLE-082, ENGINE-SETTLE-083, ENGINE-SETTLE-084, ENGINE-SETTLE-085, ENGINE-SETTLE-086, ENGINE-RUN-144, ENGINE-RUN-145, ENGINE-RUN-146, ENGINE-RUN-148, ENGINE-RUN-200, ENGINE-RUN-201, ENGINE-RUN-202, ENGINE-RUN-004, ENGINE-RUN-036
- world/world-specs.md, 46: WORLD-005, WORLD-239, WORLD-242, WORLD-243, WORLD-303, WORLD-305, WORLD-344, WORLD-345, WORLD-346, WORLD-349, WORLD-085, WORLD-088, WORLD-091, WORLD-219, WORLD-273, WORLD-276, WORLD-278, WORLD-279, WORLD-358, WORLD-359, WORLD-360, WORLD-361, WORLD-280, WORLD-313, WORLD-325, WORLD-109, WORLD-113, WORLD-121, WORLD-128, WORLD-223, WORLD-225, WORLD-281, WORLD-282, WORLD-283, WORLD-284, WORLD-285, WORLD-286, WORLD-312, WORLD-132, WORLD-150, WORLD-287, WORLD-289, WORLD-364, WORLD-164, WORLD-191, WORLD-194
- proof/proof-specs.md, 19: PROOF-575, PROOF-577, PROOF-646, PROOF-666, PROOF-583, PROOF-206, PROOF-597, PROOF-639, PROOF-1052, PROOF-1053, PROOF-1170, PROOF-1055, PROOF-1056, PROOF-1171, PROOF-1174, PROOF-1065, PROOF-1067, PROOF-1068, PROOF-1177

PROOF-201 (each of V1 to V25 is attacked) was left; PROOF-1202 does it for V26 to V30.

## Seen in the text of version 3, not changed

- `WIRE-143` said "`R` is 3" where `WIRE-141` and `WIRE-142` say "3 or higher". Bounded now, because version 4 needs it. The engine, world and proof lines said "is 3" throughout as well.
- `world-design.md` §8.3 refuses a request for a kind without targets "with exit 64 by step 4 of §8.1". Step 4 there is an exit 65; the refusal with 64 is step 5.
- `gym/card-year/README.md` says the program follows versions 1 and 2, while code and many `[x]` lines are at version 3. Outside the limits of this branch.
- Tests for an unknown rules version use 4 (commit `8dad35e3`). They must change when version 4 is built.
- No invariant on one table rejects an unknown `state` or an unused bit of `flags`. `proof-design.md` §13.2 lists this already.

## Not verified

- No Rust was built or run. No line is tested against the program, and the third model was not compared with the Rust oracle.
- `expiry`, its floor, its mutations and its pinned digests: never generated.
- The cost of the look at every approval per closed day, and of L30 in the program.
- The Mastercard rules were not opened; the design marks them as read in summary. The comments to Regulation Z are cited as the source had them and were not opened again.
- The two models come from one source branch and were both edited here, so their agreement is weaker evidence than two strangers would give.
- The prose of the 45 proof lines was checked against the design by reading, not by a second reader.

# After inspection

`INSPECT.md` found `1b6ad50c` not fit. Five commits since: 5ea66055, 608307da, ec02b9d3, 9d36661f, 929f68be. The inspector's model was not opened.

**1. The contradiction** (5ea66055). `RULES-SETTLE-057` now ends "only as a SETTLE or STMT line or, where `R` is 4 or higher, a LIFE line states". It is the 109th changed line of versions 1 to 3; its marker stays `[x]`. The search for the same form ("only as", "line states", "no other", "nothing else", "no byte", "unchanged", "only when", "exactly", "never") over the four specs files and the designs found no second contradiction. Read against LIFE-009 to 026:

- `SETTLE-031`, `-045`, `-046`, `-049`, `STMT-015`, `WIRE-114`: hold; they speak of an approval that is not open, of bytes that expiry does not write, or of the cycle close alone.
- `SETTLE-009`, `-048`, `-058`, `WIRE-108`, `-111`, `INV-011`, `-018`, `-024`: would contradict, and are already bounded to `R` 3 or lower.
- `ENGINE-TICK-001` ("exactly as `rules-design.md` §6.1 to §6.6 prescribe"): holds, because §6.3 there names the expiry rule. Left.
- `ENGINE-TICK-024`: its byte ranges hold what expiry writes.
- `ENGINE-SETTLE-070` and `-086` ("visit exactly the approvals ..."): hold only if the look for expiries is no visit. The design said so and the specs did not; the head of that section of `engine-specs.md` now does.
- `rules-design.md` §6.3 ("changes no byte that neither §6 nor, in version 4, `approval-life-design.md` §5 names") and `engine-design.md` §4.3: hold.
- World and proof files: no line of this form about slots.

**2. The silence and the two readings** (608307da). The look skips an approval to which the confirm or the post rule applies, also an open one past its term: `engine-design.md` §4.1, `ENGINE-SETTLE-087` (which now also says "in a build without debug assertions", since the other build stops first). The second of the step decides: said in `approval-life-design.md` §5 directly after the rule, in HR-L2, and in row R7 of `proof-design.md` §13.1. Small findings done with it: W6 for mutation kind 46, byte 51, and "is expected to add less" for the cost of the look.

**3. "4 or higher"** (ec02b9d3). ENGINE-OPS-055, TICK-031 to 033, SETTLE-087 and 088, RUN-205, 206, 207, 209; PROOF-206, 1194, 1196 to 1198, 1200, 1205, 1234. RUN-206 was not in the inspector's list. `PROOF-1217`, and `WORLD-397` to `-402`, are cited one by one. The world lines that name version 4 alone stay: that leaf lists versions one by one, as the inspector notes.

**4. Misreadings** (9d36661f, 929f68be).

- **L31**, new: a step at noon closes the day before. By hand: confirmed at 2 Jan 10:00 (208,800), terms end at 813,600, the step is 820,800, the closed day ended at 777,600. It tells the step's second from the day's end, ends two holds in one step, and shows that `settled_s` is not midnight.
- **L32**, new: slot 7 gets its record leg two days late, so slot 8 ends first. One more misreading, found here, passed every example until then: a look that stops at the account's first hold still within its term.
- `approval-life-design.md` §6 lists the wrong programs that pass the invariants always or mostly, each with its examples.
- `proof-design.md` §8 has a table of eight planted images; `PROOF-1233` runs it. All eight were planted in model A over all barriers of their streams: no invariant speaks, and the values in the column "Right" are the model's.
- `PROOF-1236`, new: the oracle suite requires the values of L31 at the barrier of 9 January 12:00. `PROOF-1207` counts 33 streams. Six mutants were added to §11.2.
- §13.2 says what is not shown: that the invariants notice every wrong expiry; a generated step off midnight; a look with a bounded memory (the last row of the inspector's table in section 5).

No invariant was added. One could tie `purchase_count` to the number of posted approvals, but that gap is as old as version 1.

The inspector's eight, and what catches each now:

| Misreading | Example | Mutant in §11.2 | Row of the table in §8 |
|---|---|---|---|
| A hold ends at any step | L1, L25 | L25 | L1 |
| Expiry before posting | L4, L6, L9 | L4 | L4 |
| A late clearing keeps `settled_s` | L5, L25 | L5 | L5 |
| A late clearing without `OVER_CLEARED` | L7, L27 | L7 | L7 |
| `settled_s` is the end of the term | L1, L3 | none; the stated values of L1 | L1 |
| The end of the closed day decides | L31 | L31 | L31 |
| A late clearing not counted | L5 | L5 | L5 |
| `settled_s` is midnight | L10, L31 | L10 | L10 |

One hold per account and step: L31, its mutant and its row.

`INSPECT.md` does not name its other 23, only that an invariant reports each. They are therefore not listed here one by one. The list below is that of `check.py misreadings 200`, which also has 31, chosen independently and including the nine above. Each breaks at least one example, and the command now fails when one does not. Counts are streams among the first 40 that the misreading changed.

| Misreading planted in model B | Examples | Invariants that speak |
|---|---|---|
| the term ends after equality, not at it | L2 L19 L22 L30 | LIFE-029 36 |
| the term runs from the request | L23 | LIFE-032 33 |
| the term counts days, not seconds | L1 L3 L4 L5 and 13 more | LIFE-032 36 |
| the term is compared with the end of the last closed day | L31 | silent |
| the term is always 7 days | L20 L29 L30 | LIFE-029 40 |
| one hold per account and step ends | L31 | LIFE-029 28 |
| one hold per step ends | L31 | LIFE-029 35 |
| the look stops at an account's first hold within its term | L32 | LIFE-029 7 |
| an approval without a request record expires | L15 | LIFE-027 19, LIFE-031 40 |
| a declined approval expires | L14 | LIFE-027 4, LIFE-028 39, LIFE-030 33, LIFE-031 40 |
| expiry at any step, not only one that closes a day | L1 L3 L4 L5 and 13 more | silent |
| nothing expires | L1 L2 L3 L5 and 21 more | LIFE-029 40 |
| expiry in version 3 too | L21 | INV-011 5, INV-018 33, WIRE-108 34, WIRE-111 22 |
| expiry leaves settled_s | L1 L2 L3 L5 and 17 more | LIFE-032 40 |
| expiry sets settled_s to the end of the term | L1 L3 L5 L10 and 13 more | silent |
| expiry sets settled_s to midnight, not to the step's second | L10 L31 | LIFE-032 19 |
| expiry sets AFTER_END | L1 L2 L3 L5 and 17 more | LIFE-030 40 |
| the step's open_to_buy leaves out the release | L1 L2 L3 L5 and 17 more | INV-014 34 |
| expiry counts as a purchase | L1 L2 L3 L5 and 21 more | silent |
| expiry does not release the hold on LEDGER | L1 L2 L3 L5 and 21 more | INV-001 40 |
| expiry leaves the hold in the slot | L1 L2 L3 L5 and 21 more | INV-001 40, INV-008 40, LIFE-031 40 |
| expiry comes before the posting | L4 L6 L9 | silent |
| a clearing after the expiry makes the approval CLEARED | L5 L7 L8 L12 and 4 more | LIFE-028 35, LIFE-030 40 |
| a clearing after the expiry is not posted | L5 L7 L8 L12 and 4 more | INV-016 40 |
| a clearing after the expiry carries no AFTER_END | L5 L7 L8 L12 and 4 more | LIFE-030 40 |
| a clearing after the expiry never carries OVER_CLEARED | L7 L27 | silent |
| a clearing after the expiry leaves settled_s | L5 L7 L8 L12 and 4 more | silent |
| a clearing after the expiry is no purchase of the cycle's count | L5 L7 L8 L12 and 4 more | silent |
| a clearing after the expiry is posted up to the approved amount | L7 L27 | INV-009 32 |
| a clearing after the expiry sets NO_APPROVAL | L5 L7 L8 L12 and 4 more | LIFE-027 12, LIFE-031 40 |
| a clearing after the expiry takes its amount off the holds | L5 L7 L8 L12 and 4 more | INV-001 40, WIRE-023 40 |

**5. Runs at `929f68be`.** `examples`: 34 of 34, 1,342 values, both models. `compare 2000`: 2,500 streams, 0 differences, 0 violated invariants. `vectors`: 240 of 240; regenerated, byte for byte the same file, because the models and streams did not change. `misreadings 200`: 31 of 31. Citations: 131 new lines, every one cited, no dangling id, no duplicate, no marker of an old line changed.

**Still open.** Nothing of *Not verified* above has changed: no Rust, `expiry` never generated, sources not opened. The README and the step number in `world-design.md` §8.3 stand as listed. The inspector has not seen L31 and L32 as they are written here.
