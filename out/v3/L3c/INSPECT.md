DO NOT MERGE

Inspection of `cc/v3-world` at `76515547` against `01bd6217`, 29 December 2026. The code is right wherever I tried it. What blocks is six markers without a test at version 3 and one false sentence in the README. Both are cheap to repair, and no source line has to change.

# Blocking

**1. Six lines marked `[x]` have a clause that no test defends at version 3.** Each names version 3 (or "2 or 3") in its text. The preface of `world-specs.md` asks that such a line hold at each version it names, and a test for each clause. I broke each clause at version 3 only; all five world test binaries (lib `world::`, `world-check`, `world-gen`, `world-mutate`, `world-params`) stayed green.

| Line | Clause broken at version 3 without a red test | Why |
|---|---|---|
| WORLD-364 | `manifest_for_edited` resets the two amounts to the defaults | The version 3 bases in `src/world/edited/tests.rs` have 3000/4100, which are the defaults. The `mutate` half is defended (by set `fees` in `tests/world-mutate.rs`) |
| WORLD-132 | a base of another generator version; of kind `mutated`/`edited`; whose stream has another length or SHA-256 (three plants) | `a_base_that_is_not_an_intact_well_formed_stream_of_this_program_is_refused_with_65` has a version 1 base only |
| WORLD-085 | a target of another generator version; of another kind; with another seed (three plants) | `generate_refuses_a_target_that_holds_anything_but_the_requested_stream…` uses `small()`, version 1. Payment settings and fee amounts are defended |
| WORLD-121 | the two legs of a request differ in payload; in timestamp (two plants) | version 1 manifest only. The amount is defended |
| WORLD-128 | clearings of one instant out of order | version 1 manifest only. The order of payments is defended |
| WORLD-225 | W14 passes over a record of no known kind | version 1 manifest only. W11, W13, W17, W18 are defended |

The last three plants also break WORLD-362 (same findings at 2 and 3) unseen: `check_bytes` repeats a test at version 3 only when its manifest is of version 2, and these tests use version 1.

Suggested repair:
- `findings` in `tests/world-check.rs` judges its stream under manifests of versions 2 and 3 too. One change covers 121, 128 and 225.
- The two refusal tests loop over a version 3 base.
- `at_version_3` in `src/world/mutate/fixture.rs` takes two amounts that are not the defaults.

By reading, the same clauses have no test at version 2 either. I did not plant that.

**2. `gym/card-year/README.md` line 179 is false.** "The late fee has its rules, as version 3, and its oracle; the pipeline, the generator and the commands do not follow it yet." The generator follows it at this head. The author reported the line as outside the lane. The merge would still put a false sentence on `cc/v3`, so change it in the same merge.

# The fork the author kept

Accepting complete version 3 manifests is what the lines ask for (WORLD-091, 279, 346, 358, 360). WORLD-368 refuses only manifests that lack lines. I found no document that claims the pipeline follows version 3; the README says it does not.

On my own set `fees` with the program of this head:

| Command | Exit | What it says |
|---|---|---|
| `check-stream` | 0 | well formed |
| `run` | 1 | all 460 payments dead-lettered with reason 11, no fee |
| `compare` | 1 | 649 slots differ at epoch 366 |
| `check` | 0 | "violations 0"; V19 to V25 are not in its list of what it evaluated |
| `report summary`, `report statements` | 0 | statements without payments or fees |

`check` and `report` are the danger: they judge a version 3 run by version 1 and say so only by leaving names out. It may stand on `cc/v3` until the pipeline lane merges, but must not reach `main`.

Closed after the pipeline lane when all of this holds:
1. `wire::classify`, `RecordKind::from_code`, `RecordKind::all`, `fields` and `reserved` know version 3. Today they test `== 2`.
2. `src/run/constants.rs` hands over the manifest's amounts instead of 0 (ENGINE-RUN-200), and `check_images` refuses an image made with other amounts (RUN-201).
3. `run` on `fees` exits 0 with 0 dead letters and charges 208 fees; `compare` exits 0.
4. `check` on `fees` lists V19 to V25 as evaluated and finds a planted wrong fee.
5. The `== 2` tests in `src/proof/digest.rs` and `report_cmd.rs` and the version line in `rundir.rs` include 3.
6. `Rules::version_of_kinds()` is removed or justified: it is a second statement of which kinds a version has.
7. README line 179 is rewritten once more.

# Other findings, by weight

