# Inspection: EARS specs of leaf `world` (NC-GYM-CARD-WORLD)

Read 2026-12-23, 22:26 to 22:30 local. `world-specs.md` md5 42e3d1c4…, `world-design.md` md5 6e664e31… (both unchanged throughout).
`rules/rules-specs.md` did not exist; `rules/rules-design.md` was used alone. `proof/*` changed while I read; findings cite its state of 22:29.

## Counts
- Spec lines 197, ids 001 to 197, unique, all `[ ]`, all in the house form.
- BLOCKING 7. NON-BLOCKING 18. FORKS 8 (F1 to F3 belong to B1, B2, B4).
- Spec lines without a basis in the design: 0.

**Main positive result.** I wrote a throwaway generator from the documents alone (`~/projects/card-year-run/scratch/world-ears/gen.py`, Python, with the credit decision reduced to what a well-formed stream needs). Its first run gave for `slice` the design's own figures: 81,955 records, 30,131 requests, 20,734 / 9,397 expected approved / declined, 19,915 clearings, 819 beyond the range, and `ingress_sha256 = d55d6368…97b2`, equal to the example in §6.1. Draws, keys, sampler use, division, tie order, numbering and record bytes of `generate` therefore have one reading for the default world. The forks below are all in `mutate`, `check` and the interfaces.

## BLOCKING

**B1. 140, §8.2, §8.3: which messages an edit "names" is not decidable for several kinds.**
Quoted: "has moved, copied, changed or named a message … that the target's own edit would move, copy, change or name".
Kinds 18 (`request_number_beyond_log`) and 19 (`request_number_foreign`) write the approval slot of another request, which may exist in the base. That is "naming" it, but which request is known only after draws made *after* the target draw, while eligibility must be known before it (139). Kinds 2 (copy of a clearing) and 32 (changed clearing) keep a payload that names a request, and the table does not say whether that request is touched. Kinds 17 and 21 say "Touches both"; 5 too; 2, 18, 19, 20 and 32 say nothing. `E` differs between readings, so every later target of a multi-kind request can differ (fixtures `hostile`, `hostile-short`).
Fix: a "Touches" entry for all 33 kinds, as the only definition, and a spec line that cites it. (See F1.)

**B2. 142, §8.2 "Places": "at one place" is undefined.**
Records placed "directly after the TICK" (kinds 2, 6, 20, 29) and a clearing placed "directly before the request it names" (kind 21) can share one gap. By gap and table order, 21 comes before 29; by anchor, 29 comes before 21. The bytes differ. It is also unstated whether a *moved* record (6, 7, 21) counts as "inserted".
Fix: define a place as the gap between two base records, and say that moved records count. (See F2.)

**B3. 053, 054, 055: untestable as designed.**
Quoted: "If the reference model dead-letters a record while `world::generate` runs, then … exit code 70".
No accepted parameter set makes a correct generator and a correct oracle do this. The design gives no way to pass another model, and the oracle is a concrete type (`proof-design.md` §9.1). The same missing seam means 056, 057, 063, 101 to 103 and 106 cannot be tested before the oracle is finished.
Fix: name an internal entry point that takes the model as a trait or closure (record in; egress and dead-letter out), with `generate` passing the oracle.

**B4. 111, 113, 114: `check` has no rule for a record's kind.**
Property W1 compares "its number of records … of any kind" with the manifest, and `check` must accept mutated and edited streams (108). The only classification from bytes is 191, scoped to `manifest_for_edited`. 149 counts a mutated record under its *base* kind, which `check` cannot see. "Data record" and "control record" are likewise undefined for status `0x02`, `0xEE` or an unknown status.
Fix: one line: `check` classifies as 191 does, and a data record is any record whose `status_flag` is not `0xFC`, `0xFE` or `0xFF`. (See F3.)

**B5. No Rust interface is stated for anything siblings call.**
The specs name four functions but no signatures, no error type, no manifest type, no reader function, no field types. `engine-design.md` §5.1 has `assemble` and `check_images` take "a parsed manifest" and hash its bytes; `proof` calls all four functions, needs `base_kind` and the counts, and hashes "the manifest's parameter lines" (PROOF-004). "Fail with exit code 64" is not a result a library function can return without a named error carrying the code. Three teams would invent three types.
Fix: a code block in `world-design.md`, like that of `proof-design.md` §9.1: `WorldParams`, `Manifest` (parse, write, parameter lines, identity), `WorldError` with its exit code, `Property`, `Mutation`, and the functions.

