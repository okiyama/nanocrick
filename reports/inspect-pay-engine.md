# Inspection: payments delta of the engine leaf (`980cbd5..HEAD`, NC-GYM-CARD-ENGINE)

Worktree `~/projects/nanocrick-cy-payments`, read 2026-12-24 about 00:20 to 00:30. HEAD moved from `fb1df4a` to
`3cf9e2f` while I read; that commit touches the proof leaf only. Engine and rules files are those of `8408cab`.
Short ids drop `NC-GYM-CARD-ENGINE-` (`OPS`, `TICK`, `RUN`) or `NC-GYM-CARD-RULES-` (`WIRE`, `AUTH`, `SETTLE`, `STMT`).
`WORLD-` ids are `NC-GYM-CARD-WORLD-`.

**19 new lines (OPS 9, TICK 4, RUN 6), 10 edited lines; 211 lines in the file, ids unique, all `[ ]`.
1 BLOCKING, 12 NON-BLOCKING, 5 FORKS.**

- **(a) Version 1:** I found no input on which state, egress, dead letters or declarations differ at `R = 1`. The
  author's list of lines that hold this is true but not complete (N1).
- **(b) Rules coverage:** every rule of the delta that the engine must carry out has a line. None contradicts its rule.
- **(c) `R`:** every hop from the manifest to the operators and settlement is named, with type and refusal.

## BLOCKING

**B1. RUN-147 describes two manifests that cannot both exist.**
"... in a run of the same `ingress.bin` whose manifest differs from the given one **in the rules version alone**".
- WORLD-278 and WORLD-279 make the reader refuse a manifest with `rules_version = 2` that lacks the ten version 2
  lines, and one with `rules_version = 1` that has them. Two manifests that parse and differ in the version therefore
  also differ in ten lines. Read literally, the line holds of no real pair.
- A test can build the pair by hand: `Manifest { rules_version: 2, ..v1 }` with `params.payments = None`. But
  `check_images` takes `RUN_TAG` from `Manifest::identity()`, a hash of `to_bytes()`. No world line says what
  `to_bytes` writes there: WORLD-273 orders it to write settings the value does not have. A writer that panics is allowed.
- The same trap waits in RUN-143, RUN-003 and OPS/TICK fixtures at `R = 2` that start from a hand-built version 1 `Manifest`.
- *Smallest fix:* "whose manifest differs from the given one only in the line `rules_version` and the lines that
  rules version 2 adds (`world-design.md` §6.1)". Add to `engine-design.md` §5.1: a `Manifest` with `rules_version` 2
  built by hand has `params.payments = Some`.

## NON-BLOCKING

**N1. The list of lines that hold version 1 (design §2) is incomplete.**
- OPS-044 compares `R = 1` with `R = 2` in the new program, not with the old one. A change made at both versions satisfies it.
- What pins codes 1 to 4 to the old behaviour is OPS-006 to OPS-013 and OPS-015 to OPS-037, all unedited in substance.
- Also missing: TICK-002, 003, 011, 012, 014 (ignored TICKs, bounds) and RUN-001, 002, 003, 006, 098.
- I found no line in any leaf that pins the digest of a version 1 run. The world leaf pins the manifest and stream
  digests only. A test that requires the known slice digest would be the one direct proof of claim (a).

**N2. Existing tests contradict the delta, or stop testing what they cite.** Whoever builds this will meet them:

| Test | Today | Under the delta |
|---|---|---|
| `src/run/inputs/tests.rs` 200, RUN-036 | refuses 0 and 2 | 2 is accepted; use 0 and 3 |
| `tests/run-assemble.rs` 324, RUN-019 | version 99 still assembles | RUN-145 refuses it |
| `tests/run-start.rs` 923, RUN-036 | edits 1 to 2 | still refused, but by the reader (WORLD-279); use 3 |
| `tests/wire.rs` 324, WIRE-013 | `RULES_VERSION == 1` | design §5.1: no such constant |
| about 20 `RunParams { .. }` literals in wire, ops, settle, run and proof tests | compile | need the new field |

**N3. The `wire` items the lanes share are not all named.** Design §5.1 names `RunParams.rules_version`,
`RunConstants::rules_version()` and the refusal name `R`. It then says a kind "can be answered only with `R`, never from
the code alone", but `RecordKind::from_code(u16)` answers from the code alone and is used by `ops` and `world`, and
`RecordKind::ALL` by tests of `proof` and `world`. No document gives its new signature, the payment payload view, or the Rust type of the `u48`
field (`Field::width` is documented as 1, 2, 4 or 8). `RULES_VERSION` is still used by `world/generate.rs`,
`world/mutate.rs` and `run/inputs.rs`. *Fix:* land `wire` first, alone.

