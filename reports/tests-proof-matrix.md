# Inspection of the failing tests: lane `proof-matrix`

## Counts
- Requirement lines in scope: 45 (Matrix 9, Determinism 12, Fixtures 24). With no test: 0. Only ignored tests: 11 (PROOF-254 to 264). PROOF-531 and 532, outside the lane's groups, are cited too, by ignored tests only.
- Test functions: 57 (42 in `tests/proof-matrix.rs`, 15 in `src/proof/scan.rs`).
- Run: 41 fail, all on `todo!()`; 0 pass; 16 ignored, each naming sibling lanes or the missing goldens; 0 compile errors.
- **BLOCKING 1. NON-BLOCKING 12 (fix N1 to N4 before implementing). Forks 3.**

Method for the scan: I wrote throwaway implementations in my scratch directory, compiled them with the lane's 15 tests, and ran them over this worktree and, read-only, over the sibling worktrees. The 15 tests are satisfiable together. "Verified" below means that an implementation with that defect passed all 15 here.

## BLOCKING

**B1. `#[path]` modules: the completeness check will reject valid code of five lanes (PROOF-479).**
The stub's contract for `unread` is "every file a `mod` declaration of a file read names", for all files read. No test holds a `#[path]` attribute, and no file in this worktree has one, so an implementation that resolves names by the default rule passes all 15 tests here (verified). Run over the siblings, that same implementation fails:

| Worktree | Declaration it cannot resolve |
|---|---|
| ops | `tests/ops.rs`: `#[path = "ops/edge.rs"] mod edge;` and 7 more |
| proof-core | `tests/proof-core.rs`: 6 of the same form |
| run-assemble | `src/run/assemble.rs`: `#[path = "assemble_tests.rs"] mod tests;`, also `constants.rs`, `images.rs` |
| world-gen | `src/world/generate.rs`, `model.rs`, `gen_tests.rs`, `model_tests.rs`; `tests/world-gen.rs`: `"../src/world/gen_expected.rs"` |
| oracle-intake | `oracle/src/state_tests.rs`: `#[path = "../tests/support/mod.rs"] mod support;` |

- Failing there: `no_source_file_of_either_package_holds_anything_the_house_rules_forbid` and `the_scan_reads_the_sources_and_the_tests_of_both_packages`.
- Ignoring such declarations is no way out: over run-assemble and world-gen, `a_source_file_that_was_not_read_fails_the_scan_by_name` then fails, because it removes `src/run/assemble_tests.rs` and expects it to be named (verified).
- An implementation that resolves the path, `..` included, against the declaring file's directory passes all 15 over ops, oracle-intake, run-assemble and world-gen.
- Smallest fix, one test on hand-made files: (a) `src/run/x.rs` with `#[path = "x_tests.rs"]\nmod tests;`; (b) `oracle/src/s.rs` with `#[path = "../tests/support/mod.rs"]\nmod support;`; (c) `tests/a.rs` with a plain `mod support;` and `tests/support/mod.rs`. For each, `unread` is empty when the target is present and names it when absent. Add a line that only mentions a module in a string: `oracle/tests/intake.rs` of oracle-intake holds `"mod a;"` in an array.

## NON-BLOCKING: the scan

**N1. A float after a range is let through (PROOF-242).** `every_form_of_a_floating_point_literal_is_found` always puts the literal after `= ` or `(`. The easy way to pass the tuple cases (`t.0.1`) is "a number after a dot is a field". That passes all 15 and misses `0..1.5`, `..2.5` and the second literal of `1.0..2.0` (verified). Fix: add those three, expecting `1.5`, `2.5`, and both `1.0` and `2.0`.

**N2. Raw strings without `#`, and byte raw strings, hide the code after them (PROOF-242, 245).** Only `r#"…"#` is tested. An implementation that knows only that form reports nothing for (verified):
- `let a = r"C:\"; unsafe { g() }` and `let a = r"\"; let b = 1.5; let c = "";`
- `let a = br#"x " y"#; let b = 1.5; let c = "";`
- `let a = br#"a"b"#; let u = "//"; unsafe { g() }`

