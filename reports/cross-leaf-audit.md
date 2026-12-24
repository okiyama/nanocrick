# Cross-leaf audit of the card year's requirement lines

**When the files were read** (`date`, 23 December, CST). All eight leaf files were byte-compared with the copy the quotes below come from at 22:54:58,
and none had changed since that copy was made (22:50:49).

| File | File time | Last read |
|---|---|---|
| `card-year-design.md` | 22:25:34 | in full before 22:50; unchanged at 22:53:49 |
| `rules/rules-specs.md` | 22:46:13 | in full before 22:50; quoted lines 22:52 to 22:53 |
| `engine/engine-specs.md` | 22:40:02 | in full before 22:50; quoted lines 22:52 |
| `engine/engine-design.md` | 22:39:52 | in full before 22:50; §5.1 to §5.5 again 22:53 |
| `world/world-specs.md` | 22:39:35 | in full before 22:50; quoted lines 22:52 |
| `world/world-design.md` | 22:39:47 | §1 to §8, §11 in part; §2.1, §8.4, §11 again 22:53 |
| `proof/proof-specs.md` | 22:50:20 | this state in full, in parts, 22:50 to 22:54 |
| `proof/proof-design.md` | 22:50:42 | §1 to §16 in an earlier state; §2, §5.1, §5.2, §8 to §10 of this state 22:51 to 22:53 |

If the proof leaf changed after 22:54:58, re-check G1 to G4 and F2 to F8 against it. Ids are written without the prefix `NC-GYM-CARD-`.

## Counts

1,229 requirement lines (rules 291, engine 181, world 234, proof 523).
**1 contradiction, 6 gaps, 9 forks.** No requirement line cites a full-form id that does not exist.

## CONTRADICTIONS

### C1. Dates the rules accept and the manifest reader refuses

- RULES-WIRE-008: "When `A >= 1`, `START_DAY` is in `1 ..= 60,000`, `DAYS` in `1 ..= 3,660` [...] the card year shall accept the run parameters."
- WORLD-216: "If a manifest has a parameter outside the accepted values of `world-design.md` §2.1 or §2.2 [...] then the manifest reader shall refuse
  it with exit code 65." §2.1 there accepts `start_date` only in `2000-01-01 … 2099-12-31`, which is `START_DAY` 10,957 to 47,481.
