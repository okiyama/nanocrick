# Blind reading B: mid-year-rule-specs.md (version 4), with rules-specs.md

Read: mid-year-rule-specs.md in full; rules-specs.md in part (the run parameter, record, check, AUTH, settlement-step, STMT-cycle and INV lines bearing on version 4, not all 552 text lines). Nothing else in that folder; no design, examples or source.

Counts: 10 divergences, 3 uncovered cases, 6 undefined terms or values.
Checked and matching: the WIRE-158 bytes and CRC 0x51D7F7C9 (recomputed with Python struct + zlib.crc32).
No fork found in the per-record limit rules (WIRE-148..161, AUTH-055..070, SETTLE-092..095, STMT-102..105) on tables a stream can produce.

## Divergences (most consequential first; "notice" is a guess)

### 1. SWITCH-011 against the definition of "early barrier" (SWITCH-001..005)
"Early" excludes only a LIMIT_SET "accepted with R = 4". SWITCH-011 refuses any E preceded by a category-6 record, "accepted or not".
Input: an R = 4 stream with one LIMIT_SET with primary_value 0 (rejected at both versions, WIRE-154), then CHECKPOINT 5.
Build 1: E = 5 is early, so the changed run is made and must equal the throughout run (SWITCH-003, 004).
Build 2: the program refuses, applies nothing (SWITCH-011).
The same input gets two required outcomes. A comparison that offers every early barrier then reads the refusal either as a failure or as "not an eligible E". Notice: medium (only hostile streams).

### 2. SWITCH-013: what was compared with the oracle
"the throughout run it uses shall have been compared with the independent oracle at every barrier and found equal."
Build 1: compare the tables at every barrier. Build 2: compare tables, egress and dead letters.
Input: a pipeline and oracle with equal tables but one different dead-letter byte. Build 1 reports passed, build 2 failed. SWITCH-012 names all three streams of bytes for changed against throughout only. Notice: low.

### 3. SWITCH-014..017: per stream or across the whole comparison
014..016 say "at least one ... in it"; 017 says "the comparison of changed runs over that stream".
Build 1: one comparison per stream, each must meet 014, 015 and 016. Build 2: one comparison over several streams or seeds, coverage pooled.
Input: stream X has only the kill case (014), stream Y only the past-due barrier (016). Build 1 fails both, build 2 passes. Notice: medium.

### 4. WIRE-013 (amended to allow 4) on a changed run
"record the rules version that the run follows ... in a manifest as the value of its line rules_version". A changed run follows 3, then 4.
Build 1: the manifest says 4 throughout (the stream's R); the version applied is only an argument. Build 2: the manifest says 3 during part 1 and is rewritten to 4 at E.
Input: any changed run; read the manifest after part 1. Build 2 also meets the text "a stream whose run parameter R is 4" (SWITCH-009..011) differently on a later invocation, which then finds 3. Notice: high (an implementer must pick at once).

### 5. SWITCH-016: one account or two, one hold meaning
"a barrier at which a hold is open that a later clearing releases, and at which an account has past_due = 1 and cycle_late_fee above 0".
Build 1: any account's hold. Build 2: the hold belongs to the past-due account.
Input: at E, account 0 has the open hold, account 1 is past due. Build 1 passes, build 2 fails. Notice: low.

### 6. SWITCH-014: which refusal counts
"then have refused a request of that account with code 5 in the same cycle".
Build 1: any code 5. Build 2: only a refusal because cycle_requests = request_limit (AUTH-063), which is what shows the count survived.
Input: limit 100; after E, request 5 is decided; kill and resume at the next barrier; request 4 then arrives and gets code 5 under AUTH-061 with count 1. Build 1 passes, build 2 fails. Notice: low.

### 7. SWITCH-018: the form of "epoch it resumed from" and "index of the first record"
Build 1: record index counted from 0 over all records, first life reports epoch 0. Build 2: counted from 1 (or data records only), first life omits the epoch.
Input: any changed run; the two reports differ. Notice: high.

### 8. SWITCH-009..011: "change no file of the run"
Which files are "of the run" is not said, nor what a refusal returns.
Build 1: exit non-zero, write nothing anywhere. Build 2: append the refusal to a log or report in the run directory (no existing data file changed).
Input: SWITCH-009's (R = 4 stream, R = 3, no barrier); compare the directory. Notice: low.

### 9. INV-039..044: what a violation is reported against
Base lines INV-003 and INV-017 name a slot; V26..V30 name none. INV-041 (V28) can fail on an APPROVAL slot or on a log entry.
Build 1: V28 at auth(a). Build 2: at approval(a, n).
Input: response 5 in approval(0, 3) with request_limit 0. Notice: low.

### 10. INV-044 with INV-045: V29 and V30 when their input is missing
"V29 needs also an earlier table, and V30 the ingress".
Build 1: the checker names V29 and V30 as skipped. Build 2: it does not name them.
Input: one R = 4 table and its parameters only. INV-035/038 show that "named as skipped" is observable, and no line says which applies here. Notice: medium.

## Cases no line covers
- AUTH-062/063 cover cycle_requests < and = request_limit, not >. Input: a table (a model started from one, as the introduction allows) with limit 2, count 3, n >= limit_next. One build refuses without counting, another counts. No stream produces it; the base's "Tables outside the rules" paragraph has no counterpart here.
- Changes of version other than 3 and 4 on an R = 4 stream, or 4 applied to part of an R = 3 stream (manifest says 3), which is what a real mid-year change would look like: no line says whether to refuse or run. SWITCH-009..011 speak only of an R = 4 stream applied with R = 3.
- Part 1 asked to stop at E when the run's last committed table is already past E, or part 2 given a table committed elsewhere than E or holding non-zero bytes 40..47: no refusal or reaction stated.

## Terms used without definition, values never stated
- "the runs N1 to N5" (SWITCH-017): defined only in the design. SWITCH-017 cannot be implemented from the lines. This is the one blocking item.
- "life" (SWITCH-018): a process between start and kill, or a part under one version? A killed and resumed part 2 is two lives in one reading, one part in the other.
- "the program that offers changed runs" and "the one that compares and reports them": not named; one program or two, and how E is given.
- "killed" (SWITCH-014): process kill, or a controlled stop.
- "a later clearing releases" / "open" (SWITCH-016): presumably APPROVAL.state 1 and a CLEARING after E; not said.
- "refuse": used in the base for refusing a run over its parameters (WIRE-009), here also for a program refusing a request to apply records, and for the limit refusing a card request.

## What I would have had to ask before starting
1. What are N1 to N5, and is the comparison one per stream or one over a set?
2. Is a barrier after a rejected LIMIT_SET an eligible E?
3. What does the manifest of a changed run say, and what exactly does the report list per life?