**B6. World and proof disagree on what the expectation counts are for.**
World §6.3: "no harness takes them as the expected result of a run"; §1: "never used as the expected result of a run". Proof §2.2 and PROOF-050: `run` passes "its `requests_expected_approved` as egress records", and a mismatch fails the run.
The implementations would join, but one document is wrong, and a reviewer who holds to world §6.3 would remove the check.
Fix: either world admits this one use, or proof takes the number from elsewhere. No spec line here covers the statement.

**B7. 078, §8.1: a missing target directory of `mutate`.**
078 creates the directory for `generate` only. §8.1 says `mutate` writes "in the order and with the durability of §5.4", without saying that it creates a directory. One implementation succeeds, the other exits 74 (082). `manifest_for_edited` is not affected.
Fix: extend 078 to `world::mutate`. Likewise 083: say whether `mutate` replaces an `ingress.bin` left without a manifest.

## NON-BLOCKING

Coverage: design without a spec line
- N1. §6.1, the known answer: "The manifest of the default world, for generator version 1 and rules version 1". No line requires `generate(slice)` to reproduce it, and no line fixes `GENERATOR_VERSION = 1` or `format = 1`. 091 takes only "the names and … the order" from the example. This is the best test the leaf has. Add: for `slice`, the manifest shall equal the example of §6.1 byte for byte.
- N2. §3.4: "raised whenever the same parameters produce different bytes" has no line; 023 covers only the committed digest. The parameters of the "small reference stream" are not named.
- N3. §3.2: "One account at a time" and "they share the first three relations" (request numbers) have no line. 019 to 021 cover time, merchant and amount only.
- N4. §8.3: "Each reason of §3.3 there has a kind that reaches it whatever the draws" has no line. PROOF depends on it for `hostile` and `hostile-short`.
- N5. §9: "never holds the whole stream", and §3.3: "generates on one thread", have no line. Add them or mark them as design notes.
- N6. §2.3: does the refusal of `slot_count` name a parameter? 005 covers only a parameter "outside its accepted values"; 007 names no message.

Wording and scope
- N7. 082 covers failures "while … writes its output". A failed *read* (base stream missing or unreadable for `mutate`, the edited file for `manifest_for_edited`, `ingress.bin` unreadable in 087) has no exit code. The engine leaf uses 66 for missing input.
- N8. 147, 187: the value of `base_ingress_sha256` is never stated. For an edit of a mutated base, that manifest holds both `ingress_sha256` and its own `base_ingress_sha256`. Say "the base manifest's `ingress_sha256`".
- N9. 097: the reader refuses only what does not round-trip. State whether it also refuses `format = 2`, an unknown `kind` or `base_kind`, and parameters out of range. 108 implies `check` meets a parsed manifest with `settlement_period_s = 0` or `accounts = 0`; an explicit line would make sure that is tested.
- N10. 157, 158: "the last authorization requests of the windows" reads as several per window. Use the design's "for each window that has a request, its last request".
- N11. 212: "with that TICK's timestamp" should say the TICK's timestamp *in the base*, since `corrupt_tick` may already have been applied to that TICK (141 keeps it usable as a place).
- N12. 060, 061: the key of the `CLEARING` stream (account, key day, candidate) is only in the table. 061 also uses the timestamp day, so a reader of the line alone may key by it. Add "keyed by the request's key day". 017 does settle it.
- N13. 088 and 089 compare parameters and versions only. A manifest whose counts or `slot_count` are wrong but whose stream hash matches is accepted. If intended, say so.
- N14. Compound lines a test could half pass: 050, 113, 114, 119, 121, 123, 127, 129, 147, 191. Each needs one test case per clause.

Testability
- N15. 079 to 081: the order of write, sync, rename and directory sync is not observable through the functions. Name a file seam, or accept a traced system-call test. 082 can be tested for some operations only (for example a read-only directory).
- N16. 107 ("without calling the generator or the reference model") and 022 can be tested only by scanning source. 022 says so; 107 should name the check, such as no import of the oracle in the checker's file.
- N17. 151 must hold for every combination of kinds. By reasoning over the table I found each "Breaks" entry sound for a kind alone (see below). For combinations the test can only sample.

Siblings
- N18. Repeating a request: `generate` on its own finished directory succeeds (088), `mutate` on its own finished directory exits 64 (131). `card-year generate --fixture hostile` run twice will therefore fail the second time unless proof handles it. PROOF-003 does not say.

## FORKS (no choice made)