- **Scenario:** a manifest with `start_date = 1990-01-01` (`START_DAY` 7,305), otherwise the slice. The rules require the pipeline to accept it ("The
  nanocrick pipeline satisfies every line"). `start` takes its parameters only from a manifest, through that reader, and must refuse with 65.
- **Reach:** only `start` and `card-year`. `assemble` with a hand-built `Manifest` can meet WIRE-008, because it "checks no range" (`engine-design.md`
  §5.1). For the same reason it does not by itself meet RULES-WIRE-001 to -005 and -007 ("shall refuse the run") for such a `Manifest`.
- **Smallest fix, rules leaf:** in "Who is bound", say that a program which takes its parameters from a manifest accepts the narrower ranges of
  `world-design.md` §2.1, and that WIRE-001 to -009 are met by the oracle's `new` and, for the pipeline, by the manifest reader in `start`, not by
  `assemble`.

## GAPS

### G1. Nobody refuses an image that does not belong to the manifest, outside `start`

`start` refuses it (ENGINE-RUN-050 to -055). `card-year report` and `card-year check` take `(DIR|IMAGE --manifest FILE)` (`proof-design.md` §2) and
read an image without `start`. No proof line says what they do when `slot_count`, profile or run tag is not that of the manifest. The engine's
`check_images` also needs a `Source`, which `IMAGE --manifest FILE` does not supply. **Scenario:** `report statements IMAGE --manifest FILE` with an
image of `N = 64` and a manifest of `N = 256`: the slot ids computed from the manifest point at other slots or past the end. **Fix, proof leaf:** one
line: exit 65 unless slot count, profile and `WORLD.run_tag` are the manifest's (and a stated treatment of tag 0).

### G2. Nobody matches ingress and manifest for `compare`, `check` and `report`

ENGINE-RUN-039 and -040 bind `start` only. PROOF-216 and -217 take parameters from the manifest and records from the ingress and assume that they
match. **Scenario:** one byte of `ingress.bin` changes after a finished run; `compare` gives the oracle the changed stream, reports a difference
between engine and oracle and exits 1 (PROOF-224). `check` decides "clean barrier" from the same changed file. **Fix, proof leaf:** both refuse with
65 when length or SHA-256 differ, before the oracle runs.

### G3. `run --fresh` needs tests that no interface offers

PROOF-429: "shall remove no file unless its flags agree with the manifest and the options, the manifest and the ingress pass the tests of steps 2 to 6
of `start`." `engine-design.md` §5.1 offers `assemble`, `check_images`, `create_sinks`, `lock_dir` and `start`; none does steps 2 to 6 alone. The
proof team must write them a second time. Two things are then open:
- the code name on refusal: PROOF-016 covers errors that `start` returns, PROOF-485 only the table of `proof-design.md` §2, which has none of the
  codes of steps 2 to 6;
- the order against the lock (PROOF-062, exit 75): ENGINE-RUN-045 puts the lock first, `--fresh` does not say.

**Fix, engine leaf:** a public function for steps 2 to 6 that returns the manifest and the errors of ENGINE-RUN-029 to -042; **proof leaf:** `--fresh`
calls it after `lock_dir`. It also settles F3 and G2.

### G4. The base of a mutated fixture has no place

PROOF-250 to -253 define `hostile`, `hostile-short`, `hostile-<kind>` and `dense-hostile` as `mutate` over a base. `world::mutate(base_dir, dir,
request)` needs the base as files in a directory. `proof-design.md` §2 says only "for a mutated fixture by way of its base". Nobody says where the
base is written, whether its `command.lock` is taken, or whether it is kept. **Scenario:** `run --fixture hostile` and `run --fixture hostile-<kind>`
started together. If both put the base in the default directory of `golden` and lock it, one exits 75 although their run directories differ; if they
do not lock it, both write there. **Fix, proof leaf:** name the place. A private directory inside the target, removed afterwards, avoids both.

### G5. The source scan binds two teams whose own leaves do not mention it

PROOF-242 fails any non-exempt `.rs` file of `nc-gym-card` or `nc-gym-card-oracle` that contains `Instant`, `HashMap`, `HashSet`, `f64` and others.
WORLD-022 tells the world team. No line of the rules or engine leaf, and nothing in the interface of the oracle, tells the other two; `HashMap` is an
obvious choice for the oracle's state. PROOF-245 (`unsafe` only in `probe`) is the same case. **Fix:** no line needs to change; put both ids into the
briefs of the operator, settlement, start and oracle teams.

### G6. RULES-INV-029 is evaluated by nobody at a barrier (small)

"When a CHECKPOINT is accepted in any stream (a barrier), for each account `a`, `AUTH.window_next` [...] shall be greater than or equal to
`AUTH.window_base`." It is not one of V1 to V18, and PROOF-174 and -175 evaluate only those. ENGINE-TICK-011 panics on the opposite, but at the next
effective TICK. **Fix, proof leaf:** add it to PROOF-174.

## FORKS

### F1. Width of `window_base + 16` in settlement

- ENGINE-TICK-016: "`Settlement` shall compute every sum and difference of slot values with two's complement wrapping". ENGINE-OPS-030 says the same
  of the operators. Neither names a width.
- RULES-WIRE-117: comparisons use "a width in which no operand or bound can overflow, so that `window_base + 16` with `AUTH.window_base` (`u16` at
  byte 2) = 65,530 is 65,546 and not 10."

Widening first satisfies both, so this is not a contradiction. A settlement team with only the engine lines will write `window_base.wrapping_add(16)`
on `u16`, and `engine-design.md` §3 tells it that the sums of a real run stay clear of a wrap. **Smallest input:** `N = 65,535`, `window_base` 65,530,
`window_next` 65,531: RULES-SETTLE-014 (`window_base + 16 <= n`) selects no request; in the `u16` form the bound is 10, and requests 10 to 65,530 are
all overwritten with `UNLOGGED`. **Fix, engine leaf:** both lines wrap "at the width of the field the result is stored in (WIRE-021)", and comparisons
follow WIRE-117.

### F2. `command.lock` and "the directory shall still not exist"

PROOF-017 has `generate` and `mutate` hold a lock on a file in the target directory while they work. WORLD-209: a refused call for a missing directory
leaves it missing; WORLD-078 lets the world function create it. **Scenario:** `generate --accounts 0 --dir new` (64, WORLD-004). A command that locks
first leaves `new/command.lock`; one that validates first leaves nothing. WORLD-209 holds for the function either way. **Fix, proof leaf:** state
whether a refused command may leave a new directory with an empty lock file, or call `WorldParams::validate` first and accept that later refusals
leave it.

### F3. Who meets a broken manifest or a missing ingress first in `run`

`run` needs the manifest before `start` (PROOF-048, -050 to -053) and the ingress for the oracle's barrier list (PROOF-052, -053, -422). A broken
manifest then fails in `Manifest::read` as a `WorldError`: 65 without a code name. `start` would give `CARD-E-MANIFEST` (ENGINE-RUN-035), and
PROOF-016 asks for a code name only when `start` returned the error. The exit codes agree; the last line of stderr does not, nor the order against
`start`'s lock (75) and options (64). **Fix, proof leaf:** when reading either file fails, `run` calls `start` with no expected values and reports its
error; or use the function of G3.

