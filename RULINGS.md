# Rulings at STOP 1, cross-lane needs, and doc debt (coordinator's working file; CST)

Lane agents and their test inspectors (inspector report: reports/tests-<lane>.md):
wire af8005cbd98d684e0 (DONE, merged 780d74a, worktree removed) | oracle-intake a54cfdc1891027424 insp ae9222ac08648c1a5 |
oracle-settle a6df8c26bc3d2f9d3 insp ab6694490dde98eb8 | ops a1af33a1d9d3dfc0b | settle ab152244b2f01190a insp a680fe7903cfadf73 |
run-assemble a5c21ae0570dac09c insp a7b7a07c532d41ac1 | run-start a548d29fcd77d0515 | world-params a3360d0a494d41166 insp af768225910ec943c |
world-gen acd66db5e7364b4d4 insp acad762c6f7c03c59 | world-check ace14058598a9c07b insp a960a05a8407d75c4 |
world-mutate ae1e2ba4d1c7f2eb9 insp a56d9f0f5de1f8b4e | proof-core ae749dc091b764327 | proof-schedule a84b3b9f7e8525cc5 insp ab6fb3f84d7627ac6 |
proof-kill a00317b6a8205e2de | proof-check a4932ef009478af88 | proof-compare ad1da2791a4803246 insp aea2c3bc8b363658b |
proof-matrix a6616adb484b33f3a insp a0b1c4a8b97c3119d

When telling a lane to continue: (1) commit work in progress, `git merge --no-edit cc/card-year` (wire is in at 780d74a);
(2) read reports/tests-<lane>.md, fix every BLOCKING item in the tests, apply non-blocking ones it agrees with;
(3) the rulings below; (4) implement, commit, STOP 2 report. Commit trailer = the lane's own harness line.

## Rulings (reading chosen; alternative in brackets)
- wire: WIRE-016 below OPEN_NS: wrapping u64 subtraction then division [signed division]. Unreachable.
- world-check: W6 = sequence_ids 1,2,3,... without a gap, no comparison with the manifest's days [1..D+1];
  W10: request number >= N breaks W10; W11: account_slot must be auth(a) of the approval_slot's account [a LEDGER slot passes];
  W15: equal keys at one timestamp are in order; W15: a record with unknown category_code is skipped as if absent and its
  neighbours are compared with each other [pair not judged] -> the lane's tests must change for this one.