- **WORLD-052 at version 3.** An oracle built with `RUN_TAG = 2` at version 3 is not noticed; the tag is asserted at version 1 only. The line names no version, so I do not count it as blocking.
- **WORLD-113 at version 3 hangs on random bytes.** Three plants on W3 were caught, two of them only by `arbitrary_bytes_under_a_version_2_manifest…`, which does not name the line.
- **History of the three corrected expectations.** `l3c-green1.log` (05:13:16) is older than the commit "failing tests" `18786f6e` (05:15:26), which already holds corrected expectations; its message does not say so. The table in `FOR-INSPECTOR.md` puts "four test corrections" in `38db6fe9`; that commit changes only the pin in `tests/world-gen/fees.rs`.
- **Test names that are no longer true**, since they also run at 3: `w17_and_w18_are_reported_at_version_2_only`, `a_data_record_of_category_5_is_counted_as_a_payment_at_version_2_and_as_other_elsewhere`, `w11_w13_w14_w17_and_w18_pass_over_a_record_of_no_known_kind_at_version_2`.

# What holds

- **Set `fees` and its floor.** An independent recount in Python from `ingress.bin`, by rules §6.4 to §6.6, agrees with the oracle's table on all 576 statements: **208 late fees**. First full 49, first capped 3, repeat full 100, repeat capped 54, six apart 4, seven apart 2, one cent short 37, met exactly 126, paid too late 48, accounts with fees in both years 32. Every number is the author's. The floor is met.
- **Pins.** Debug twice and release twice give one `ingress.bin` and one manifest: ingress `0782b094…c14e`, identity `46e13971…3ca5`, 7,301 records, as committed. `payments` and `slice` are also equal in all four runs; `slice` has its old pins.
- **Versions 1 and 2.** No pin line changed in `world-gen.rs`, `world-mutate.rs` or `world-params.rs`; the diff of the fixtures is empty. Only `src/world`, world tests, `world-specs.md` and `BREAKS.md` changed. The 21 renamed tests keep their version 2 assertions and add version 3; none is weaker.
- **B-104.** Rebuilt at `b5b6ad75` and run with the entry's own commands: `run`, `check`, `report`, `check-stream` exit 0, `check` with 0 violations; `compare` exits 1 at epoch 9, slot 49, as the entry says. At the head all of them exit 65 with `CARD-E-MANIFEST`, for the lines of version 1 and of version 2. The entry's sentences are true, and the tests that read `BREAKS.md` are green in the author's leg.
- **Manifest grammar.** Late fee lines directly after `payment_edge_permille`, `identity` last. Writer and reader share one list of fields, and the reader finally asks for the canonical text byte for byte. Each line removed, repeated and moved is tested at version 3, as is each inverted bit.
- **Corrected expectations.** All three follow texts that existed before (rules §6.6 for an amount of 0; WORLD-164 for code 6). No test was bent to the code.
- **Leg.** `leg-comparison.txt` recomputed from the log: 2,568 green, 69 red, 17 ignored; the 69 red are those of the base, by name.

# Plants

45 defects in my own clones, each at version 3 only, on 33 lines. **33 caught, 12 missed.**

- Missed: `085-generator`, `085-kind`, `085-seed`, `132-generator`, `132-kind`, `132-sha`, `121-payload`, `121-time`, `128-clearing`, `225-w14`, `364-edited-default`, `052-tag`.
- Caught, on lines 085 (fees), 088, 109, 113 (three), 121 (amount), 150, 191 (two), 194, 199, 223, 225 (W13), 235, 264, 269, 270, 272, 277, 287, 312, 325, 341, 342, 343, 346, 349, 354, 358, 359, 361, 364 (`mutate`).

Markers: all 98 changed ones are named by at least one test; I read the tests of more than 40 and planted on 33. Seven of the 33 have an undefended clause, six of them blocking.

# What I ran

Under the machine lock, no suspend in the period: the five world binaries unplanted (all green: lib 813, check 82, gen 36, mutate 10, params 115) and once per plant where the plant can reach them; the sets twice per build profile; B-104 at both commits; the commands on `fees`. Plants, scripts and logs are in `/tmp/claude-1000/s/932045526554/scratchpad/insp-l3c-f9Nh` (`plants.py`, `plants2.py`, `batch.out`, `plants.out`, `plants2.out`, `b104.log`).

# What I did not verify

- The whole card-year leg: I checked the author's log, I did not run it. A missed plant could in principle be caught by a test outside the world targets.
- The 65 changed lines without a plant: read or mapped to a test only. Further gaps of the same kind are possible.
- The clauses of finding 1 at version 2.
- Set `year`, and any platform other than this machine.