### F4. "Stop at once with exit 74" has no channel in the probe

PROOF-029: "If a line cannot be appended to `epochs.tsv`, then `card-year run` shall stop at once with exit 74." PROOF-071 forwards every result
unchanged except for a planned kill or pause, and PROOF-437 allows "no error that the wrapped source did not return". The `life` line is written at
the end of the restore, which is a source call. What is left is ending the process inside `start`, or a flag read after the run, which is not "at
once". An error returned from a storage call would also give 74. PROOF-033 (image copy) has the same problem. **Fix, proof leaf:** name the mechanism
and exempt it in PROOF-071.

### F5. Does `mutate` lock its base?

PROOF-017 says "works on a run directory"; `mutate --from DIR --dir DIR` is given two. **Scenario:** `mutate --from D --dir D`. A team that locks both
blocks itself and exits 75; one that locks the target exits 64 (WORLD-131). **Fix, proof leaf:** `mutate` locks the target only.

### F6. Options refused after the stream was generated

`run --batch 0 --dir new`: PROOF-001 covers unknown flags, missing values and contradictions, not values out of range. ENGINE-RUN-030 refuses in
`start`, which comes after PROOF-046 has generated the stream. Exit 64 in both builds, but one leaves a whole stream behind. **Fix, proof leaf:** say which.

### F7. A killed `generate`, then a plain `run`, makes another world

`generate --world year --dir D` killed while writing leaves no manifest. `run --dir D` then generates `slice` (PROOF-002, -046; WORLD-083 replaces the
leftovers) and exits 0. The lines define this, and no leaf says it is meant. **Fix, proof leaf:** refuse when `ingress.bin` or a `.tmp` file exists
without a manifest and no world flag was given, or state the outcome.

### F8. `records_checkpoint` as an epoch id

PROOF-051 passes this count as the expected last epoch id for streams edited from a well-formed base. That holds with the base's counts, which the
engine attacks use (PROOF-495). WORLD-191 also offers file counts: with a middle CHECKPOINT of `short` removed, the count is 8 and the last id 9, so a
correct run fails `LastEpoch`. **Fix, proof leaf:** limit PROOF-051 and -067 to manifests with base counts.

### F9. How a directory "stopped with `stop_at_epoch`" is made

PROOF-464 needs one, and no command has such a flag. Made through `run`'s own path, the expected values of PROOF-050 make ENGINE-RUN-086 report
`LastEpoch`. Made by a direct `start` with `Expected` all `None` it passes (ENGINE-RUN-089), but without the probe it has no `epochs.tsv`, so the next
life writes its epoch as `restored`. **Fix, proof leaf:** say which.

## Checked and clean

1. **Names and numbers.** Run directory file names, `lock` and `command.lock`; layout and profile id; id plan and `slot_count`; `RUN_TAG` (0 becomes
  1); defaults of `slice`; parameters of `short` against the world leaf's reference stream; exit codes 64, 65, 66, 70, 74, 75, 78 and all `CARD-E-`
  and `NC-E-` names.
2. **Who checks what.** Bad CRC, wrong length, missing final CHECKPOINT, partial last record, TICK out of order, foreign and untagged image, missing
  and short sink: one outcome each through `run` or `start`.
3. **Interfaces.** `ReferenceModel` against the oracle's `Outcome`; `Wrappers` against the probe's needs, except F4; `Expected`, `Outcome`,
  `check_images` and `create_sinks` as the simulator lines use them.
4. **Rules carried out twice.** Check order and reasons, dead-letter forms, `op_scratch`, operator byte ranges, settlement byte ranges, effective
  TICK. Clean except F1.
5. **Expected values.** `requests_expected_approved` is used for well-formed streams only; mutated streams use the oracle. Clean except F8.
6. **Sequencing.** Kill between a CHECKPOINT and the first TICK (well-formed streams have none); `--fresh` with another manifest (65, nothing
  removed); `mutate` into a directory with a run (64, 65 or no change); two `run`s on one directory (75); `compare` on a run stopped early (2); both
  images lost (65).
7. **Scope words.** `start` against `assemble`, and well-formed against every stream, agree except C1.

## Not checked

- Nothing was run: no test, no cargo command. That the fixtures meet their floors (PROOF-254 to -264), or have enough eligible targets for every
  mutation kind (WORLD-133), can be seen only by generating them.
- `world-design.md` §9 and §10, and `rules-design.md` outside §1, §2, §3.3 to §3.5 and §7 to §9, were not read for this.
- The kill schedule, measurements, mutants and evidence files were read for junctions with other leaves only. The lines of the proof leaf were not
  checked against each other.