- proof-schedule: probe names the sync_data that follows the header write `sync_header` (lane's assumption; proof-kill must do it);
  a plan whose fields do not fit its class's table row is a usage error, exit 64 [accepted, then does not land] -> tests change;
  "drew" = the class d0 mod 16 selected; "for a numbered index the call" = commit and restore only.
  Needs: proof-kill calls schedule.rs `drawn_cut`, `resolved`, `with_finish`, `kill_list`; proof-kill owns the code AND tests
  of PROOF-089, 125, 436, 437, 454, 455, the landing half of 090-092, and 094's filtering of rejected TICKs.
- run-assemble: NC-E-INPUT-TRUNCATED from seek or pull = record does not exist -> FOREIGN; sp.a judged completely before sp.b.
  RUN-017, RUN-063, RUN-112 describe `start`: run-start implements them (tests live in run-assemble's file).
- world-params: reader does not judge count lines or slot plan (WORLD-212) [refuse a count that does not add up];
  WORLD-208 as written (no ingress.manifest.tmp after any failed write).
  Needs: world-gen calls `WorldParams::check_approvals(largest)` after the pre-pass; world-gen and world-mutate offer a
  pub(crate) inner function taking `&mut dyn Files` so WORLD-080/082 can be tested end to end.
- world-mutate: unparsable target manifest -> 65. It also owns: the mutated half of WORLD-206 (digest pin; test ignored until
  world-gen + oracle), and the `mutate` half of WORLD-086 and WORLD-208 (tests ignored for world-params).
- oracle-settle: cycles_closed == C and a cycle day closes -> skip, no statement (STMT-010) [close per STMT-005];
  recon_breaks wraps at 2^32 (WIRE-021). `mod settle;` sits between lib.rs header comment and Params' doc comment:
  oracle-intake must put its line in the same place.
- settle (engine side): TICK-012 as written (bound checked for every account before any write) [only accounts closing a cycle];
  SETTLE-017/018 as written, request numbers >= N skipped (slot neither read nor written); SETTLE-026: codes no line names
  (5..14) treated like 2,3,4,15; SETTLE-047 with clearing_amount 0 untested. TICK-013 by source scan only for now;
  a counting allocator would have to live in proof/probe.rs (unsafe) -> ask proof-kill if cheap, else report as not attacked.
- oracle-intake: `new` accepts by range checks, Err when the table cannot be allocated [sparse storage]; a refusal names the
  parameter by its rules name (A, N, ...), oversized table names A and N; WIRE-117 vs AUTH-029 near i64::MIN untested.
- proof-matrix: all five assumptions accepted (identifiers in strings and block comments count; unsafe rejected in the oracle
  too; 20 cells; process runs over every stream of the scale; slice gets 60 cells). scan.rs may be implemented and merged first.
  After all lanes merge: run `attack matrix --write-golden`, commit gym/card-year/fixtures/.
- world-gen: exit 70 when the oracle refuses parameters [64/65]; words "no accepted value suffices". WORLD-206 digest of the
  mutated reference stream is entered after world-mutate merges (the test prints it). Message assertions for WORLD-009..011,
  130, 220 in world-params/world-mutate tests must be aligned with world-gen's at the merge.
- proof-compare: PROOF-474 also requires the engine's recorded offset to equal the oracle's count at the barrier; an epoch
  that was not committed: compare the rest, difference -> 1, none -> 2; reserved bytes: first differing byte only;
  dead-lettered records count for their slot, control records not for slot 0; wrong epoch id -> 1, wrong slot count/profile
  -> 65; no barrier at all -> 2.

## Doc debt (spec/design text to bring in line with the rulings; do in one batch, then commit)
- proof-design §5.2 evidence table + a line in group "Probe": `sync_header`.
- proof-specs PROOF-119: a plan that does not fit its class's row is a usage error (64).
- proof-specs PROOF-245: name both packages. PROOF-474: offset must equal the oracle's count.
- world-design §7 row W6 ("1 ... D+1" -> "1, 2, 3, ..."); WORLD-123 wording (account_slot is auth(a)); WORLD-128 (skipped as if absent).
- engine-design §4.3: bound checked for every account before any write (TICK-012). RUN-111 wording (sp.a first).
- rules: SETTLE-017/018 vs design §6.2 (all 16 entries; n >= N skipped); SETTLE-026 "any other code"; STMT-005 vs STMT-010.
- lane briefs said "a count that does not add up -> 65" for world-params: wrong (brief only).
- ops (inspector ae2bb8cde5e1bd5b2): credit comparison exact (WIRE-117, OPS-037) [signed 64-bit wrap near i64::MIN];
  ACCOUNT_OPEN on status 2..255 not pinned; direct calls with legs card.edge would reject: no panic, masks, legal verdict only.
  OPS-031 by source scan only for now (same question as TICK-013). Inputs built by hand on purpose: accepted.
- proof-check (inspector abbf40066fa353c73): all four first readings accepted (--previous older than a kept image: V18 against
  both; clean barriers = accepted CHECKPOINTs of the whole ingress, a rejected CHECKPOINT is no barrier; cycles_closed > C is a
  V3 violation at the LEDGER slot; a violation names slot and field on the left of the formula).
  PROOF-190..196 live in proof-check's group but the code is run_cmd.rs (proof-core) and probe.rs (proof-kill): tell both.
  Added Invariant::WindowOrder ("INV-029") and Invariant::name(); probe.rs uses Violation. PROOF-535 has no test
  (check IMAGE --manifest reads no ingress): accepted. Spec gap noted: no invariant bounds window_base by N -> report.

## Rulings made 23:10-23:30 (all sent to the lanes; doc text follows via briefs/doc-debt-*.md)
- world-check F1 W8 without a TICK: all records count as "before the first TICK"; F2 ACCOUNT_OPEN ordered by domain_id.
  W14: a CLEARING in the same message as its request counts the request as earlier (W9 breaks anyway).
- run-assemble RUN-058: each byte once through one open (stricter test kept, code reads front to back);
  N5 barrier record compared by timestamp only (pinned with a TICK as barrier record).
- world-params F1 refusal order (own ranges in line order, then joint rules; name = row holding the bound);
  F2 manifest_for_edited removes its manifest when the last dir sync fails; F3 path as passed.
- proof-schedule F1 `after` + cut = 64; numeric index past the end -> phase after, cut not applied, listed after:-;
  F2 sink cut >= 128 = 64; F3 design holds for PROOF-120 (finish line, `given`); F4 impossible call in evidence =
  failed check exit 1; F5 restore evidence epoch 0, plan epoch must equal previous survivor, survivor = plan epoch.
  Known limit: tail_bytes allocates what an explicit plan says (no bound in the grammar).
- proof-compare F1 lowest differing slot id; F2 offsets at every compared barrier; F3 ingress offset too;
  F4 two epoch lines that differ = failed check; F5 dead-lettered control record with domain_id != 0 counts for it.
- proof-matrix F1 every cell of the command's scale; F2 explicit ring 1,024 for partition 3; F3 #[unsafe(..)] counts.
- world-gen F1 dead letter: created directory removed too.
- oracle-intake F1 failed allocation names A and N; F2 one parameter named, first in rules order.
- oracle-settle: same rules rulings as the engine side (STMT-010 skip, recon_breaks wraps, SETTLE-017/018 all 16
  entries with n >= N skipped, codes 5..14 like 2,3,4,15).
- run-start F1 dangling link = missing sink (check follows links); F2 RUN-026 covers unwinding panics; F3 WIRE-116
  = directory without manifest refused.
- proof-check F1 log entry >= N APPROVED = V17 violation at AUTH slot; F2 well-formed-only checks named as skipped;
  F3 V6 = fitting due day (known limit: a due date one cycle late passes invariants, compare finds it).
- proof-core: SEEDS: --seed and --mutation-seed = 16 lowercase hex digits as in the manifest [decimal]; --kill-seed,
  --kills decimal. F1 --fresh refuses before removing (flags agreement included); F2 export --out inside the run
  directory = 64; F3 any malformed complete epochs.tsv line = CARD-E-EVIDENCE; F4 mutate --from == --dir = 64;
  F5 --fresh in an empty directory generates and runs. Other first readings accepted.
- world-mutate: WORLD-206 digest d6d60229...744add entered; check on the mutated reference stream reports W1-6,
  8-12, 14, 16 (W1 and W16 are side effects the design allows); a base whose records are not a well-formed stream
  is refused with 65 (no spec line) -> candidate doc line.
- ops unpinned choices: opening on status 2..255 changes nothing; a direct leg naming no request is dropped
  unchanged; one naming no account gets route result 2.
- Not attacked yet / scan only: ENGINE-OPS-031, ENGINE-TICK-013 (no allocation), ENGINE-RUN-135 (source scan),
  RUN N6/N7 (lock held during end checks; topology options reach assemble) not observable by a test.

## Rulings made 23:30-23:50 (second wave and follow-ups)
- Doc alignment, engine/rules/world: ENGINE-TICK-012 reworded (panic only when cycles_closed of any account exceeds C;
  a close at cycles_closed = C is skipped per RULES-STMT-010) [panic whenever closes due would pass C] -> code fixed
  (fbe8169), BREAKS B-011. INV-004/006 range over c below min(cycles_closed, C); excess is INV-003's alone.
  RUN-066/113 (`create_sinks`) use storage `exists` (does not follow links); step 8 of start follows links.
  STILL OWED IN CODE: proof/check.rs V4 must be judged when cycles_closed > C (INV-004 as reworded) -> proof-check
  author a4932ef009478af88, small follow-up after proof-core merges.
- Doc alignment, proof: PROOF-473 explicit --epochs LIST naming a non-barrier = 64 also on a stream without barriers;
  563 (no list): no barrier -> exit 2. 574 (two paths to one directory through a link) stays. 030/190 get 025's
  exception (closing-call kill: next life makes the image copy and the check). 128 before 552: landing judged first by
  phase/epoch/ordinal/bytes; only for a landed kill is an impossible call a failed check. 573: export --out refused
  for every file or directory §2.1 / engine §5.3 name, except export.bin.
- proof-kill (after inspection: 33 wrong versions tried, 22 passed -> B1-B5 + N2-N13 to fix first): F1 PROOF-459 any
  position below the first CHECKPOINT, 0 included; suite uses half, rounded down. F2 floors of merged reports add up.
  F3 only lives with a planned kill count as drawn. F4 with --case the case's own kill must land; an empty report
  never passes. Probe fills Observed::timings when timed; an untimed probe reads no clock.
- proof-measure (5 blocking): heading `## Measurements` is written by evidence::write_measurements (proof-evidence);
  proof-measure renders the body below it and owns Platform/Table/398/399. --wait afresh per wait; median of even runs
  = lower middle; middle epoch (E+1)/2; source wrapper may end a pull short at the kill record; revision `+` when any
  path other than the results file being written is changed; highest load over every reading; P3 = p50 and max per
  run + sample count; authorizations = all requests per the manifest; whole process = `card-year run` on an existing
  stream, and it must have been a fresh run (B2). Internal timed life: type/parser/handler in measure.rs, hookup in
  the dispatcher after proof-core merges. CPU time from /proc/self/stat children ticks. No memory figure.
- proof-evidence (4 blocking): mutants are source edits in a scratch copy with its own target dir (design §11.2; my
  brief's "switch" was wrong). F1 Attack-runs row gets a last column Result (pass | FAIL reason) [columns as §12.2
  only]; F2 status = word + optional remark in parentheses; F3 a life that errors before its kill fails the run;
  F4 refusals and expected values of `run` count as checks, one mutant per word; F5 mutants exempt from threads;
  F6 as proof-measure's `+`. BREAKS.md is the coordinator's file; no suite edits it. PROOF-407's nine entries are
  found by the attack each names (N1,N2,N3,N4,N9,N10,N11,N12, attack power).
- proof-barriers (5 blocking; 15 of 34 wrong versions passed): §5.6 holds: default topology, no tails [drawn per
  life as X5 says]; 159 two image files valid or not, coverage printed apart for two valid / one damaged; 163 both
  kinds of in-place commit; 158 a rotation kill landing `after` fails, length-learning kills are planned `after`;
  160 a missing named target fails the suite.
- proof-core: failed end-check lines name the EndCheck variant; barrier-list check says `barrier list`; FLOORS holds
  only `kills` rows, others added by me at each merge (lanes list them at STOP 2); `attack` must run every suite of
  a list even after a failure and exit nonzero (PROOF-410), runner injected.
- PENDING (send with the inspection results): proof-sim: 351/352 commit opens at the egress sync (design §5.3);
  349 literal: every storage call and sink sync from the first preparation call on; 490 "both" = one planned flip;
  285 epoch 2; 280 all four partitions, pinned by a test; 355 control gets a directed case per cut (everything kept
  but the creation of the sink files) so that it does not depend on the seed; equality with the unfaulted run is
  the judge (the baseline is compared with the oracle elsewhere).
  proof-attacks: 302 guarded runs in process, N11 by processes; 506 20 simultaneous raw rounds (-> scale constant);
  505 as read; 311 also for a forged last CHECKPOINT; 335 both exit 75 = round fails; 340 message names --fresh
  (-> doc line); 497 compares sinks. N11(b) failures say "at once" and "not replayable" (need of proof-evidence).
- Doc debt, round 2 (after second wave): X5 row (topology per life only in kills); §5.6 restore-length kills;
  413 mutants exempt; §12.2 Result column and `+` exemption; 506 round count; 340 --fresh; 355 directed case;
  349 preparation calls; 459 half position; 385 lower middle; 395 middle epoch and short pull; world-mutate's
  refusal (65) of a base that is not a well-formed stream; proof-check's silent choices.

Second-wave agents: proof-attacks a8fbc2cc5b3aa7b00 (insp a1f10f692ba91689a), proof-sim ac3cb94f584d90d59 (insp
ac0fc3ed314d7ba8f), proof-barriers ab17f654522060327 (insp a41b0219d69a0c469), proof-evidence a5ad976a233c16ba7
(insp a2447d02481d5c789), proof-measure a0b40d3bfbd0acf90 (insp ac833aa308f3192d2).
Code inspectors at 980cbd5 (reports/code-<part>.md): run adc1df36e237127ed, oracle a75f89e5681e53d48,
ops a0cac2c93178dea61, settle a5402929faf16c4f9. Still to inspect: world, proof judges (check/compare) after
proof-core merges, kill harness after proof-kill merges.
Verification worktree (mine): ~/projects/nanocrick-cy-verify (detached at ed31fb0, release build) -> remove later.
- Code inspection, oracle (980cbd5): 0 blocking; 274 of 275 lines as written; a third model written by the inspector in
  Python from the rules text agrees after each of 548,280 hostile records and at 17,696 barriers; 900,000 arbitrary
  records and 60,000 arbitrary tables: no panic, debug = release. Doc debt from it: WIRE-008 vs my ruling that
  Model::new refuses a table it cannot allocate (add a line in the proof leaf's oracle interface); table contents the
  rules leave undefined (window_next > N, status > 1, state > 3) -> say "unspecified, no stream reaches them" or define;
  SETTLE-059 and the INV lines are cited nowhere in the oracle package.
- DECISION 23:50: widening order changed. After area 1 the next area is a thin part of area 4 (payments and the minimum
  payment; no interest, fees, late fee), then area 5 (the year), before areas 2 (stand-in) and 3 (reversal, partial
  clearing, expiry) [follow the landing order of card-year-design.md §6]. Reason: the year stream holds 353,493
  requests and only 66,741 clearings; without payments every account reaches its limit and the year is declines.
  Design delta being drafted by the rules author in ~/projects/nanocrick-cy-payments (branch cc/cy-payments).
  Constraint: slice stays byte-identical (digest fd486ba3...193c).
- Code inspection, ops + wire (980cbd5): 0 blocking; 187 of 208 lines as written (21 belong to settlement/run/engine
  I/O); the inspector's own model matched the chain on 6,000,000 hostile records, debug = release; 3 planted bugs in
  issuer.rs all caught by the lane's tests. N1 (shown): the OPS-031 allocation scan misses calls with explicit type
  arguments (`f::<T>(..)`) -> superseded by a counting allocator test if built, else fix the scan. N2/F1 doc debt:
  AUTH.status 2..255 is "already open" for an opening and "not open" for a decision (damaged slot only); route
  result 2 / DROP on direct operator calls. N3: WIRE-041..067 cited by no @spec in src or tests.
- Code inspection, settle (980cbd5): 0 blocking; 106 of 109 lines as written; inspector's model matched every slot byte
  over 49,904 effective and 121,521 ignored TICKs on random tables; only the two stated panics occur. F1: a clearing
  of amount 0 is posted again at every TICK (damaged table only); F2: response 16..255 treated as declined; N3: a
  damaged last_settle_ns between 1 and START_NS-1 closes days back towards 1970. All unreachable by a stream -> doc
  debt (define or declare unspecified). N1: the inspector's counting allocator saw 0 allocations in the handler.
  N4 COST (performance pass): every effective TICK scans accounts x N approvals whatever changed, and the engine
  marks the whole table dirty at every TICK, ignored ones included -> every commit rewrites and hashes the whole
  table. Candidate optimisation with an unchanged digest: scan only window_base..window_next per account.
- proof-barriers STOP 2 (6b1c291, model only, real target waits for proof-kill): plans 755 kills at fast over the
  model (659 calculated for the real `short`), 5,011 at release. FLOORS rows for Suite::Barriers (fast, release,
  long): SURVIVOR_INGRESS and SURVIVOR_HEADER 588, 4590, 4590; NO_IMAGE 71, 293, 293; RESUMED_AT 331, 2443, 2443;
  FIRST_EPOCH 247, 2137, 2137 (calculated; verify on the first real run before entering).
- Outside-kill loop by hand (tools/extkill.sh, seed 7, release binary of ed31fb0, machine busy): 20 rounds, 117
  kills landed, every final digest = fd486ba3...193c, `check` clean in all, `compare --epochs all` equal in the 3
  rounds compared. Not replayable; an early signal only.

## Rulings made 00:05-00:20 (code inspection of the guards, attacks and sim test inspections)
- Code inspection, run (start-up guards, 980cbd5): 131 of 138 lines as written; resume itself held (a panic at each
  of 675 engine calls, then a plain start, always the reference bytes). 5 blocking, all needing another program
  changing the directory during `start` or a hand-forged header:
  - B4 epoch-0 image passes `judge` and the engine skips its barrier check (restore.rs `check_ingress`, verified by
    me): CLOSE NOW: `start` refuses as CARD-E-IMAGE-FOREIGN (65) [alternative: leave to the end checks]. BREAKS B-012.
  - B3 link turned during the checks: CLOSE NOW: resolve the directory once before the lock. BREAKS B-014.
  - B5 `lock` removed while held: CLOSE NOW: a lock on the directory itself beside the file [alternative: compare
    inodes after locking, which closes only the race at the opening]. BREAKS B-015.
  - B1, B2 (stream or images exchanged by another program between check and run): NOT closed tonight; stated limit
    "the start checks hold for a run directory no other program changes while `start` holds its lock"
    [alternatives: reopen through /proc/self/fd, compare device/inode/length/mtime, a storage layer of our own under
    the engine]. BREAKS B-013 open. Goes into the final report under "does not hold".
  - Non-blocking 1 (1 TiB sparse image aborts: try_reserve, NC-E-IO), 2 (observer panic), 6 (RUN-141/142 uncited):
    fix. 3, 4, 5, 7 not fixed: `card-year run` always passes expected values, so a forged sink offset or two sinks
    linked to one file fail the end checks (exit 1); a caller of `start` without expectations is not protected.
  - FORK RUN-112: the code's reading holds (nothing at the path; a directory there ends as the engine's NC-E-IO).
  - Fix lane: run-start author in ~/projects/nanocrick-cy-run2 (cc/cy-run2), new ids RUN-150 and up (the engine
    author's payments delta continues from RUN-143 and stays below 150).
- proof-attacks test inspection: 25 of 31 wrong versions passed; 7 blocking accepted. Forks: 331 = reference length,
  one record twice and one absent [any other bytes]; 337 = not landed only when both exit 0, any exit other than
  0/75 fails the suite, replacement rounds bounded at 10x planned [whatever else the two did]; 317 = none of the
  committed egress records left [egress incomplete]; 506 = 20 raw rounds at every scale, printed, only required to
  have run [any number].
- proof-sim test inspection: 23 of 24 wrong versions passed; 8 blocking accepted. Forks: 458/143 both as written
  (conditional assertions get FLOORS rows); 349 literal incl. the creation of the sink files [preparation not cut];
  489 both creation commits and one in place [one creation commit]; 351/352 commit opens at the egress sync, with
  the narrowing: a cut at a sink sync before the commit's first storage call allows g-1 only [g-1 or g throughout];
  280 all four partitions [three].
- Payments (rules version 2): the rules delta edb17ec is drafted (57 new lines, 349 in all); a zero-context
  inspector is reading it; the engine, world and proof authors are drafting their deltas in parallel in
  ~/projects/nanocrick-cy-payments-{engine,world,proof}. Readings ruled for all leaves: at R=2 minimums and marks
  apply with or without payment records; a payment number not above the highest taken has no effect; day of
  receipt = the settlement step that ends the payment's window; a late payment does not clear the mark and a
  missed amount is not added to the next minimum; intake sits in card.network (its mask has the only free bytes).
  Switch = a rules version R in the manifest [alternative: a yes/no parameter]. Go/no-go on building it: ~02:00.
- Machine hazard: the wall clock steps backwards under load (36 s in one step measured, 844 kernel log lines).
  Cargo then keeps stale binaries. tools/verify.sh deletes the two crates' fingerprints before every run of mine;
  all lanes told. The final gate runs from a clean build.

## Rulings made 00:20-00:30
- proof-kill STOP 2 (a8c676a) verified by me and merged: whole suite green from a forced rebuild (1,246 passed);
  `run --kill-seed 7` = reference digest; `attack kills` fast/release/long passed (154 / 2,008 / 10,310 kills).
  Floors for `kills` entered at half the measured counts per scale [alternative: exact counts, brittle; or 1].
  Suite seeds start at 15, not 1 (the lane's choice for coverage: seeds 1-3 land no restore kill as `after`): kept.
- proof-evidence merged (2c4b5dd). Survivor M-RUN-NO-IMAGE recorded in BREAKS.md; proof-core author fixes the test.
- Guard fixes merged (b98cb7b): RUN-150..156. Readings accepted: epoch 0 with tag 0 is FOREIGN not UNTAGGED; the
  file is locked first, then the directory; only `start` resolves the path (`card-year run` itself resolves once:
  follow-up with the proof-core author).
- A test failed once (B-016, not reproduced): I changed the test to unlock before it drops the handle.
- Payments, readings ruled: engine: `assemble` refuses an unknown version with CARD-E-MANIFEST; due test before
  cycle close (rules §6.1 holds; SETTLE-009 aligned); stored `due_day` compared for every account on every closed
  day; card.network tests R itself. Proof: "missed" counts marks; `--rules-version` a separate flag; version-2
  streams have no goldens tonight; the checker decides PAYMENT acceptance itself; 100 kills for `year` at `long`.
  World: `year` is version 2 (a version-1 year needs `--rules-version 1`); the rules version is an explicit setting
  and never follows from the presence of payment settings [the world author's first choice]; the cardholder decides
  once per statement; W18 requires the first closing day to have passed; `year` re-tuned to 90-97% approvals
  [alternative: the rates of `slice` kept, 49% approved], so the year's January no longer equals `slice`.
- Payments inspections: design and requirement lines of each leaf delta are inspected together in one stop (a
  consolidated cadence compared with the first wave's separate stops), plus one cross-leaf audit.
- New engine attack N13 (epoch-0 image) asked of the proof author; the limit B-013 goes into proof §13.2.

## Rulings made 00:30-00:45
- A suite case that ends with an error is a failed case: the suite goes on, reports every case, exit 1, in every
  suite; an error before any case started keeps its own code [alternative: pass the error's code through, as
  `attack invariants` did]. Sent to the proof-core author.
- Barrier suite merged (cdd96b4): its floors entered at half the counts its real runs evaluated (fast 588/588/71/
  331/319, twice identical; release 4590/4590/293/2443/2431). `long` never ran against real processes: its row
  takes the release floor, and the report says so.
- Payments, engine delta inspection (1 blocking, 12 non-blocking, 5 forks), all ruled and fixed in 9ef7fc8: RUN-147
  "differs only in the line `rules_version` and the lines version 2 adds"; a failing PAYMENT on a direct call must
  not panic or write outside the mask (OPS-047); the unknown-version refusal comes before the image lookup
  (RUN-148) and before RUN-011 (RUN-145); `assemble` refuses whatever `run_constants` refuses (RUN-019, RUN-149);
  the due test before the close has a line and a crafted-table test of its own (TICK-022); no 32-bit comparison
  (TICK-023); a payment taken in is part of the next commit without a TICK (OPS-048: its test goes to a team
  that runs a pipeline).
- Payments, world delta (13ed6b4): `WorldParams.rules` is V1 | V2(PaymentParams) | Unknown, so the two bad
  combinations cannot be built [alternative: a version number beside optional settings, checked at use];
  `year` tuned to 94.7% approvals in the author's model (not yet in Rust).
- Payments, proof delta inspection (5 blocking, 16 non-blocking, 8 forks), rulings sent to the author:
  B1 the version-1 text files are committed from a revision that knows version 1 alone and no command writes
  them; B2 at R=1 `check`/`compare` name the new bytes "reserved" as today, two more committed texts; B3 two
  cases for the 1% branch and the whole-balance branch plus two mutants; B4 two rejected cases that reach
  WIRE-130 alone; B5 "accepted" defined. Forks: F1 `--rules-version` alone names `slice` at that version (a
  directory holding another stream: 65) [run what is there]; F2 the checker may use the engine's host validation
  [nothing of the pipeline at all]; F3 the field on the left of the relation; F4 a version-1 image is judged as
  today, V18 included where an earlier image is compared; F5 "payment case" = P0..P14; F6 "the pipeline" = the
  program a user runs, stopped by the kill harness's stopping life [assemble in memory; SIGKILL]; F7 `year` is a
  world set, not a fixture; F8 only a due test with a minimum above 0 counts towards the floor.
- Measurement: the section states the clock's measured step (figures of 0.3 us are three steps); `measure` gets
  `--world slice|year` with a section of its own for the year [alternative: the year reported only as one wall
  time in the README, unmeasured]; `rerun.sh` clears fingerprints before it builds.

## Rulings made 00:45-01:05
- Payments go: built on the side branch `cc/card-year-pay` (worktree ~/projects/nanocrick-card-year-pay); merges into
  `cc/card-year` only if version 1 keeps every byte, all tests are green from a forced rebuild and the kill suite and
  payment cases pass at version 2, shown by about 05:30 [alternative: no payments tonight; the year would stay a
  year in which nobody pays]. A skeleton commit (signatures only, version 1 unchanged) comes first, by the wire
  author across all lanes' files; the oracle's interface commit by its own author.
- The four version-1 texts of `golden` (stdout of run, report statements, check, compare) were produced by me from
  the release program at 7025488, which knows version 1 alone, and are committed on the side branch only: on
  `cc/card-year` the fixture directory holds the five goldens alone, as version 1's own line (PROOF-265) says.
- World delta inspection (0 blocking, 4 forks): kind 35 "later" = later in the stream by position [by timestamp];
  a payment setting with an unknown rules version is refused, 64 [ignored]; statements asked in ascending account
  order [any order]; a payment never above the largest PAYMENT amount [paid as given].
- Cross-leaf audit of the payments deltas (0 blocking): rules preamble aligned to the engine's refusals (C1); a
  table with cycles_closed above C is outside the rules (C2) [the rules say "no due test" while the engine panics];
  an unknown rules version is refused by run, compare, report and check before any output (G1; `generate` and
  `mutate` keep the world leaf's own codes); release-tier world tests carry `scale_release` in their names (G2);
  the PAYMENT address test is two conditions in the rules' form (F1).
- Oracle payments tests inspected. Intake: the rules version is judged first of all parameters, so a bad one is
  always named [named only if it is the first bad parameter in the old order]. Settle: `last_statement` on a table
  with cycles_closed above C returns None [the statement of cycle C-1]; a `past_due` byte other than 0 and 1 is
  outside the rules, untested [flag becomes 0 / copies the byte].
- Code inspection of the judges (3 blocking), rulings: `check DIR` and `report DIR` name every savepoint file that
  is present and invalid, and exit 1 when the image they judge is older than the last epoch `epochs.tsv` records;
  a torn file of a commit the evidence does not record (the ordinary state after a kill) is no failure [exit 1
  whenever any file is invalid]. `compare` exits 1 when the directory holds no valid image of its last recorded
  epoch [rerun silently, as the code did]; it never holds more than two remade images on disk [48 GB for the year].
  `run --check-invariants` must print what was skipped, and evaluate V18 across a restart.
- Code inspection of the kill harness (1 blocking), rulings: a tail length in a plan is at most 1,048,576 [2^64-1 as
  the grammar said]; a list holding `finish` alone runs one life with no kill; `finish` only as the last plan;
  each stream of the suite gets its own seed range; the reference of one case per stream is compared with the
  oracle, so that a defect shared by killed run and reference cannot pass.
- A throwaway spike measures what precise dirty marking after a tick handler would buy (engine change on a branch
  that is never merged) [alternative: report the cost unmeasured].

## Rulings made 01:05-01:30
- Code inspection of the world part (reports/code-world.md: 1 blocking, 7 non-blocking; the inspector's own
  generator, written from the design, matches the program byte for byte on slice, golden, short, dense, year and
  40 random worlds). B1 (`mutate` hashes the base, then opens it again): fixed, not filed under the stated limit
  of B-013, because here one read closes it [downgrade: needs an outside writer during the call]. N1: the checker
  gets `approved = clearings + clearings_beyond_range` if the design implies it, and the design says which counts
  it cannot verify [leave the sentence "finds wrong counts"]. N4 (a clearing moved by 1 ns passes the checker) and
  N5 (parents of a new run directory are not synced) become stated limits in the world design [new checker
  property that recomputes the generator's draws: would make the checker a second generator].
- One fresh agent does the world fixes across the four world lanes' files, another adds the missing test
  citations (22 lines no test cited), so that the lane authors stay free for payments [resume each author].
  New world line ids for that round: WORLD-320 to 329.
- A test I had un-ignored (PROOF-525, tiers) failed in the full run of 84745a5: its filter took lines about rounds
  that were never made. Set to ignored again with the reason; its author narrowed the filter (d7308ee).

## Rulings made 01:30-01:45 (payments STOP 1, and version-1 findings)
- wire, fork: the slot views' `reserved_is_zero()` keeps its signature and judges the reserved bytes of rules
  version 1, as today; version-aware callers use `reserved(kind, R)` [a version argument: changes a signature
  twelve lanes already build on]. Doc debt: the design should say which of the two a caller of version 2 uses.
- world-check, fork WORLD-285: an account whose cycle day lies outside 1 to 28 is left to property W13; W18 is not
  reported on account of it [W18 as well: "the range has no such day"].
- world-check, fork WORLD-283: W17 judges the order 0, 1, 2, ... alone; that the rules dead-letter number 65,535
  is not W17's business [number 65,535 never valid for W17].
- Citation sweep, finding on PROOF-561 against PROOF-225: naming an epoch the run did not commit is not checking
  it, so `compare` names every such requested epoch also after a difference has stopped the comparison
  [PROOF-225 excuses it]. Fixed by the agent that found it, in a file of lane proof-compare.
- Lane `run` (payments): its lines' behaviour was already written by the skeleton's author, so no test was seen
  failing first. Compensation: the lane's seven wrong variants, and the inspector plants its own in a copy and
  reports survivors as blocking.

## Rulings made 01:40-02:00 (payments STOP 1 inspections, fix rounds)

Alternative turned down in brackets.

- **ops, direct call with payment number 65,535:** the test that accepts "0 or unchanged, never saturated" stands
  (OPS-047 leaves the operator's own bytes open on a direct call; OPS-030 fixes the wrap if it stores).
  My dispatch had wrongly given WIRE-130 and 131 separate dead-letter reasons; both are reason 11, index 0.
- **ops, the allocation scan (OPS-031):** the allow-lists may gain exactly the names the operators now call
  (`LedgerSlot`, `PaymentPayload`, `accounts`, `slots`); nothing removed [rewrite the scan].
- **Lines no dispatch covered:** RULES-WIRE-114 at R = 2 and the `payments_window` half of WIRE-126 went to lane
  ops; WIRE-023 at R = 2 and the `cycle_payments` half of WIRE-126 to lane settle; WIRE-125 is with proof-compare.
- **world-params, WORLD-309:** default tier, since the line names no scale and its test only draws
  [scale release, as my dispatch said]. 307 and 308 stay at scale release.
- **world-gen, WORLD-253/254:** a closing day of an account is a day inside the date range at whose closing TICK
  the rules cut a statement for it [every day of the month with that number, which would fail a range that starts
  the day after a cycle day with exit 70]. WORLD-271: the test asserts that an overtaken payment occurs, in a
  world of 120 accounts [a count above 5, which an independent recomputation put at 3].
- **world-check:** WORLD-285 leaves a cycle day outside 1..28 to W13; WORLD-283 lets W17 judge order alone.
- **world-mutate:** a version-2 base with a PAYMENT naming no account, or an account without opening, is refused
  with 65, like version 1's malformed bases [undefined].
- **world fix round, N1:** `check-stream` does not get the equation `approved = clearings + clearings_beyond_range`
  (46 existing tests build manifests that break it); the design states which counts `check` verifies [add it].
- **proof-fixtures:** the six tests that pin the stream lists of `matrix` and `determinism`, and two more that walk
  all fixture names, are adapted with the smallest change, version-1 entries in place; lines 170-172 and 239-241
  are not reworded ("shall run over", never "only"). `calendar` is no fixture. PROOF-631: the statement directly
  before the one cut [any earlier]. PROOF-663: a minimum above 0 [0 on a balance of 0 counts]. PROOF-630: the
  payer's own statement [any account's]. PROOF-617: every scale.
- **proof-check, B1:** `payments` becomes a field of `CheckInput`, so no caller can leave V22 out without writing
  `None` itself [a second entry point, which let `run --check-invariants` skip V22 in silence]. F1: a wrong V22
  sum is reported with found = what `payments_window` holds, expected = what it would have to hold.
- **proof-compare:** PROOF-650 holds the pipeline and the oracle each by itself; the suite's case count is a typed
  literal; P10's repeat is the identical record [a new timestamp]; PROOF-662 judges the uninterrupted run, and
  the resumed one where it costs a flag; a twin of P8 with 2,499 paid is added (design row owed).
- **proof-core, PROOF-584:** a statement is a STATEMENT slot that has been cut [every slot with the flag].
  `PAYMENT_SETTINGS` of the world leaf made public by me (side branch fe2705f) [a checked copy in `cli.rs`].
- **measure:** lines 385, 400, 517 narrowed to `slice`; the year accepts one run and says that fewer than three
  show no spread. The year is measured once, with one run, before the final hour's slice measurement
  [three runs, about two hours on a quiet machine: not affordable].
- **Fault suites (code inspection, 2 blocking):** fixed tonight by two fresh agents rather than stated as limits:
  `power` and `barriers` over a stream with dead letters from `fast` on; power cut in a recovering life
  (PROOF-349 includes the restarted run); counts compared with the baseline instead of floors of half. Stated,
  not fixed: the real fdatasync calls are attacked by nothing (N4); a flipped bit never reaches the Merkle-root
  comparison (N5). PROOF-352 keeps the stricter reading. Ids 770-779 (power, sim), 780-789 (barriers).
- **Disk:** every new worktree costs new blocks of the WSL disk file even when old ones were deleted, so finished
  worktrees are removed at once and fix rounds reuse a worktree where they can.

## Rulings made 02:00-02:20

**Kill suites of rules version 2 (lane proof-suites, kills).**
- PROOF-459 and 700 literally ask for a fixed-plan case and a comparison with a reference run over every stream; proof
  design §15 wants one schedule of 100 kills over `year`, with the killed run itself compared with the oracle, because
  a second whole-year run costs as much as the first. **Ruled for the design.** No fixed-plan case and no reference run
  over `year`. The two lines and §5.5 are reworded to except `year` (document debt). Turned down: a reference run of
  the year (doubles the longest run of the night); dropping the year from the kill suite (the year under kills is one
  of the two deliverable commands).
- PROOF-623: a finished run that failed another check is compared with the oracle too, and its outputs stay. Accepted.
- Inspector's blocking finding (PROOF-664's test supplied its own predicate for "runs alone"): fixed in the tests before
  code. Non-blocking N1 to N6 adopted, among them a rehearsal of the oracle comparison on a killed directory of a small
  stream, so that the comparison does not meet a directory of many lives for the first time after the year's 100 kills.
- **No floor per rules version on where kills land** (inspector's N7). The engine's commit does not know what the bytes
  mean, so a kill inside a commit is the same attack at both versions; the report gets note lines with the version-2
  counts instead (PROOF-724). Optional and only if time allows: a kill aimed at an image that holds an uncredited
  payment (payment case P2), which design §13.2 lists as not attacked. Turned down: per-version floors at every scale
  (new seeds and new floors three hours before the freeze).

**Engine attack N13.** Go after two blocking test fixes (nothing required the raw run's success; the epoch chosen made
"next approved record" equal to "next record"). If the bare engine turns out to refuse the moved image, B-012's text
and PROOF-652 are what change, not the test.

**Payment mutants.** The mutant "the mark is not moved to the next statement" plants both halves (not copied to the
statement, not cleared on the ledger). PROOF-641's "payment case P6" is the stream the test builds itself, tied to the
design's stated values; equality with the case the oracle suite runs is asserted only if reachable without widening an
interface. The list's test pins a word of each replacement, not only id, file and killer. The real run of all mutants
is ordered once, after the settlement index is merged.

**Settlement index (performance work on the side branch).** Accepted with four conditions: (1) in debug builds every
step cross-checks the indexed visit against the full scan and aborts on a difference; (2) after a restart the first
call scans everything, so no index state has to survive a kill; (3) tests for read-ahead, the three stage partitions
and rejected records; (4) a written argument, in the engine design, that the handler sees every slot the stream can
have changed. Deadline 03:40 CST with a bail-out point at 03:15; if it is not inspected and green by the freeze, the
year runs with the full scan and RESULTS.md says so. Turned down: precise dirty marking in the engine (an engine
change; the spike shows no wall-time gain above noise); a windows library.

**Year measurement.** One run, labelled as one run, in the last quiet window before the slice measurement; the slice
gets three runs at load <= 1.00. The measure reads the raw monotonic clock; tonight that clock was seen to run up to
about 9 % behind the adjusted monotonic clock under load (kill author, 5 s sleep: 5.000 s against 4.548 s), so
RESULTS.md must show both readings for every duration it publishes, or say which one it is and by how much the two
differed during the run.

## Rulings made 02:20-02:35 (code inspections of the payments wave; all four found nothing blocking in the money path)

- **PROOF-666, a manifest the reader cannot parse** (commands inspection, fork): the line holds for any manifest whose
  `rules_version` is neither 1 nor 2, also one the reader refuses for another reason first; every command names
  `CARD-E-MANIFEST` and the version. Fixed for `--manifest`; the run-directory message follows. Turned down: leaving
  the reader's own message (exit 65 without a code name).
- **`compare` removed its scratch before refusing** (the one blocking finding of the four inspections): fixed, test first.
- **RULES-INV-035 against INV-005** (checker inspection, fork 1): the code stays (a payment byte in an uncut statement
  at version 1 is reported as V5 and V13); INV-035 and proof design §8 get the words "of a cut STATEMENT slot, judged
  without an earlier image". Document debt.
- **PROOF-188, whose output names a skipped invariant** (checker inspection, fork 2): reading 1 tonight: the checker's
  report and the commands `check` and `run --check-invariants`. The simulation's judge and the suite `invariants`
  do not name skips; they are held by their floors, and V22 cannot be skipped there today. Stated in design §13.2.
  Turned down for tonight: a note and a failure in the simulation's judge (it is the file the fault round is
  rewriting on the other branch).
- **WORLD-303** (world inspection, fork): reading A, the code's: no version-1 manifest *written by a command* holds a
  payment line. A hand-built value with a line break in a kind name can produce such a text; no command reaches it.
  One sentence each in WORLD-303 and world design §6.1. Document debt.
- **`reserved_is_zero()`** now exists on the payload views only; the slot views, where it answered for version 1
  whatever the run, lost it (wire fix round, c782f18).
- **The storage-fault suites (`sim`, `power`, `barriers`) run no stream of rules version 2** (checker inspection N2).
  Not added tonight: the fault round on those suites ends at 04:00 and the machine must be quiet from about 05:00.
  Version 2 is attacked by the kill harness, the oracle at every barrier, the payment cases, the mutants and the
  invariant checker; storage faults at version 2 are listed under "never attacked".
- **Settlement index merged into the side branch before its inspection** (3cd39ef), so that every later test run and
  the kill suites of version 2 run against it with the debug cross-check; reverting the merge is one commit if the
  inspection finds what cannot be fixed. Its attacks: a zero-context inspection (due 03:20), the whole year at both
  rules versions with the cross-check compiled into an optimized build (running), the kill suites.

## The clock of this machine (found 02:13)

Measured against the Windows host's clock over 274 s at load 60 to 94 (`tools/clocks.py 21 15`,
`scratch/clocks-0213.out`): `CLOCK_MONOTONIC_RAW` advanced 1.00002 s per host second; `CLOCK_MONOTONIC` and
`CLOCK_BOOTTIME` 1.0998 s; the wall clock 1.0013 s (it runs fast and is stepped back about every 40 s; it stood 36 s
behind the host).
- `card-year measure` reads the raw clock (PROOF-670): its durations are right.
- Everything timed with `Instant`, `sleep` or a timeout tonight is 10 % long or fires 10 % early: cargo's
  "finished in", suite wall times, the spike's seconds, the 2,874 s of the year trial. Numbers in RESULTS.md come
  from `measure` only.
- My own schedule tool used the uptime clock and stood 3 minutes ahead at 02:13. `tools/now.sh` now reads the host's
  clock. Checkpoint times before 02:13 are up to 3 minutes late in host time; the stop times (06:27, 07:27) are host time.

## Rulings made 02:35-02:55 (host clock)

- **WORLD-227 (which directory decides when base and target of `mutate` are both wrong):** the base decides for what
  `mutate` judges of it before it writes (manifest, hash, rules version); a version-2 base holding a PAYMENT that names
  no opened account is found while its records are read, after the target was judged, and there the target decides.
  Line reworded, design §8.1 matched, decision row added (eea701e). Turned down: read the whole base before looking at
  the target (the order only matters when both are wrong, and `mutate` then refuses either way with nothing written).
  No test covers the PAYMENT case of this order.
- **WORLD-285:** for an account whose cycle day lies outside 1 to 28 (which breaks W13) the line reports nothing; the
  document author's reading stands.
- **Year under kills:** the code makes a reference run for every kill run, also over `year`; what `year` lacks is the
  run of explicit plans and an oracle comparison of the reference. The documents say what the code does (791d788). My
  earlier wording "no reference run over the year" was wrong about the code.
- **`measure`, code inspection (`reports/code-measure.md`), both blocking findings accepted:**
  - B1: `rerun.sh` removes every fingerprint of the release profile, not a list of package names. Turned down: a list of
    package patterns (goes stale when a crate is added); a fresh target directory per measurement (target directories
    pile up on this disk).
  - B2 / fork F1 (PROOF-398 "the source revision"): reading 1, the revision of the sources the measured program was
    built from, compiled in by `rerun.sh`. Where the program carries none or the working tree's HEAD differs, the line
    says so and the command still runs. Turned down: refusing (a binary built by `cargo test` must work; a line that
    cannot mislead costs nothing).
  - N1 to N4 and N8 (wording: batch-1 latencies are service times; the TICK behind the answer; from/to events of every
    table; approvals only; default topology; lower-middle median): all adopted. N5 (one clock in `probe.rs`, by test),
    N6 (load at run ends apart), N7 (WSL2 sentence, cores, compiler): adopted. Rest of N7 and N9: stated limits.
- **Flaky lock test (`a_suite_whose_lock_is_held_is_not_run…`):** root cause shown by its fixer (a child started by a
  parallel test holds a copy of the lock's handle until `exec`; the test helper closed without unlocking: still held
  59 of 20,000 times). Fixed by unlocking before closing in the test helpers (33c5e86), not by retrying, which I had
  asked for: the author's reason holds (a retry would hide a product lock that is not released).
- **PROOF-757:** the two digests the README prints (January, `payments`) are held by a test and the test reads the
  README. Cost: one debug January run per run of that test binary (105 s on the loaded machine).
- **`main` on GitHub:** if `main` moves tonight, I move the local `main` (and the Windows checkout's ref, as AGENTS.md
  says) and do not push `main`. The kickoff says to push regularly and AGENTS.md says nothing is pushed without Julian;
  the branches are pushed (nothing is lost), and a published `main` is the one step that cannot be taken back. Turned
  down: pushing `main` too.
- **Fix rounds from 02:45 on are based on the side branch** (`cc/card-year-pay`): the merge of payments is expected,
  and two bases cost a conflict at every merge (seen in `measure/tests.rs`). If payments does not merge, those fixes
  are cherry-picked onto `cc/card-year`.
- **The machine ran at load 90 to 135 on 16 threads from 02:30 to 03:00** (full test run, five inspectors, the mutants
  run, two year runs, a kill year). Nothing new that needs many cores is started until the inspections are in.

## Rulings made 02:55-03:05 (host clock)

- **Suites of rules version 2, code inspection (`reports/code-pay-suites.md`): nothing blocking.** Adopted: N1 (the
  kill of `P2-uncredited` runs at batch 1, so it lands directly after the commit and not after the next TICK has
  credited in memory; the case asserts where it landed), N2 (a test fails when `kills()` runs `year` in the pool),
  N3 (an image `pipeline` cannot read is an error; the cases `golden-versions`, `P0-versions`, `P1-and-P2` judge the
  slot comparison too), N4 (P2's second run must have begun at the offset of epoch 25), N6 (floors of `kills`
  measured again with the version-2 cases). N5 was already done by the document round. N7 (a mutant that loses
  `payments_window` at a restart) goes to the evidence author if the list can plant in the engine's sources.
  FORK (reference run over `year`): reading (b), the code's: a reference run exists and gives the digest and the
  plans; it is not compared with the oracle, the killed run is.
- **Three sentences of the design documents aligned with the code by me (40c7038),** found by the agent that compiled
  the list of decisions as places where logs and documents disagree: the allocation lines are tested by a source scan,
  not with a counting allocator (engine design §9); the attack table of RESULTS.md has a last column Result; the
  exhaustive kills run in the default topology, only the seeded schedule draws one per life (proof design §14, X5).
- **RELEASE.md is left alone.** Its list of gate commands names some segments and not the card year; its first line
  (`cargo test --workspace`) runs the card year's tests anyway, and the file is the owner's release checklist.

## Rulings made 03:05-03:15 (host clock): three code inspections of version-1 suites

- **Barriers fix round (`reports/code-barriers2.md`): merged (d6afa24); its one blocking finding is older than the
  round:** a file sink whose `sync` syncs nothing passes `barriers` and every engine test, because a kill cannot lose
  what the kernel holds. Ruled: say so (design §5.6, §13.2), and try, time-boxed to 04:15, a test binary that
  defines `fdatasync` and `fsync` itself, notes each call's file and then makes the real call, so that a run over
  real files shows the syncs of §5.3 as system calls. It needs `unsafe` in a second file; PROOF-245 is reworded to
  name it. Turned down: a cargo feature that compiles an interposer into the library (off by default it is not in
  the gate, on by default it interposes in the product); `LD_PRELOAD` with a C shim (a C compiler in the tests).
  No tracer (`strace`, `ltrace`, `perf`) is installed on this machine. N1 (three restore plants pass `barriers`):
  stated as `sim`'s to catch. N2 (a shortened list of cuts passes the suite): second statement in the judge, or the
  comment corrected.
- **Matrix and determinism (`reports/code-matrix.md`), four blocking:**
  - B1 (the matrix can pass having run one topology 60 times): a run witnesses the topology it ran with, taken where
    the engine is built; `run` prints it; every cell asserts it with a floor. Turned down: stating it only.
  - B2 (`--record --case ID` records a pass of the whole suite): the pair is refused, exit 64. Turned down: a column
    that names the case (a format change).
  - B3 (`--write-golden` can leave half-rewritten goldens): write beside, sync, rename; a failure exits 1 with every
    golden as it was. Fork F1: an error of a cell or the oracle during `--write-golden` is also exit 1.
  - B4 (`determinism` runs its cases in a loop against PROOF-413): through the pool if that is small, else the line
    is reworded.
  - Adopted from the non-blocking list: N1 (compare the epoch lines of every barrier, so the citation of
    RULES-INV-027 is true), N3 (a panicking case is a failed case, not the end of `attack`), N7 (one verified cell
    with partition `3` at `fast`). Left and stated: N2, N4 (children outlive a killed `attack`; the limit is in
    `conformance/runner`, outside the card year), N6, N8, N9. Forks F2 to F4: the code's readings stand (a `--case`
    id of `fast` need not exist at `release`; the 60 s life limit is for lives of the kill harness; the floors of
    `cell-count` and `ingress-equal` count streams); lines to be reworded.
- **Engine attacks, `external`, mutants runner (`reports/code-engine-attacks.md`), one blocking:** an error in one
  case ends `external` and `mutants` with no report (PROOF-741 exempts no suite): fixed in both, a failed case and
  the suite goes on. Adopted: N1 (the verdict of `attack mutants` that production uses becomes the one the tests
  hold), N2 (flaky revision test: the edit changes the file's size; BREAKS entry), N3, N5 (B-006 to B-009 tied to
  their cases; every `--case` in a Reproduce field is checked against the list of cases), N6, N7, N10. Left and
  stated: N4, N8, N9 (the run time in BREAKS.md goes in the BREAKS pass). Forks: PROOF-413 exempts `mutants`;
  PROOF-361 means a life that ended with exit 0 (the stricter reading, the code's).
- Seven fix rounds run at once from 03:10 (kills, compare, matrix, core, attacks, barriers, evidence); each reports
  by 04:25 at the latest; nothing that is not merged and green by 04:45 goes in.

## Rulings made 03:10-03:20 (host clock)

- **Settlement index inspection (`reports/code-pay-settle-index.md`): nothing blocking; the index stays merged.**
  Follow-up round for N1 (the debug-build check asserts after the step that nothing it should have settled is left
  due, so a miss panics in the step that missed), N2 (source scans read `addressed.rs` too), N3, N5 (wording of
  TICK-005 and 007). Left and stated: N6 (the full scan cannot be forced through the shipped assembly; in release
  the oracle is the only second opinion). **Fork F1 [reading]:** the engine's line `NC-CORE-RT-083` (a tick
  handler's writes are a function of the TICK, the table and its own snapshots) read as "for the tables its stream
  produces" (the design's reading B), not "for every table" (A). Under A the handler breaks the line. The line
  belongs to the engine segment: Julian's to decide; B costs nothing to take back (the index reverts with
  `git revert -m 1 3cd39ef`).
- **Proof-core's question (wrapping every suite's cases so a panic is a failed case):** done in two steps for the
  seven suites whose result type carries an error; `sim`, `power` and `barriers` are left as they are tonight and
  §13.2 says that a panic inside one of their cases ends `attack` with exit 101 (it cannot pass a failure).
  Turned down: touching `sim.rs`/`power.rs` while their fix round is unmerged.
- **Gate rehearsal, engine test fails under load:** `nc-conformance --test crash`
  `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason` failed once at load 77-130 ("FAIL: timeout after
  1 s": the 1 s limit the test sets fired on an earlier step). Not a card-year test, not changed by the branch.
  Ruled: re-run it alone when the machine is quieter; the final gate on a quiet machine decides. If it fails there
  too, `main` does not move.
- **Disk, 03:13:** the WSL image grew 20 GB in 29 minutes (to 197.5 GB; C: 83.4 GB free) while ext4 use grew 3 GB:
  the growth is churn of large files (five new worktrees built, two whole-package builds, inspectors' copies), and
  the image never shrinks. Ruled: no further worktree or scratch copy is created tonight (follow-up rounds reuse
  the ones that exist); finished worktrees are removed at once; no second mutants run; disk sampled at every merge.
  Below 70 GB free on C: every suite that is not gate, measurement or a fix round's own tests stops; below 55 GB
  the final gate runs without the clean rebuild and I say so; below 45 GB everything stops but the report.
  Turned down: compacting the image (needs WSL shut down; Julian's to do).

## Rulings made 03:20-03:30 (host clock)

- **Power and simulation fix round (625261e): merged (852a2a4) although its inspection (`reports/code-power2.md`)
  has four blocking findings**, because all four are gaps the suites had before the round too, and the round made
  both suites strictly stronger (the author's numbers reproduce; no wrong restart in the unmodified engine).
  Follow-up round dispatched, in this order: B2 (restarted runs are cut to their end, not only through their first
  commit), B1 (the cut run's partition is chosen by the number of the cut; fork F2 read as "the partitions the
  engine offers", not "any one"), B3 (a sink counts as lost only if a record that a push wrote is missing), B4 (a
  flip in a run directory lands only if the file read back is rejected), then N3, N4 with fork F1 read as "visibly
  torn" (the stricter), N1. Turned down: stating the four as limits only (resilience is the first priority and the
  inspector has already run the widened suites against the unmodified engine: it passes).
- **Second mutants run: none.** Two defects an inspector planted by hand (a restart that zeroes `payments_window`;
  the settlement index's ignored-TICK variant) are named in §13.2 as not in the list. Turned down: adding list
  entries that were never run.
- **WORLD-307 and WORLD-308** (cited only by two tests that are ignored by default and pass when run, 25 minutes in
  a debug build): marked `[x]` at the end, and the report says that only ignored tests hold them. Turned down:
  leaving them `[ ]` (the behaviour is implemented and was shown tonight).
- **A probe of growth in accounts, outside the repository** (`tools/scale-probe.sh`, loaded machine, so no number
  goes into RESULTS.md): January at the `year` parameters with 256 approval slots per account, 10,000 and 100,000
  accounts: run, `check`, oracle at the last barrier, a run under 12 seeded kills. Turned down: the whole year at
  10,000 accounts (the engine rewrites the 1.3 GB table at each of 367 commits: about 480 GB of writes).
- **A cold read of the proof leaf's documents** by a fresh Opus agent on a source-only worktree, edits to
  documents only, no builds; the parts the power round is changing are excluded.
- **BREAKS.md second pass** (`scratch/BREAKS.round2.md`, 71 entries): merged three ways with the five lines the
  engine-attacks round changed; placeholders filled by me from the merged commits; goes in when the running test
  job on the side worktree is done.

## Rulings made 03:30-03:45 (host clock)

- **Seven requirement lines of the proof leaf that could be read two ways, found by a cold reader of the documents,
  each settled as the reading the code already took** (rows in the Decisions table of `proof-design.md`):
  - PROOF-413 [reading]: `mutants` is exempt from running cases on several threads, as `external` is (every mutant
    is built in one shared copy). Turned down: changing the code.
  - PROOF-361 [reading]: a kill of `external` that finds the life ended draws again only if the life ended with exit
    status 0; any other end is a failed run whose directory is kept. Turned down: any end.
  - PROOF-457 [reading]: a larger scale covers every stream and topology of a smaller one; a case id of a smaller
    scale need not exist at a larger one (only `matrix` drops ids). Turned down: every case id.
  - PROOF-117 [reading]: the 60-second limit of a life at `fast` is for lives that `kills` and `barriers` start; a
    `card-year run` started by `matrix`, `determinism` or `external` keeps the runner's limit. Turned down:
    every process a suite starts.
  - PROOF-458 [reading]: the floor of an assertion without a condition is the number of times the suite has to make
    it (cases for most; streams, barriers or once for some). Turned down: "the number of cases", which is false for
    `determinism`, `invariants`, `mutants` and two assertions of `matrix`.
  - PROOF-045 [reading]: a resumed and an uninterrupted run of one stream with the same topology may differ in the
    stdout lines `start`, `checked`, `skipped` and `kept`. Turned down: without `skipped`. No test covers the last
    three (stated).
  - PROOF-013 [reading]: the usage text names neither `life`, `timed-life` nor `--pause-at`. Test extended.
- **PROOF-821:** a panicking case is a failed case in every suite (the proof-core round wrapped `barriers` and
  `external` too; `sim` and `power` had it). Turned down: naming exceptions in the line.
- **A scan test that a merge broke** (`cargo_test_runs_each_suite_of_the_fast_tier_at_the_scale_fast`: the power
  round had moved the suite calls into a helper): the scan follows a call from a running test to a helper of the
  same file, one level deep. Turned down: rewriting the power tests while their author works on them.
- **Payments join the main card-year branch:** every condition set at 00:45 is met (version 1 keeps every byte; the
  year at version 2 equals the oracle with and without kills; the suites at version 2 pass; coherence is clean; the
  whole package passed from a fresh build at 78e6c60 and is being run again on the merged head; the inspection of the
  settlement index found nothing blocking). `cc/card-year` is fast-forwarded to the side branch at the freeze.
- **Requirement markers:** set to `[x]` by script for every line that a test in the gate cites (1,658), plus
  WORLD-307 and 308 by hand (ruled 03:20). `[x]` here means "a test cites it and passes", not "inspected again".
- **The fix rounds get a check of their own (03:47).** One zero-context verifier re-plants the defects of five code
  inspections (matrix, barriers, engine attacks, payment suites, settlement index) against the code as it stands
  and reports each finding as closed or not. Turned down: (a) leaving the fixes unchecked and saying so (cheap, but
  the fixes are the evidence for the suites, and every first inspection tonight found a suite that could not fail);
  (b) six re-inspections, one per report (six more builds on a disk that grew 20 GB in half an hour at 03:13).
  This is one new build of about 1.5 GB in a new place, an exception to the 03:13 rule "no new builds in new
  places", taken with C: free at 91.5 GB and the image not growing for 35 minutes. A finding it reports as not
  closed is fixed only if the change is a few lines in a test or a suite; otherwise it becomes an open entry of
  BREAKS.md and a line of the report. The power follow-up is checked separately when it lands.

## Rulings made 03:45-04:00 (host clock)

- **Power and simulation follow-up (`cc/cy-power2` a5811f5..daecc2c) merged at 95d8264** on the author's report
  (every plant of the inspection now fails the suite; `proof-sim` 119 passed) and my own run of the tests; a
  zero-context verifier re-plants the inspection's defects (due 04:45). Settled with it:
  - PROOF-349 [reading]: "an uninterrupted run" of `power` is made in each of four partitions, the cut after call `k`
    in the partition `k mod 4` of `3`, `2,1`, `1,1,1`, `1,2` (PROOF-845, 846). Turned down: one run in one topology
    (the reading the code had taken, which cut the power only in a pipeline of one stage); every call in every
    partition (four times the cases).
  - PROOF-349 [reading]: a restarted run is cut to the end of the stream. Turned down: only up to its second commit.
  - PROOF-774 [reading]: a tear has landed only if the file is visibly torn (differs from the whole write and from
    the file before). A tear without a trace is still run and judged, counted as a kind of its own (PROOF-847), and
    the suite fails if fewer than an eighth of the torn writes or a third of the torn headers show (PROOF-848).
    Turned down: counting matching bytes as landed (91 of 156 tears at `fast` left no trace); dropping traceless
    tears from the plan (they still exercise the restart). The two shares are house numbers: 65 of 156 show at `fast`.
  - Left as they are and stated in `proof-design.md` §13.2 (two new rows, mine): a power model that is too kind in
    one respect passes the suite and is caught only by the model's own tests (N2); a stall counts by what it reports
    about itself, and only the best stall per sink and length counts (N5).
- **All suites at the scale `release` on the merged head, by me, as a dry run before the freeze** (pinned to half the
  cores so the verifiers keep the rest). Turned down: waiting for the frozen head (a failure would then come too late
  to fix). If the frozen head differs only in documents, markers and BREAKS.md, these runs are what the report cites,
  with their revision; suites whose code changes after this are run again.
- **Dry runs before the freeze (04:06):** the README's commands (January, payments, the year, each plain and under
  `--kill-seed 7`) and `attack kills --scale long`, which holds the year under 100 kills, with the release binary of
  4fab066, each pinned to half the cores. Turned down: first runs at the frozen head only (a surprise there would
  cost the measurement window). `--scale long` of the other suites is not run: `barriers` and `power` at that scale
  have never been run by anyone and their duration is unknown.
- **Decision rows added by me (04:03):** "Floor of an assertion without a condition" (replaces the row about two
  floors of `matrix`) and "When a torn write has landed", because the list of decisions found the two readings
  recorded in their requirement lines only.

## Rulings made 04:20-04:30 (host clock)

- **The verifiers' results** (`reports/verify-power.md`, `reports/verify-fixes.md`). Fault suites: 8 of 8 findings
  closed, each under a plant. The five other inspections: 28 of 33 closed, all 6 blocking ones among them; 3 judged
  by reading only; 2 not closed:
  - matrix N2 (no test holds that a missing golden fails the case; the code is right): had been missed when the
    matrix findings were ruled on. Goes to the matrix author now, as a test (due 04:50).
  - matrix N8 (`determinism` runs only the default topology): had been ruled "left and stated", but the design did
    not state it. Goes to the matrix author as one more case over `hostile-short` with `--partition 1,1,1`, on the
    condition that it stays small; otherwise a row in §13.2. Turned down: leaving both and stating them (there
    is time before the quiet phase, and both are in one lane).
- **PROOF-821 [reading], the verifier's question:** the preparation of a stream is not a case. A panic there still
  ends `attack` with exit 101; an error there fails the stream's cases. The line holds as written; the difference
  is a row of §13.2 and stays in B-061 (mitigated). Turned down: wrapping the preparation tonight (one more change
  to `matrix` after its verification).
- **The verifier's other question:** a finding "no mutant for this defect" is answered by the row of §13.2 that
  says which known defects have no mutant. The list of mutants is a sample that the suite must kill, not a register
  of every defect ever planted. Turned down: adding the two mutants tonight (each needs a run of `attack mutants`,
  54 minutes, to show it is killed).
- **Four weak places the verifier showed are stated, not fixed** (rows of §13.2, mine): four panic guards without a
  test; the topology witness is a note beside the builder call; the test that `determinism` uses the pool reads the
  source text; the panic outside the cases.
- **An accident in the shared scratch folder:** one verifier's queue twice started the other's plant script, which
  overwrote a backup file in the other's copy and stopped. I compared that copy with its commit afterwards: equal
  (only its `runs/` directory is extra). No worktree and no engine file was touched (`git status` clean in all four).
- **Payments joined `cc/card-year` at 04:23** by fast-forward to 94db8ea, after the whole package passed there from a
  forced rebuild (2,266 passed, 0 failed, 10 ignored). Both branches pushed.

## Rulings made 04:30-04:35 (host clock)

- **The last round (matrix N2 and N8, `34742a0`) is merged** on the author's report, my reading of the diff and my
  own run: `proof-matrix` 86 passed, `proof-evidence` 109 passed, and with a fallback for a missing golden planted by
  me the two new tests fail and the other 19 golden tests pass. `determinism` now has one case in three stages
  (`runs-agree:hostile-short:1,1,1`, PROOF-861) at every scale; a missing golden failing its cases is PROOF-860.
  Nobody else inspected this round; the report says so.
- **Freeze at 04:31: head `92e99d8`** on both branches, pushed. From here only `gym/card-year/RESULTS.md` changes.
  Turned down: waiting for the planned 04:45 to 04:55 (everything due was in).
- **Order of the end game:** whole package at the frozen head and the recorded attack runs side by side, each on half
  the cores; then the machine goes quiet for the measurement (January, then the year), `RESULTS.md` is committed, and
  the gate runs from a clean build with nothing beside it. Turned down: measuring first (the recorded runs would
  then run during the gate, which the kickoff wants quiet).
- **`attack kills --scale long` is recorded at the frozen head if it can start before about 04:55**; otherwise the
  dry run at 4fab066 stands, named as such.

## Rulings made 04:45-04:55 (host clock)

- **The long kill suite is recorded at the frozen head after all**, started 04:50 on twelve cores with nothing beside
  it: the recorded runs ended five minutes before the cut-off I had set, and a row at the final head is worth more
  than the eighteen minutes. It is stopped at 05:15 if it has not finished; the dry run at 4fab066 then stands.
  Turned down: running it without `--record` after the gate (the results file would then not show it); recording it
  after the gate (the head the gate ran on would no longer be the last one).
- **The whole package at the frozen head `92e99d8`: 2,269 passed, 0 failed, 10 ignored** (forced rebuild, mine).
- **A Decisions row for the reading of PROOF-821** (a panic while a suite prepares a stream belongs to no case) goes
  into the commit that adds `RESULTS.md`; the compiler of the decisions found that it stood only in §13.2. No test
  reads that table; the gate runs at the head that has the row.
- **One test still marked `#[ignore = "needs lane world-gen"]` is switched on** (`2c5434d`, side branch, 04:54): I
  found it in the list of ignored tests of the whole-package run. It passes; the claim it makes (the checker finds
  nothing in the generated stream with payments) is also held by a running test of the generator, so it is not
  a break. Turned down: leaving it for you (a mark that names a lane which landed hours ago misleads); an entry in
  `BREAKS.md` (nothing was let through).
- **The final head will be `92e99d8` + `2c5434d` + the commit of `RESULTS.md`.** Every recorded attack run and the
  measurement are of `92e99d8`; the two later commits change one test attribute, one row of a design table and the
  results file, and the gate runs at the final head.

## Rulings made 05:00-05:35 (host clock)

- **Measurement, 05:00 to 05:11, nothing else running, at `92e99d8`:** January three runs, the year one run, each
  timed run started at a one-minute load of at most 1.00 (no fallback to a higher bound was needed). `RESULTS.md`
  committed as `18e4c5e`, which is the final head of `cc/card-year` and `cc/card-year-pay`, pushed.
- **The gate at `18e4c5e`, 05:11 to 05:32, clean build, nothing else running: GREEN.** `cargo test --workspace` 2,891
  passed, 0 failed, 13 ignored (675 s); `cargo test -p nc-cli --features fault-inject` 42 passed, 0 failed, 1 ignored;
  the quickstart example exit 0; `cargo test -p nc-gym-card -p nc-gym-card-oracle` 2,270 passed, 0 failed, 9 ignored
  (502 s); `cargo publish --workspace --dry-run` exit 0. Logs in `scratch/gate-final/`. (The two time stamps of the
  summary are missing: my script was called by a relative path. Start and end are in `scratch/gate-final.out`.)
- **`main` moved at 05:32 by `git merge --ff-only cc/card-year` in `~/projects/nanocrick-main`** (58b6b62 → 18e4c5e;
  the worktree had no tracked change), and the Windows checkout's `refs/heads/main` by `fetch` and `update-ref` with
  the old value checked, as AGENTS.md describes. **Not pushed**: GitHub's `main` is 58b6b62. Turned down: leaving
  `main` where it was although the gate was green (the kickoff asks for that only when the gate is in doubt);
  pushing it (ruled 02:35).
- **The 55 minutes before the 06:27 cut-off go to two checks that change nothing in the repository:** the planted
  defects (`attack mutants`) run by me at the final head, because the only run so far was its author's at an older
  head; and `sim`, `power` and `barriers` at the scale `long`, which had never been run, each with a time limit.
  Neither is recorded in `RESULTS.md`: the repository stays at the head the gate saw. Turned down: starting area 4
  (stand-in), which could not get its attack tonight; recording the runs (a commit after the gate); ending early.

## Results of the last checks, 05:33-06:03 (host clock); nothing was recorded or committed

- `attack mutants` at `18e4c5e`, mine: passed; the unmutated copy passes, 52 of 52 mutants killed by the test each
  names, and for two of them the checker stays silent over a blind spot the design states. 1,484 s.
  `scratch/last/mutants.out`.
- `attack sim --scale long`: passed, 5,031 cases, 38 s. `attack power --scale long`: passed, 73,533 cases, 53,592
  power cuts landed, 71 s. First runs at that scale. `scratch/last/`.
- `attack barriers --scale long`: stopped by its limit after 1,637 s without a result (it prints at the end). It
  stays on the list of what was never attacked. The lives it had started ended by themselves; none was left.
- **06:07: one more try of `attack barriers --scale long`, on all sixteen cores, stopped at 07:00 at the latest**, not
  recorded. The first try had eight cores and 27 minutes. Turned down: ending now with the suite never finished,
  when the machine is free for an hour and the report needs one sentence changed either way.
- **06:50: `attack barriers --scale long` passed on the second try**: 21,477 cases, 0 failed; 2,172 kills inside a
  commit, 21,477 inside a restore, 19,302 torn writes; digest, epochs, survivor and resume offset as predicted in
  every case; 2,626 s on sixteen cores. `scratch/last/barriers-long2.out`. Not recorded in `RESULTS.md`; the report
  says so. The design's open question whether the full product fits the long tier has one data point: 44 minutes
  here.

## The morning session (24 December, from 07:20 CST; Julian awake: "go with the looser interpretation and get back to work", about three hours, spend freely, he may cut the session off at any time)

- **07:28: the ruling on `NC-CORE-RT-083` is written into the engine's requirement line, the runtime design's
  handler paragraph and its decisions table** (`96926b4` on `cc/card-year`): the rebuild rule for a handler's memory
  holds for the tables a run of its own pipeline produces. This is the one engine document changed; Julian decided it.
- **07:30: what "get back to work" is spent on, in the kickoff's order of priorities.** (1) Resilience: a red team of
  fifteen agents attacks the landed third from the outside, two agents write a third model in Python from the rules
  text, and seven lanes turn the list of what was never attacked into attacks. (2) Performance: the engine's
  whole-table rewrite after a tick (B-047) gets a proposal branch, walked through the arrow, and a measurement; the
  year at 10,000 accounts is run once. (3) Breadth: the late fee (the first part of area 6) is designed as rules
  version 3, and the five unbuilt areas that need Julian's choices get a decision sketch each.
  Turned down: starting area 4 (stand-in) as the landing order says, because its only source could not be opened and
  area 6's source (Regulation Z) is on disk and verified; building two areas at once in code, because the machine's
  sixteen threads are the limit, not the agents; fixing engine findings on the work branch (still Julian's to rule:
  the proposals stay on branches of their own, unmerged); the Workflow tool and lead agents that dispatch their own
  agents (unknown to me in this session, and a cut-off could come at any minute: agents that hand back to me one by
  one leave a state I can describe).
- **07:30: the landing order is departed from: area 6 before areas 4 and 5.** Recorded in the parent design when the
  late fee lands, not before.
- **07:31: effort of the agents.** The memory's rule stands (Opus at medium by default, high for design; Sonnet for
  what can be checked mechanically); "spend freely" is used for breadth and redundancy (two Python models, fifteen
  attackers, an inspector at every stop), not for higher effort everywhere, because the scarce thing is three hours.
- **07:32: `main` stays at `18e4c5e`.** With thirty agents on the machine no gate can be called quiet. Whatever lands
  this morning lands on `cc/card-year` and is pushed there; `main` moves only if a quiet gate can be run at the end.
- **07:45: every earlier rule holds for every agent**: ext4 only, synthetic data, no member-only documents, nothing
  pushed by an agent, no engine file changed on the work branch, the red team writes only under
  `~/projects/card-year-run/redteam/`.
- **07:47: two small readings, mine to make.** Lane `alloc`: the planted allocation that proves the counter can see
  one sits in the hundredth record, not the hundredth call (the smallest fixture has fewer than a hundred batches).
  Lane `oracle-year`: "more seeds of January" means the world `slice` (1,000 accounts), and `PROOF-234` stays as it
  is (a `slice` with its own seed is compared at the last barrier at scale `release`); comparing every barrier there
  would reword an inspected line for little.
- **07:50: five forks of the lane `oracle-year`, after its design inspection.** One image in memory besides the
  pipeline's own pair; the count of compared savepoints printed for every case; the required number of savepoints
  checked only for a case without a difference; the can-it-fail test runs a short stream in the fast tier; an epoch
  that only one of the two runs committed fails the case and is named. Each is the reading that is cheaper to change
  later; each gets a Decisions row in the proof design.

### Second part of the morning (from 08:49, after "you've got 2 more hours")

- **08:56: right behaviour for the red team's breaks** (B-073 to B-089), each written into the dispatch of its fix lane. The ones a
  reader might question: a refused command line leaves nothing at all, not even the lock file (two designs disagreed); `export` and
  `check` judge the last epoch the run recorded or refuse; a run hashes its ingress again before it prints a digest; the manifest gets
  a last line with its own SHA-256 and the run tag is computed from the bytes before it, so that no digest moves; a life counts as hung
  after a time without progress, not after a fixed time. Turned down: detecting a run directory that is moved away or a lock file that
  is removed by hand (misuse, named in the claims table); catching SIGXFSZ (it needs `unsafe`; it is a kill like any other).
- **08:57: forks of the attack lanes.** `kills-v2`: payment values are read after every kill, also when another check failed; "has
  finished" means reached END_OF_STREAM; aimed plans carry garbage tails like the other explicit plans; floors are measured once and
  written down; the first epoch is the first in barrier order. `io-errors`: a failed sync makes the effects pending then count as clean
  for every later sync, in the next process too (that is how Linux behaves), later writes sync normally; a failed sink sync means the
  epoch is not committed; two splits, not a product; kinds counted apart for the two sinks and the open modes. `barriers-v2`: version and
  partition counted separately; kinds of kill are whole, torn, torn header, during restore; the partition is the one a life was seen to
  use. `sim-v2`: crashes and tears counted apart; shares per rules version; four partitions only for a case with a single cut; the
  controls keep one partition per cut; the small payment stream is spread over several pages, or no torn slot write can show.
  `attacks-v2`: only the runs with planned kills count toward the shares; `dense` is left out of both sides; the check of resume points
  also holds with `--case`. `alloc`: a case that ends in an error still reports the allocations before it; both kinds of ignored TICK.
- **08:57: engine proposals.** `restore`: refuse every image of epoch 0 (the engine never writes one), not only those with offsets; it
  closes skipping and repeating and is the choice that can be relaxed later. `sinks`: a directory that cannot be synced fails the run;
  a sink whose sync failed refuses for good; the directory is resolved when the file is opened. A fourth proposal, `first-commit`, for
  the worst engine finding of the morning (both images can be lost), and a fifth, a decision document on the unsound safe API of the
  state table. None is merged by me.

### Rulings made at 09:06, not yet delivered (the usage limit stopped the agents)

- **fix-manifest** (report `reports/m-fix-manifest-A.md`, 7 blocking, 4 forks). F1: the hash line is checked first, so a damaged version
  digit is "damaged"; "unknown version" is said only when the hash is right. F2: `mutate` reads and judges its base first, then the target.
  F3: a dangling link named `ingress.manifest` counts as absent, so `CARD-E-STREAM-LOST` beside results. F4: the target is
  checked before `base/` or anything else is written. B1: each older reader refusal keeps a test whose manifest carries a *correct* hash line.
- **prop-restore** (report `reports/m-prop-restore-B.md`, 1 blocking, 1 fork). A foreign profile or slot count at epoch 0 stays
  `NC-E-SAVEPOINT-CONFIG` (78): the design and pin 1 stand, and line 097 is narrowed to an image that is otherwise valid for the host.
  The decision document adds that the JSONL and Parquet adapters cannot take the way out it offers.
- **fix-export** forks: a kill between installing an image and writing its line is refused, naming `run`; `report` follows `check`.
- **fix-limits** fork: (a), a closed standard output counts as `/dev/null` and §13.2 calls the claim false.
- **fix-files** fork: `--keep-images` with an unknown epoch of a mutated fixture may be refused after its stream is made; say so.
- **fix-life**: no fork; inspection A not finished.
- **fix-export**, after its inspection (11 blocking, 6 forks): sent 09:07. F1 `CARD-E-NOT-LAST` "records none"; F2 and B7 the last name is not
  followed, a link is replaced (`NC-CORE-STATE-046`); F3 `epochs.tsv` first (65); F4 header before memory (65); F5 like the engine (70); F6 refused
  (64); B11 `check` and `report` read `epochs.tsv` before and after the images and start over up to five times, then 75.
- 09:07: fix-manifest, fix-export and prop-restore have their rulings (sent); most agents survived the 429s and go on.
- **fix-life**, after its inspection (6 blocking, 3 forks): sent 09:09. One lock file per suite beside its scratch, inherited as standard input by
  every process the suite starts (B3, B4); any depth for lock files below a directory to be removed (B5, F1); `.before/` renamed before it is
  removed (B2); the old evidence returns only when nothing of the new case ran (F2); a life ends when its pipe closes (F3).
- **prop-sinks**, after its tests stop (0 blocking, 4 forks): sent 09:07. `truncate` after a failed `sync` refused; the error the engine returns
  today for a cut-off input stays; errors name the given path for the file and the resolved one for the directory; a lazy sink opens at first use.
- **kills-v2**: "reached END_OF_STREAM" = exit code 0 of the finishing life and an `epoch` line for the last barrier; `MEASURED` of `long` from the plans.
- **sound-table** (B-088): stays a decision document for Julian (`cc/m-prop-sound-table`, `ad75d41`); no code before a ruling, because each way
  breaks a public API that `murmuration` uses.
- **fix-files**, after its inspection (10 blocking, 4 forks): sent 09:12. A changed sink leaves a mark so that a second plain `run` refuses too
  (B1; the smaller way out is a row **False** in §13.2); the export is compared with the last commit (B2); loops are `NC-E-IO` only for inputs (B4);
  usage errors, then kinds, then locks, then contents (B9); `run` without a manifest beside leftovers refuses with `CARD-E-STREAM-LOST`.
- **oracle-year**, after its tests stop (2 blocking, 3 forks): sent 09:12. F1 both numbers named; F2 "2 x 61", not 122; F3 only the judged run counts.
- **fix-limits**, after its inspection (6 blocking, 3 forks): sent 09:16. Usage errors before the stdout check; limits before `--fresh` removes
  anything; the memory sum is a lower bound of the real need, so that no run that completes today is refused; a start at the exact thread limit can
  still fail and §13.2 says so.
- **late fee, engine and world leaves** (3 blocking, 1 fork): sent 09:16. A version 3 manifest always states both amounts (WORLD-360 stands,
  WIRE-143 reworded); "at most six statements before it"; the three "differ only in" lines also except the line `identity`.
- **tickdirty**: E (page marking) by the pages per commit and the times; the benchmark was stopped at 09:14 because C: was losing 3 GB a minute.
- **io-errors**, after its tests stop (2 blocking, 2 forks): sent 09:18. The third way into B-072 (a creation whose directory sync fails) is attacked
  as its own case; "does not show B-072" only when a valid savepoint exists; each case id is judged alone.
- **a6-pipe** started 09:17 in the reused worktree `nanocrick-m-a6-proof` (`cc/m-a6-pipe` from `1999de9`), agent a41c1fb8c1bfba407. It may not read the
  oracle or the Python models. **prop-sinks** STOP C `d433763`, inspector a4bf8a9d1fc8b1a81 -> `m-prop-sinks-C.md`.
- **barriers-v2** (tests stop: 2 blocking, 2 forks): sent 09:19. The observed resume offset counts and must equal the predicted survivor's; messages
  identify check and case, no exact text.
- **kills-v2** (tests stop: 3 blocking, 3 forks): sent 09:19. `long` uses the counts measured at `release` as floors; exit 0 without a `life` line is
  a failure of its own; 914 means the suite's verdict.
- **attacks-v2** (tests stop: 2 blocking, 2 forks): sent 09:20. As tested in both forks.
- **first-commit** (design stop: 5 blocking, 3 forks): sent 09:20. Every unknown target goes through a temporary file; `CommitStats::truncated` goes;
  "a later directory sync covers a failed one" is a named assumption.
- **late fee, proof leaf** (2 blocking, 3 forks): sent 09:20.
- The two Python models of version 3 agree on the first 40 random streams at every savepoint (9,237 files); 480 more running.