- **F1 (B1).** Kind 18 or 19 lands on an existing request `r`. (a) `r` is touched: no later kind may choose it. (b) `r` is not touched. Input: `request_number_beyond_log:1, wrong_issuer:1` on a stream where request `n + 16 + v` of the account exists: `E` for `wrong_issuer` differs by one, and so usually does the target. The same split for `clearing_above_approval:1, wrong_issuer:1`: is the request named by the changed clearing touched?
- **F2 (B2).** Input: `early_clearing` whose request is the first record after a TICK at 01:00, with `checkpoint_repeated` of the preceding midnight CHECKPOINT. (a) TICK, clearing, CHECKPOINT copy, request. (b) TICK, CHECKPOINT copy, clearing, request.
- **F3 (B4).** Input: a mutated stream with `unknown_kind:1`. (a) `check` counts by `category_code` and reports W1 as well as W3. (b) `check` counts such a record as unclassifiable and reports only W3.
- **F4.** 110, "the first record that breaks it". For W9, the first leg of the bad run, or the leg that spoils it; for W5 with a missing TICK, the next TICK, or the first data record past the boundary; for W7 with no END_OF_STREAM, the last record, or no position. Input: `drop_leg` of an `AUTH_RECORD`: the lone `AUTH_DECIDE`, or the record after it.
- **F5.** 122, "an account's authorization requests": the account taken from `account_slot`, from `approval_slot`, or from `domain_id` of the `AUTH_DECIDE` leg. Input: `request_number_foreign:1`: whether W10 is reported beside W11, and at which account's request.
- **F6.** 117, "the TICK of a settlement boundary" when TICKs are damaged: the k-th TICK in file order, or the TICK stamped with the boundary. Input: `corrupt_tick` that flips a timestamp bit: W5 names the TICK alone, or also data records around it.
- **F7.** Order of refusals in `generate`: invalid parameters (64) against an unreadable manifest in the directory (084, 65) when both apply. §2.3 says parameters are validated "before it creates or changes any file", not before it reads one. Input: `accounts = 0` with a garbage `ingress.manifest`. The same in `mutate`: unknown kind (64) together with a base that does not match its manifest (65).
- **F8.** 097 with `format = 2` in an otherwise canonical file: (a) it round-trips and is accepted; (b) it is refused, because §6.1 says "`format` is 1".

## Checked and found right
- **Byte reproducibility of `generate`**: see the main result. Also run without a refusal: `golden` (busiest account 162 of `N` 256), `short` (58 of 64), `dense` (63 of 128) and `year` (1,586 of 2,048). `N` suffices in each. For these there is no published digest to compare with.
- `slot_count`, TICK, CHECKPOINT, record and byte counts of the example agree with §9 and with rules §2.4. Day 21,184 is right.
- Record kinds, addressing, payload fields, zero columns, bounds, `OPEN_NS`, `END_NS`, status and layout values agree with rules §2 to §3. Openings at `start − P` are inside the accepted range for every accepted `P`.
- World §7 implies every property of rules §9, except that a cleared request was approved, which world §7 says openly.
- Oracle interface: what the generator needs (`Model::new`, `push`, `egress`, `dead_letter`, `run_tag = 1`) exists in proof §9.1.
- Lines 152 to 184 against the 33 table rows: same targets, draws, offers and order. The list of single-record kinds in 148 matches the table. Bit 352 is `CRC_PRESENT`.
- The "Breaks" column, by reasoning for each kind applied alone: always broken as claimed.
- Exit codes 64, 65, 70 and 74 agree with engine §5.6. Directory rules (083 to 089) agree with proof §2 as of 22:29.
- No measured performance number and no real bank, network or brand in the specs.

## Build order
- Needs the finished oracle: 023 (committed digest), 056, 057, 063, 101 to 103, 106 on full streams, and N1. With the seam of B3 all but 023 and N1 can start with a stub that approves everything.
- Needs `wire` (rules leaf codecs, id plan, CRC): almost every line. It has to land first.
- `check`, `mutate`, the manifest and `manifest_for_edited` need only a well-formed stream, so a stub model is enough.

## Looked hardest at / not checked
- Hardest: §3.1, §4, §5.1 against 013 to 075 (by running them), and §8.2 to §8.3 against 136 to 185 (by reading).
- Not checked: `mutate` and `check` were not implemented, so the claims about them rest on reading. The oracle's settlement was not modelled; the script uses the shortcut that a well-formed stream allows. Whether each fixture has enough eligible targets for `hostile` was not computed. `rules-specs.md` could not be compared. Later edits to `proof/` and `engine/` were not followed.
