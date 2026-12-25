# Blind reading A of `mid-year-rule-specs.md` (version 4)

Read: `mid-year-rule-specs.md` in full; `rules-specs.md` except the worked examples of the late fee (SETTLE-077 to 090, STMT-065 to 101), of which only the run parameters were read. Nothing else in that folder. Line ids omit the prefix `NC-GYM-CARD-RULES-`.

**Counts: 12 forks (4 high, 5 medium, 3 low), 6 uncovered cases, 5 undefined terms or values.**
The WIRE, AUTH and SETTLE lines gave none. One fork is in STMT (F10), one in INV (F9); the rest are in SWITCH and in what a run with two versions records about itself.

Checked by computation: the known-answer record of WIRE-158 decodes to the stated fields, and its CRC is `0x51D7F7C9`.

"Noticed?" is a guess in every case.

## Forks

### High

**F1. SWITCH-017: the runs N1 to N5, and whether they must be made.** "If one of the runs N1 to N5 of `mid-year-rule-design.md` §8.1 equals the throughout run, then the comparison ... shall be reported as failed."
- The runs are defined only in the design. From the specs alone the line cannot be built.
- Build 1: the comparison must make all five; one that was not made prevents a pass. Build 2: a run that was not made does not equal anything, so the condition is false and the comparison passes.
- "Equals" also forks: equal in all tables, egress and dead letters (build 1), or in any one of them (build 2).
- Input: a comparison that makes no N run. Build 1 does not pass, build 2 passes. Second input: an N run with the same egress but one different table byte. Build 1 is content, build 2 reports failure.
- Noticed? The missing definition at once; the vacuous pass probably not.

**F2. SWITCH-014 to 016: the result when the stream cannot supply the case.** "When a comparison ... is reported as passed, at least one `E` in it shall be a barrier at which ..."
- Build 1: report "failed" when no such `E` or kill exists. Build 2: report a third result (incomplete), with another exit code. Build 3: treat the lines as duties on whoever picks the stream, and report "passed".
- Input: `START_DAY = 21,184`, `DAYS = 31`, every account with cycle day 28. The due day lies at least 21 days after the cut, so outside the range, and `past_due` is never 1. Every byte comparison is equal. Also any stream with `LATE_FEE_FIRST = 0` and no earlier fee: `cycle_late_fee` is never above 0.
- Noticed? Likely, on the first short stream; the three builds would still differ.

**F3. SWITCH-011 against the definition of *early barrier*, SWITCH-003 and SWITCH-006.** The definition counts only a `LIMIT_SET` "accepted with `R = 4`"; SWITCH-011 counts a record with `category_code` 6 "accepted or not".
- Input: a `LIMIT_SET` with `primary_value = 0` (dead-lettered under both versions), then CHECKPOINT 50, then a request to run with `R = 3` up to 50.
- Build 1: 50 is an early barrier, so the changed run is offered and must equal the throughout run (SWITCH-003). Build 2: refuse (SWITCH-011).
- The two bind different programs, so both can hold, but no line says the refusal is deliberately wider, and a test that walks "every early barrier" through the program fails at 50.
- Noticed? Only with a rejected `LIMIT_SET` in the test stream.

**F4. SWITCH-009 to 011 and WIRE-013: which version a changed run records.** WIRE-013 (at `R = 4`): a program records "the rules version that the run follows, the run parameter `R`", in a manifest as `rules_version`. A changed run follows two.
- Build 1: the run's manifest says 4 throughout and the version of each life is kept only in the report (SWITCH-018). Build 2: the first part's manifest says 3 and is rewritten to 4 at `E`.
- Input: any changed run, killed in its first part and resumed without naming a version. Build 1 resumes with 4, build 2 with 3. SWITCH-007 asks for "the version of that part" but not where that version is stored or who supplies it. Under build 1 a first part resumed without a version runs past `E`.
- Noticed? Yes, while writing the resume path; the choice would be private.

### Medium

**F5. SWITCH-018: "the epoch it resumed from and the index of the first record it applied".**
- Index: 0-based or 1-based; position in the stream or `sequence_id`. First life: epoch 0, or "none".
- Input: a stream whose record at position 0 has `sequence_id` 1, changed at the CHECKPOINT at position 9 with `sequence_id` 10. The second life reports 10 (0-based position), 11 (1-based position, or `sequence_id`).
- Noticed? Not until two reports are compared.

**F6. SWITCH-013: what "compared with the independent oracle at every barrier and found equal" covers.**
- Build 1: tables only, as "at every barrier" suggests. Build 2: tables, egress and dead letters, as SWITCH-012 says for the other comparison.
- Input: a pipeline that writes a wrong `record_crc32` into every egress record, in the throughout and the changed run alike. Build 1 passes, build 2 fails.
- Noticed? Probably not.

**F7. SWITCH-012 to 016: how many barriers `E` a comparison tries.** SWITCH-001 to 005 speak of "every early barrier"/"an early barrier"; SWITCH-014 to 016 ask for "at least one".
- Build 1: one changed run for each early barrier. Build 2: two or three chosen `E` that satisfy 014 to 016.
- Input: a defect that shows only when `E` is the first CHECKPOINT, before any TICK. Build 1 fails, build 2 passes.
- Noticed? Yes; run time would push towards build 2.

