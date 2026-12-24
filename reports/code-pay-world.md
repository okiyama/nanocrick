Lines in scope 102: as written 100 / differs 0 / not found 0 / not judged 2 (307, 308). BLOCKING 0, NON-BLOCKING 4, FORK 1. Shown 3 (N1, N2, F1), by reading 2 (N3, N4), suspected 0.

Part `pay-world`, commit `adcf4b2`. Copy: `~/projects/card-year-run/scratch/code-pay-world` (targets deleted). My tests, all in its
`gym/card-year/tests/`: `inspect-v1-diff.rs`, `inspect-v1-sets.rs`, `inspect-pay.rs`, `inspect-pay2.rs`. Debug builds only; no release build.
"In scope" = the dispatch's list, 238 to 313, and 085, 088, 113, 128, 223, 225, 320, which the wave also changed.

## Findings

**N1, NON-BLOCKING, shown. A dead pin that looks alive.** `tests/world-gen.rs:662-700` (WORLD-248): `MUTATED_PAYMENTS_STREAM` is empty and
its test is `#[ignore = "needs lane world-mutate; then enter its digest"]`. Run with `--ignored` it panics: "a digest is held for the current
GENERATOR_VERSION". The line itself IS held, by `tests/world-mutate.rs:88` (digest `1d2d9f15…`) and its test, which passes.
Fix: delete the table and the ignored test in `world-gen.rs`.

**N2, NON-BLOCKING, shown. A line break in a public `String` can give a text the reader accepts as another manifest.** `manifest.rs`
`to_bytes` writes `MutationRequest::kinds[].0`, `Applied::kind` and the `edit` label as they stand. What the reader makes of it (`inspect-pay.rs`, `forged_lines`):
- label `"x\npayments = 1"`: refused, 65, "follows its last line". Nothing can follow `edit`, so no label can forge anything.
- kind `"drop_leg:1\npayments = 1\nmutation = swap_legs"`: refused, 65.
- kind `"drop_leg:1\nmutation = swap_legs"` with two fitting `applied` entries: ACCEPTED. The parsed value is the honest manifest with two kinds and
  differs from the struct that was written, so two unequal `Manifest` values have one text and one identity.
No command reaches this: `mutate` takes names from `canonical()`, `manifest_for_edited` checks the label. Only code that builds a `Manifest` by
hand can. Smallest fix: one sentence in design §6.1 or §11 that `to_bytes` is canonical only for values from `parse`, `generate`, `mutate` and `manifest_for_edited`.

**N3, NON-BLOCKING, by reading. Design §7.2 is behind the checker.** Its list of what `check` verifies in the manifest omits `payments` (W16 does
compare it at version 2, `check.rs` `derived_lines_follow`), and its list of what `check` does not verify omits `payments_beyond_range`, which nothing
compares. Fix: name both there.

**N4, NON-BLOCKING, by reading. Four wave lines have no `@spec` in the sources, only in tests:** 255 (belongs at `generate_with_files`), 275 and
277 (at `write`/`play`), 287 (at `request.rs` `mutation_kinds`). Lines about pins, sets and invariance (245 to 248, 307 to 311) are rightly test-only.

**F1, FORK, shown. WORLD-303, "for every value of type `Manifest` that the public interface can build".** Reading A: the version decides which lines
the writer emits. Reading B, literal: no version 1 text ever contains a line `payments`. The code takes A: with the label of N2 a version 1 text
does contain the line `payments = 1`. The reader refuses that text. The authors choose; A needs a few words in the line.

## What I tried, by the order of the dispatch