Fix: add these, and the same for `cr#"…"#`.

**N3. An escaped quote as a character is not tested (PROOF-242, 245).** `['\'', '"', 'x']; unsafe { g() }` gives nothing in a scanner that ends the literal at the escaped quote (verified). Fix: add it, with `'\\'` and `b'"'`.

**N4. `read_sources` is not shown to be recursive below `tests/` (PROOF-242).** A reader that does not enter subdirectories of `tests` passes all 15 here (verified). ops, proof-core and oracle-intake keep test code there. `a_source_file_that_was_not_read_fails_the_scan_by_name` leaves `tests/` and every oracle file but `lib.rs` out of `covered`. After the merges a correct B1 check would expose this reader; before that, nothing does. Fix: a test over a scratch directory with `src/a/b/c.rs`, `tests/x/y.rs`, `oracle/tests/s/mod.rs`, `build.rs`, `target/z.rs` and `notes.txt`, comparing the exact list of paths.

**N5. A backslash at a line's end inside a string shifts later line numbers.** A scanner that skips two characters after `\` without counting the LF reports `"x\⏎y";⏎let b = 1.5;` at line 2 instead of 3 (verified). The lanes' files already hold strings continued like this. Fix: add the case next to the multi-line string.

**N6. The exemption of `measure` is not tested through `check` (PROOF-243).** The probe is (`unsafe_code_is_accepted_in_the_probe…`); `measure` is tested with `scan` and `exemption` only, and `measure.rs` uses no clock yet. A `check` that forgot it would first fail when lane proof-evidence merges. Fix: `check(PLANTED, &package_with("src/proof/measure.rs", "use std::time::SystemTime;"))` is `Ok`.

**N7. Other text worth one line each.** Both my careful and my careless scanner got these right, except as noted, but no test pins them:
- Must be found: `unsafe{`, `unsafe` before a line break, `#[unsafe(no_mangle)]`, `1e_5`, a find after `// don't "`, after `// a /* b`, and after `"src/*.rs"`.
- Must not be found: `x1.0` (field of a variable whose name ends in a digit), `a.0..1`, `r#unsafe` (a raw identifier; the careless scanner reports it).

**What the requirement itself lets through**, whatever the implementation. This is for the coordinator, not a test fault:
- `Duration::as_secs_f64()` gives a float without the identifier `f64`.
- `metadata().modified()` gives a `SystemTime` without naming it.
- `hash_map::DefaultHasher` is not on the list.
- `include!` of a file not ending in `.rs` is not read.

A search of the lane worktrees found no use of the first three. The only `include!` found is text inside a test in oracle-intake.

**Already covered or impossible:** an identifier cannot be split across lines in Rust. `use … as` and macro bodies still spell the name, and whole-identifier matching finds it. Nested block comments, `1e3`, `1_000.25`, `r#f32`, ranges of integers, tuple fields, methods on integers, and longer identifiers (`Instants`, `MyHashMap`, `my_f64`) are tested.

## NON-BLOCKING: matrix, goldens, fixtures

**N8. Nothing shows that a cell runs with its own topology (PROOF-165, 166, 168, 173).** `the_matrix_passes_at_the_fast_scale…` counts 60 equal comparisons. A `matrix()` that runs the default topology 20 times per stream, or starts every process with the partition `3`, passes everything, since all outputs should be equal anyway. Fix: put the loop behind a function that takes the runner as a closure, and assert with a recording stub that the topologies received equal `cells(scale)` and `process_partitions()`.