**N4. RUN-016 against RUN-145.** RUN-016: "`assemble` shall call the tick function it is given exactly once". RUN-145:
"without calling the tick function". *Fix:* begin RUN-016 with "When the manifest's rules version is 1 or 2".

**N5. RUN-048 and RUN-049 against RUN-148.** With version 3 and no image file, RUN-048 demands `Images::Absent` and
RUN-148 `CARD-E-MANIFEST`. Only a direct call of `check_images` can show it, since `start` refuses at step 4.
*Fix:* add "whatever image files exist" to RUN-148. The present code already derives the constants first.

**N6. The order "due tests before the day's closes" rests on TICK-001 alone, and no stream shows it.**
Only a crafted table does: `C >= 2`, `cycles_closed` 1, `statement(a, 0).due_day = d`, `dom(d) = cycle_day`,
`minimum_due` 2,500, `cycle_payments` 0. The rules give the new statement `flags` 1. The reverse order gives 0.
*Fix:* a line with this table, in the manner of TICK-021.

**N7. No line catches a due test that narrows `cycle_payments` to 32 bits.** TICK-017 forbids it in general terms.
With `cycle_payments` 4,294,967,296 and `minimum_due` 2,500 a narrowed comparison marks the account. Name the case.

**N8. Behaviour in the design without a line:**
- `run_constants` refuses "any parameter the rules refuse" (§5.1 table); RUN-146 covers the version only.
- `RunConstants::new` names the refused parameter `R` (§5.1); WIRE-124 asks only for a refusal.
- "There is no constant that names one rules version as the program's" (§5.1).
- A payment is in the next commit also when no TICK stands before it (§6). The engine guarantees it
  (`NC-CORE-STATE-003`), but this is the first slot write of `card.network`. `PAYMENT`, CHECKPOINT, kill, resume, TICK
  is worth a test; TICK-020 covers only the last step.

**N9. RUN-144 does not mention the reader.** A version 1 manifest edited to 2 is refused by step 4 of the start checks,
so the line is right. A reader who greps it alone will expect it to run.

**N10. Design §5.1 says two things about ranges.** "`assemble` checks no range", but `assemble` obtains its constants
from `run_constants`, which refuses "any parameter the rules refuse". See fork 3.

**N11. WIRE-125 cannot be shown on the pipeline as worded.** It wants equal `RUN_TAG` at both versions; RUN-003, RUN-005
and RUN-143 give two versions two tags. `PROOF-616` now leaves `WORLD.run_tag` out of the comparison, which settles it.

**N12. A premise of the dispatch:** a savepoint image does not record operator names or masks. `SavepointHeader` holds
sizes, `profile_id`, offsets, epoch and state root. Equal declarations matter for the construction check and
ownership verification, not for the image bytes.

## FORKS (both readings, no choice made)

| # | Line | Reading 1 | Reading 2 | Smallest input |
|---|---|---|---|---|
| 1 | OPS-039 / design §3.2 | on a direct call `card.network` applies §5.6 to every `PAYMENT` ("On a `PAYMENT` it does what ... §5.6 prescribes") | only to one that passes the application checks; otherwise it writes nothing | `R = 2`, zero LEDGER slot, direct call, amount 1, number 65,535: `payments_window` 1 and `payment_next` 0, or an unchanged slot. Same for amount −1 or an AUTH slot as `domain_id` |
| 2 | RUN-048, 049 / RUN-148 | `Absent` or `Invalid` | `CARD-E-MANIFEST` | `check_images`, version 3, no image file |
| 3 | RUN-019 / design §5.1 | `assemble` returns a pipeline for out-of-range parameters if the builder accepts them | it refuses with `CARD-E-MANIFEST`, through `run_constants` | hand-built version 1 `Manifest` with `issuers = 0` |
| 4 | RUN-011 / RUN-145 | `NC-E-PARTITION` (78) | `CARD-E-MANIFEST` (65) | `assemble` with partition `4` and version 3 |
| 5 | RUN-147 | the two manifests differ in one line | they differ in the version and the lines it brings | a version 1 stream directory and its version 2 counterpart (B1) |

None of the five is reachable through `card-year run`, except that fork 5 decides what the test of a real case looks like.

## Answers to the dispatch

**(a) Edited lines at `R = 1`.**

| Line | Effect at `R = 1` |
|---|---|
| OPS-006, 007 | §3.4 without "version 2" is the old list; code 5 fails check 3 as before |
| OPS-014 with OPS-040 | together the old universal line |
| OPS-030 | adds a width for a field that is not written |
| TICK-001 | §6.5 is wholly marked version 2 |
| TICK-010 | the old "non-reserved bytes" written out; I compared them with the layouts of 980cbd5: equal |
| TICK-015 | the same two bounds |
| RUN-004, 019, 036 | nothing for version 1; what changed is versions 2 and above |