1. **Version 1 draws and bytes: no change found.**
   - Reading: `population.rs` and `purchases.rs` (concerns 1 to 7) are not touched by the wave. `clearing_ms` (8) is unchanged. `Concern::Payer` and
     `Concern::Payment` occur only in `generate/payments.rs`, which is reached only through `Rules::V2`. In the mutation tool (9) the first draw and the
     order of the draws are unchanged for kinds 1 to 33; `unknown_kind` still offers 0, 5, 65,535 at version 1. The closure-to-struct change keeps
     model push, dead-letter check, file push, count, in that order; the heap order cannot differ, because time and place are unique.
   - Shown, `inspect-v1-diff.rs`, the same file run at `1216ab9` and at `adcf4b2`: 120 random version 1 parameter sets, each with up to four
     random mutation requests over the 33 kinds, a `check` of every stream and a `manifest_for_edited` of every mutated one. The outputs (SHA-256 of
     every manifest and stream, findings, refusal texts; 720 lines) are byte-equal (`cmp`).
   - Shown, `inspect-v1-sets.rs`, likewise at both commits: the manifests, `ingress_sha256` included, of `golden`, `short`, `dense`, `hostile`,
     `hostile-short`, `dense-hostile` and the 33 `hostile-<kind>` are byte-equal (39 of 39).
   - **What the pins would not see.** The dispatch says `short` and `dense` are pinned in `proof-matrix.rs`. Only `golden` and `hostile` have
     committed goldens there. `short` and `hostile-short` equal the reference stream and its mutation, which `world-gen.rs` pins. `dense`,
     `dense-hostile` and the 33 `hostile-<kind>` are pinned nowhere; today they are unchanged, by the run above.
2. **Payer behaviours: as written.** `inspect-pay2.rs`, `retold_from_the_lines`: I wrote the world's payments a second time from lines 251 to 272, with
   128-bit sums, over a model whose statements are extreme (balances `i64::MIN`, -1, 0, 1, 2, 99,999,998 to 100,000,000, `i64::MAX`; minimum up
   to `u32::MAX`; due 22 to 31 days). 14 worlds with random settings: 3,339 payments written and 827 beyond the range, equal in time,
   account, number, amount and order, with equal counts. Debug build, so an overflow would have panicked; the sources use wrapping or
   saturating forms here, so a release build has no other path.
   Unbelievable statements (`unbelievable`): none, closing day off by one, due after 21 and after 32 days, minimum 0 on a balance above 0; for the first and
   last account, first and last closing day, and at the last TICK of the range: 21 calls, each exit 70, no file or directory left.
3. **Place in the stream: as written.** The same test compares `sequence_id` (1, 2, 3 …), `payment_number`, slots and the zero payload bytes. Only
   one payment in it was overtaken by one for a later statement; the repository's 128-account variant (WORLD-310) holds more and passes.
   Two worlds of 400 days, at 2000-01-01 and up to 2099-12-31, with extreme settings: 670 payments, no broken property.
4. **Manifest: as written.** A version 2 text with any one of its 56 lines dropped, doubled or exchanged with its neighbour is refused (0 accepted).
   Version 1 text renamed to 2, version 2 text renamed to 1 or 3: 65. Version 1 text renamed to 3 or 0: accepted, and the number is returned (280).
5. **Checker: as written.** `single_breaks`, on a generated stream with a manifest recomputed for each edit: payment number + 1 at 27 payments
   gives W17 at that record (W15 was allowed beside it, for split partners); a foreign LEDGER slot at 27 payments gives exactly W11 at that record; another
   cycle day in an opening (40 accounts, 4 days each) gives exactly W18 at the first payment before that day's TICK in the 9 cases that have one, and
   nothing in the other 151.
6. **Kinds 34 to 45: as written**, edits and CRC by reading. `breaks`: 10 random worlds, each kind with counts 1, 2 and 5: 246 mutated streams, every
   property of the "Breaks" column reported each time; 114 requests refused with 64 for want of targets. All 45 kinds together, 25 seeds: no
   panic, every manifest parses back to itself. `mutate` and `manifest_for_edited` open `ingress.bin` once and take everything from those bytes (320).
7. **Cost: nothing quadratic in accounts or days.** The new work is one pass over the accounts per midnight and one `last_statement` per account and
   cycle, which reads two slots. Rules of `year`, debug build, other tests running beside it: 91 days with 20, 40, 80 accounts: 9.0, 18.0, 30.6 s;
   20 accounts with 91, 183, 366 days: 9.0, 15.0, 28.8 s. Linear or below.

The repository's own tests of the part pass in my copy: `--lib world::` 206; `world-params`, `world-check`, `world-gen`, `world-mutate` 199, 5 ignored.

## Not checked
- WORLD-307 and 308 (scale `release`, they generate the whole `year`): I read the tests and did not run them. No whole `year` was generated.
- The oracle, by instruction. File sync and rename order: the wave did not change it, and I only read it.
- Release against debug by a run: by reading only.
- House rules: read for, none broken in the sources of the part; I did not run the scan.