**N9. `write_golden` itself has no test (PROOF-267, 481).** Only `write_agreed` is tested, with candidates made by hand. A `write_golden` that always sets `disagreement: None`, or runs one cell, passes and would commit unchecked goldens. Fix: separate the function that builds the candidates from the one that writes, and test it (ignored for now) for the number of cells and for a planted oracle disagreement.

**N10. `one_cell_or_the_oracle_in_disagreement…` changes only `export`.** Comparing exports alone passes. Fix: loop over all five fields, `ingress` included.

**N11. PROOF-167 through the suite.** `wrong_cell_count` is tested well, but a `matrix()` that passes it the expected number instead of the number run also passes. The stub of N8 covers this. In the unit test, `contains("0")` is always true for the case `wrong = 0`, because the text also holds 20 or 60.

**N12. Small points.**
- `golden_and_hostile_give_the_committed_goldens` takes the ingress hash from the manifest, not from the bytes read. PROOF-266 speaks of the generated ingress; hash `ingress.bin`.
- The comment on `slice()` says "written out", but `limit_bands`, `activity_classes`, `hour_weights` and `categories` are shortened. Harmless: the ignored test compares with `WorldParams::slice()`. Correct the comment.
- `a_name_that_is_no_fixture_has_none` cites PROOF-247, which does not say this.
- `two_processes_that_committed_nothing_prove_nothing` and the empty kill lists go beyond PROOF-239 and 478; they fit design §14.

## Forks
The five accepted readings were taken as given; the tests follow them.
1. **PROOF-267, "every cell".** The 20 cells of `fast` or the 60 of the full matrix? `write_golden(out)` takes no scale, and no test or comment says which.
2. **PROOF-165, "one ring capacity for the partition `3`".** The test calls `ring_capacity.unwrap()`, and the fast-matrix test needs the value to be 1,024. Second reading: the default (`None`), or any one value.
3. **PROOF-242, `unsafe` and floats in macro input and attributes.** `#[unsafe(no_mangle)]` is an `unsafe` token but no `unsafe` block. Does it count as "`unsafe` code" (PROOF-245)? The doc comment ("count as tokens") says yes; no test does.

## Recomputed and found right
- Dates: 2028-01-01 = day 21,184; 01-08 = 21,191; 01-31 = 21,214; `dense` ends on 21,186 (3 days, inclusive). Seed = ASCII `CARDYEAR`. The scalar values of `slice()` against world-design §2.1 and §2.2.
- `slot_count = 1 + A(2 + C + N)`: golden 6,217, short 1,609, dense 26,201; golden and short are above 1,024 and leave 9 modulo 64 (PROOF-254 will hold).
- Cells: 2·3 + 3·3·3·2 = 60; 4 + 16 = 20, of which 18 differ. Engine defaults are 4,096 and 1,024 (`pipeline/mod.rs`).
- 33 mutation kinds, in the order of world-design §8.3. Counts 2, 1, 3 and 200, seed 1, base streams, and the streams per scale for `matrix` and `determinism`.
- PROOF-239: a different mark must fail. The test says so, and `same_epoch_state`, which ignores the mark, would be the wrong helper.
- `PLANTED`: ten lines, the finds at lines 1 to 10 in order.

## Independence and house rules
Scratch lies under `CARGO_TARGET_TMPDIR`, one directory per test. No order, clock or network dependence. The scan tests read the package's own sources, as they must. No forbidden identifier, float, real name or performance figure outside `scan.rs`. All cited ids exist.

## Where I looked hardest, and what I did not check
- Hardest: the 15 scan tests. My careful scanner finds no forbidden identifier, float or `unsafe` in any of the 16 worktrees as they stood tonight. In proof-core the completeness check also stopped at `tests/proof-core/inputs.rs`, which that lane had declared but not yet written.
- The siblings were being edited while I ran. One failure over run-start was gone on the next run.
- Not checked: whether the fixtures reach the coverage floor or `short` has its first statement in epoch 6 (needs the generator); the 16 ignored tests beyond reading them; the pinned digests of the world leaf.