The author's claim, line by line: OPS-001 to 005 name no version, so they hold at both. OPS-038 rejects code 5 whatever
else it holds. OPS-040 and 043 keep the slot, OPS-042 the verdict, also on direct calls. TICK-010 (writes) and TICK-019
(reads) together shut the version 2 bytes out of settlement. RUN-005 and 143 fix tag and version. Older lines whose words could have shifted: OPS-012, 035 and 036
("names no record kind") stay right through the preamble, which makes code 5 no kind at `R = 1`.

**(b) Rules to engine.**

| Rule | Engine line |
|---|---|
| WIRE-124 | RUN-036, 145, 146, 148 |
| WIRE-125 | OPS-044 for operators; for settlement it follows from TICK-001 |
| WIRE-127, 128, 130, 132 to 134 | OPS-006, 007, 039 |
| WIRE-129 | OPS-038 |
| WIRE-131 | OPS-046 |
| WIRE-126, 138 | OPS-030, 045, TICK-021 |
| WIRE-137 | OPS-040, 014, 043, TICK-010 |
| WIRE-139, 140 | TICK-001, 018 |
| WIRE-135, 136 | none; they belong to module `wire` |
| AUTH-049 to 051, 053 | OPS-039 |
| AUTH-052 | OPS-007, 013, 042 |
| AUTH-054 | OPS-041; `AUTH.status` lies in another slot, which an operator cannot reach |
| SETTLE-060 to 064, 066 to 068 | TICK-001, 020, 021; `payment_next` kept: TICK-018 |
| SETTLE-065 | OPS-014, 039, 043 |
| STMT-036 to 056 | TICK-001 |

- **Edge order:** all application checks share reason 11 and operator 0, so their order cannot be observed. The host's
  `domain_id >= slot_count` (reason 8) comes first, as in the rules.
- **Bytes at intake:** `32..40` is exactly the mask of `card.network`, unchanged. The issuer writes nothing for code 5.
- **Bytes of settlement:** TICK-018 agrees with the layouts of WIRE-104 and 105. Bytes `38..40` are rightly absent.
- **STMT-052 and TICK-012:** above `C` the rules skip the due test and the engine panics first. No stream gets there.

**(c) How `R` travels.** Line `rules_version`, `Manifest.rules_version: u32`, `run_constants`, `RunParams.rules_version: u32`,
`RunConstants::rules_version()`, then the constructors. `WorldParams::rules_version()` is a second source of the number;
RUN-143 names the manifest line, which decides. `start`:

| Manifest or image | Result |
|---|---|
| version 0 or 3, version 1 lines | parses (WORLD-280), then `CARD-E-MANIFEST`, 65 (RUN-036) |
| version 3, version 2 lines | reader refuses (WORLD-278): `CARD-E-MANIFEST`, 65 (RUN-035) |
| `01`, `x`, 4294967296 | reader refuses: `CARD-E-MANIFEST`, 65 (RUN-035) |
| image tagged under the other version | `CARD-E-IMAGE-FOREIGN`, 65 (RUN-054, 147) |
| image of the other version from before any TICK | `CARD-E-IMAGE-UNTAGGED`, 65 (RUN-055) |

**(d) Limits.** OPS-031 and TICK-013 (allocation), OPS-033 and TICK-015 (panics), OPS-013, 038, 042 (verdicts) name no
version or both, so they bind the new code. The due test's slot id exists because TICK-012 is checked before the first
write and a close needs `cycles_closed < C`. In partition `1,1,1` the network's stage and the handler share bytes
`32..38` from two threads for the first time; `NC-CORE-RT-027` drains every stage before the handler runs.

**(e) Arithmetic.** 43 × 99,999,999 = 4,299,999,957 > 4,294,967,296: right in OPS-045 and TICK-021. 65,535 × 99,999,999
< 2^43, so 48 bits cannot wrap on a reachable table. OPS-030 states the 48-bit wrap; TICK-016 the `i64` wrap of balance
and cycle sum. `account_slot + A` needs 33 bits; OPS-046 says "exact sum" and names both wrapping cases. The minimum
is at most 99,999,999 and fits `u32` (design §4.3).

## Where I looked hardest, and what I did not check
Hardest: `R = 1` equivalence, against lines and present code; the path of `R`; hand-built manifests; the byte lists.
Not checked: older RUN lines the delta does not touch, beyond conflicts with new ones; the world and proof deltas beyond
their mentions of rules version, manifest and run tag. I ran no cargo command, wrote no model and changed no file in the worktree.