**F8. SWITCH-014: "killed after a barrier".** SWITCH-007 says "stopped at any point".
- Build 1: the process is killed (no orderly shutdown) while applying records beyond the barrier. Build 2: the run is told to stop at the barrier and is resumed there.
- Input: a run stopped in an orderly way exactly at the barrier. Build 2 counts it, build 1 does not. Build 2 never tests that outputs written after the barrier are cut back.
- Noticed? Perhaps.

**F9. INV-044, INV-045: the version a checker uses at the barriers of a first part.** Both lines depend on `R`; the tables up to and including `E` were made with 3 in a run whose stream says 4.
- Build 1: judge them with `R = 4`, naming V26 to V28. Build 2: judge them with `R = 3`, naming none of V26 to V30.
- Input: the table at `E` with byte 40 of an AUTH slot corrupted to 1. Build 1 reports nothing (V26 to V28 hold for `request_limit = 1` and zero counts); build 2 reports V13.
- Noticed? Probably not. It matters: this is the one place where the choice hides a corruption that SWITCH-002 forbids.

### Low

**F10. STMT-104 against AUTH-060 and AUTH-061.** "shall count an `AUTH_DECIDE` record that stands before the effective TICK ... for the cycle that this step closes". Read alone, every request is counted.
- Input: requests 0 and 1, then `LIMIT_SET` with limit 2, then request 2, all in one cycle. Build 1 (AUTH-060): request 2 is within the limit, `cycle_requests = 1`. Build 2 (STMT-104 alone): two are already counted, code 5.
- AUTH-059 to 063 and INV-043 settle it for build 1. "A record that the limit test counts" would close it.
- Noticed? Yes, by reading AUTH.

**F11. SWITCH-011: "a data record (`status_flag = 0x01`) with `category_code` 6 stands, accepted or not".**
- Build 1: look at the raw bytes, so a record that fails its CRC or has `layout_id` 3 also counts. Build 2: only records that pass the host checks, as WIRE-153 to 157 all require before they speak of a `LIMIT_SET`.
- Input: an `AUTH_DECIDE` whose `category_code` byte was corrupted from 2 to 6 (CRC fails) before `E`. Build 1 refuses, build 2 runs.
- Noticed? Unlikely.

**F12. SWITCH-016: one account or two, and what "later" means.** "a hold is open that a later clearing releases, and at which an account has `past_due = 1` and `cycle_late_fee` above 0".
- Build 1: the hold may be any account's. Build 2: the hold and the mark belong to one account.
- "Later clearing": the CLEARING record stands after `E` (build 1), or it is settled after `E` though it was accepted before it, which a barrier that is not clean allows (build 2).
- Input: account 0 has an open hold, account 1 is past due with a fee. Build 1 counts this `E`, build 2 does not.
- Noticed? The first perhaps, the second no.

## Cases the lines do not cover

1. **Other version pairs.** SWITCH-009 to 011 speak only of a stream with `R = 4` applied with `R = 3`. A request to apply it with 1 or 2, or to apply a stream with `R = 3` with 4, has no stated outcome (refuse, or run).
2. **A stop barrier already passed.** The run has committed epoch 200 and is asked to go with `R = 3` up to epoch 100, an accepted CHECKPOINT with no `LIMIT_SET` before it. None of 009 to 011 applies: refuse, end at once with success, or go back to an earlier table.
3. **`cycle_requests > request_limit`.** AUTH-062 covers `<` and AUTH-063 covers `=`. No stream produces `>`, but the introduction allows a model to start from a table. With limit 2, count 3 and `n >= limit_next` no line says whether `limit_next` moves.
4. **The value of the limit is checked by no invariant.** INV-039 to 043 never tie `request_limit` to the `primary_value` of the first accepted `LIMIT_SET`, although V30 has the ingress. A pipeline that stores the limit plus 1 violates none of them, since V30 takes `request_limit` from the table it judges.
5. **The encoder and a bad `LIMIT_SET`.** WIRE-158 is one known answer. Whether the encoder refuses to encode a `LIMIT_SET` with `R = 3`, or with a limit of 0 or 65,536, is not said.
6. **How a refusal shows.** SWITCH-009 to 011 say "refuse ... and change no file of the run". No exit code or message, and nothing on whether a run directory that does not exist yet may be created. "To *refuse the run*" is defined by WIRE-009 for parameters only.

## Terms and values used without a definition here

- *N1 to N5* (SWITCH-017): in the design only. If one of them changes its version after an accepted `LIMIT_SET`, the program of SWITCH-011 must refuse to make it, and no line says what makes it instead.
- *Life* (SWITCH-018): presumably one process from start or resumption to stop or end.
- *Clean* (SWITCH-005, SWITCH-015): defined only inside INV-014 and INV-015 of the base. By that definition an accepted `LIMIT_SET` alone makes a barrier not clean.
- *Comparison of changed runs* (SWITCH-013 to 017): one stream, one invocation or one campaign.
- *Epoch* (SWITCH-010, SWITCH-018): SWITCH-010 implies the `sequence_id` of an accepted CHECKPOINT; no line defines it.

## What I would have asked before starting

1. What are the runs N1 to N5, must all five be made, and what makes one that SWITCH-011 refuses?
2. Where does a changed run store the version of each part, and which version does its manifest name and its checker use up to `E`?
3. What does a comparison report when its stream cannot supply the cases of SWITCH-014 to 016?
