# Rules version 21, card numbers resolved in front of the engine: for the inspector

Branch `cc/numbers-text`, base `cc/v12-text` at `ace46660`, head `98b5c0b0`, not pushed. The first round ended at `35c0a5a0`; what changed since is in "Fix round" at the end, and the sections before it describe the present state. Worktree `/home/julian/Projects/nanocrick-numbers-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/card-numbers/`. Source: `decisions/card-numbers.md` on `cc/sk-entry-limits` at `05fed9db`, a draft nobody but its author had read. Rulings: `out/card-numbers/RULINGS-CARD-NUMBERS.md`.

Read in this order: `rules/card-numbers-design.md` (§2, §4.1, §5, §6.4); `rules/card-numbers-examples.md` (N02, N05, N07 to N11, N15 to N19, N23); `rules/card-numbers-specs.md`; `decisions/card-numbers.md`; then engine §13, world §17, proof §19.

## Can it be done outside the engine?

**Yes, all four points.** Read in the code; nothing was compiled or run. Places are in design §2.

| Question | Where |
|---|---|
| Resolve before the slot is taken | `crates/nanocrick-core/src/pipeline/exec.rs:333` (the source is pulled), `:355` (validation); the slot at `pipeline/mod.rs:331-347`; the public trait `Source` at `:377` |
| On disk before the pull that ends with a CHECKPOINT returns | The wrapper writes and syncs inside `pull`. The precedent is `crates/nanocrick-ingress/src/engine.rs:310-325` |
| The committed length | `exec.rs:380` asks `sidecar_offset()`; it becomes `slab_write_offset` of the header (`:512`, `savepoint.rs:326`, `:643`) |
| The cut at a restart | `exec.rs:699-701`: ingress check, sinks, then `restore_sidecar(length)`, with 0 on a fresh start |

**One name outside the allotment:** the error `CARD-E-NUMBERS` (65), for a list file that is not what the savepoint counts. No existing name says it.

## The point the coordinator has to decide

`decisions/card-numbers.md` states both readings, *build it* and *check only*, with their costs. The text is written for *build it*. If *check only* is taken, nothing else in the tree stands on version 21: leave the branch out, and keep the sentence "the pipeline checks that a number belongs to the account and never finds an account by a number".

## What was run

Python 3, in the worktree, on the committed files or on files that differ from them in nothing the check reads. All runs ended before the suspend of 30 December, 21:43, or began after that of 31 December, 11:15. The model of kills, the mutation kinds and the misreadings ran before VN5 got its last condition, on dead letters with reason 11; that condition can only add reports, `compare` ran again after it without one, and "a damaged request is resolved", which it is made for, was judged again.

| Command (in `gym/card-year/third-model/card-numbers/`) | Result |
|---|---|
| `numbers_check.py examples` | both models equal the hand-worked values on 23 of 23 examples, 484 values each |
| `numbers_check.py raised` | 280 numbers and words of the results changed and 220 rows deleted, one at a time: 0 not noticed |
| `numbers_check.py compare 60`, `compare 200 60` | 260 streams, 48,305 records, 12,194 requests of which 3,003 find no account and 1,430 are rejected with their account, 5,913 barriers; 23,652 restarts and 3,840 damaged files: 0 differences between the models, 0 violations, judged in one life and with a restart at every barrier. The 240 streams at 21 agree with their twins at version 12 |
| `numbers_check.py misreadings 14`, in three parts | 59 misreadings, each shows on a stream and breaks an example |
| `numbers_check.py twelve` | 34 examples of version 12 at 21, both models alike; 8 come out otherwise |
| `numbers_check.py bits`, `planted` | 768 changed bits, each start refused; 11 judgements of a changed file or image as proof §19.6 says |
| `numbers_check.py write 40`, `vectors` | 40 numbers and 40 vectors with 3,301 records, 0 differences |
| `numbers_kills.py 6` | 9 streams, 19,329 runs with a kill or a power cut at each step and at pairs of steps: 0 wrong. 15 planted defects of the resolver, each shows |
| `numbers_world.py` | `resolved`: 3,922 records, 1,504 requests, 149 of them without an account, 107 refused for their value, 512 dead letters, 63 entries, 47 behind the first commit. Every line of the floor is met. Without early requests and without use of numbers it has the records of version 12 but for numbers and accounts. The kinds 76 to 93 act as world §17.6 says, 12 targets each |
| `numbers_mutations.py 40` | all 93 kinds, 3,265 applications, 0 that do not break what is named; `resolved` itself breaks none of W2 to W24 |
| `numbers_docs.py lines` | 3,352 lines, 178 of version 21: ids unique, every cited id and section exists, every new id cited by a design document, all `[ ]`, one "shall" each, no network named; 18 lines end at version 20 and say so |
| `numbers_docs.py facts`, `planted` | 140 numbers and names at 92 places, worked out from code and runs, agree; each changed by one is noticed; the 59 mutant rows of proof §19.8 name an example that breaks |
| `tokens_docs.py`, `front_docs.py`, `standin_docs.py`, each `lines` and `facts` | ok. Three patterns of `tokens_docs.py` read the changed sentences; they belong to this branch alone |
| A separate comparison of all lines with the base | 3,174 old lines: none gone, no marker changed, 133 with changed words, all in the table at the end |

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. By search, two tests read a document I changed: `tests/proof-errors.rs:164` (the table of defective subjects in proof §6.6) and `tests/proof-core/versions.rs:606` (world lines that name the scale `release`). I compared both passages with the base: equal. Please run `proof-core` and `proof-errors`.

## Claims to check

1. **Every order of entry, record, commit, kill and restart** (design §6.4) ends in one of two states: the file is cut to the committed length, or the start is refused.
2. **A file that was not cut shows in one way only**: a request that stands before the creation of its number is approved after the restart (N15). In 12 streams it showed on one, the one made for it. Hence `numbers-aimed`, `N15-aimed` and the third count of proof §19.2.
3. **Resolver and `card.edge` cannot disagree** (design §4.1): one function, of the record and the run constants alone, behind the engine's own checks in both.
4. **The twin** (design §7.1): behind the resolver, version 21 is version 12 on the record that says the same there. Both models hold it at every barrier.
5. **`domain_id` becomes 0 on every request that finds no account.** Without it `card.edge` could not tell a request that named its account from a resolved one.
6. **An end settles its place.** Otherwise a restart would find it free, and a later issue would bind a number that the account does not know (N05).
7. **The wrapper for addressed approvals stands outside the resolver** (engine §13.1). Inside, it would read 0 on every record leg and no approval would ever be found due.
8. **The bounded `[x]` lines** are `SETTLE-078`, `RUN-069`, `RUN-121`, `RUN-129`, `PROOF-050`, `PROOF-083`, `PROOF-088`, `PROOF-435` and `WIRE-083`. Each stays true for the code that is there.
9. **Two images.** A restart from the older one cuts to the shorter length.

## The four settled things that are opened again

| Statement | Where the old one stands | Now |
|---|---|---|
| The wrapper returns records unchanged | `SETTLE-078` | ends at version 20; `SETTLE-095`, `-096` |
| Nothing outside the table matters | `engine-design.md` §1 | one exception named there |
| Egress and dead letters repeat the input | `rules-design.md` §3.5 | the resolved record from 21 on, named there |
| A `CREDENTIAL` is judged once | no sentence said so; `OPS-126` implies it | `OPS-140`, `-143` |

## What no check sees

Design §9. In short: a clearing, payment or advice under a wrong account; who created a number; a creation that is missing; how often a number was tried; two accounts given one number, of which the first keeps it.

**Misreadings that VN1 to VN6 pass**, 10 of 59 (the comparison of the models shows each): the record leg goes to the account's own slot; the value is judged on the record as it came; a request with a wrong value is answered with 8; a refused request is a dead letter only while the issuer answers; the card's own number is a token. These five are for the older invariants on resolved records. A short file is taken as it is; a missing file is an empty one; the checksum is not looked at; the last four bytes of an entry are not looked at. These four are for the start to refuse (N17). Version 12 reads drawn numbers, which only the comparison of 12 and 21 can see. Each was judged on at most the first four streams that show it. The words "VN1 to VN6 miss it" in proof §19.8 speak of the named example alone and are not worked out for the examples that are tables.

A missing sync shows only in a model of a power cut, never by a kill.

## Changed against the source, and why

- **An end leaves an entry without a number**, and so does a creation whose number is taken. The draft had the first and was silent on what the entry holds.
- **The checksum covers `RUN_TAG` and the entry's place.** Over the entry alone, exchanged entries and the file of another run would pass.
- **`restore_sidecar` comes after the engine has pulled one record** to compare it with the image. The draft said "before the first record is asked for". Until then the resolver hands on and enters nothing, and `seek` drops what it holds.
- **The resolver holds back what stands behind a CHECKPOINT.** The draft took it from the engine's contract that nothing follows; the file source does not do that by itself.
- **The start refuses a bad file before it cuts a sink**, not only in the restore.
- **A request number of `N` or above** makes a request unresolved, whatever its number.
- **"14, among the values in rule 2.7.1"** is right. The nearer place is the section on declined purchases without a card, which forbids the merchant to send the same purchase again.
- The decision page is a decision, without questions, status or story.

### What reading outside sources changed

Read as text: the rules on transaction processing of one network, 9 June 2026: rule 2.7.1 and the section "Card-Not-Present Transaction Declines and Resubmissions"; Appendix C searched, the passages on tokens read. **Not opened:** the framework in which the networks describe tokens. Everything on the list, its file and its refusals is a house rule (HR-N1 to HR-N8). No PDF and no extract is in git.

## The worked examples of version 12

Played again at 21 with drawn numbers, both models: 34 played, 8 come out otherwise.

| Example | Why |
|---|---|
| T04, T05, T07, T09, T18, T28, T35 | a request by a number never issued, or not yet, is a dead letter where version 12 answered 9 |
| T27 | the one row with a second token that was never issued |

T34 has the same values, but its hole is closed: the card's own number can no longer be read off a virtual card (N10). T29, T36, T37, T39 and T40 are tables with forms of their own; N18, N19, N21 and N22 take their place. T38 is a version 10 stream.

## Numbers taken

`RULES-NUMBER` 001 to 050; `ENGINE-OPS` 140 to 143; `ENGINE-SETTLE` 095 to 109; `ENGINE-RUN` 245 to 260; `WORLD` 645 to 678; `PROOF` 1480 to 1538. World property W24, draw concerns 22 and 23, mutation kinds 85 to 93, defective subject D40, claim N1, HR-N1 to HR-N8, VN1 to VN6. From the allotment: rules version 21, `secondary_value` of `ACCOUNT_OPEN`, `numbers.bin`. No record kind, response code, slot kind, slot byte or run parameter. No number in `BREAKS.md`: no break was found.

## Meeting the neighbours

Every text branch conflicts with mine in the shared documents, and ids overlap (highest on each, 30 December, 18:25):

| Branch | WORLD | PROOF | SETTLE | RUN | W | kinds |
|---|---|---|---|---|---|---|
| `cc/v11-text` `78a76198` | 628 | 1460 | 099 | 246 | 25 | 82 |
| `cc/v14-text` `b065b5b5` | 696 | 1485 | 106 | 251 | 26 | 92 |
| `cc/v13-text` `c73777bb` | 604 | 1424 | 100 | 242 | 23 | 79 |
| `cc/v9-text` `c9e66137` | 623 | 1429 | 100 | 243 | 24 | 79 |
| `cc/v8-text` `0b46ff5a` | 603 | 1426 | 097 | 239 | 23 | 72 |
| `cc/acq-text` | 672 | 1478 | not looked at | | 25 | 89 |

The inspector counted the ids that stand in both, on the heads of 30 December, 19:26, before my fix round took 17 more:

| Branch | Ids in both | Also taken twice |
|---|---|---|
| `cc/entry-text` `8f05f75f` | 90: PROOF 46, WORLD 31, RUN 5, OPS 4, SETTLE 4 | mutation kinds 85 to 90; draw concerns 22 and 23; D40; sections engine §13, world §17, proof §19 |
| `cc/year-change-text` `14d2f2ed` | 9 RUN | |
| `cc/v13-text` `c73777bb` | 6 SETTLE | |
| `cc/standin2-text` `f0e62f16` | 3 SETTLE | |
| `cc/openings-text` `752a3bb9` | 2 SETTLE | |

What each has to settle with version 21 at the merge:

- **Accounts opened during the year:** an opening brings the card's own number wherever it stands.
- **An account that changes:** a number is never replaced. That is left out for good by the area.
- **Limits by the way a card was presented:** its counters read resolved records.
- **Acquirers:** has to say whether it stands in front of the resolver or behind it.
- **Any new record kind that names a request:** needs the rule of design §5.2 if it is to do so by number.
- **The message converter, outside the versions,** is the place for the layouts of real card numbers. Real card numbers are never used.

## Shared-file changes to revisit

All made by `shared_edits.py` and `edits.py` in this folder. New text stands in files of its own or in engine §13, world §17 and proof §19. Beside these:

- **Lists of versions** that ended with 12 end with 21, in the four leaves and the parent. A merge has to make them once more.
- `rules-design.md`: header, version table, §1, check 5, §3.5 (two sentences), the pointer to VN1 to VN6, §9, the pointers to examples and house rules, HR-23, HR-24, the row on card numbers in §12, the map, the references.
- `rules-specs.md`: a paragraph in the header, `WIRE-083`.
- `tokens-design.md`: §1, §2, §9, §12. `tokens-specs.md`: header and seven bounded lines (as before).
- `engine-design.md`: the bullet "Nothing outside the table matters", the source row and a paragraph in §2, a row in §5.3, plain files and a sentence in §5.4, the fresh start, a row in §5.6.
- `world-design.md`: §1, §5.1, §6.1, §7 (W24), the concerns, the kinds, §11.
- `proof-design.md`: the flag, the manifest reader, two rows of §18.5, one sentence of §18.1.
- `card-year-design.md`: one row and one paragraph.

## Forks taken, for Julian

The five of design §17, each with its case there. The first four can be judged without knowing the project.

1. **A second issue of one token with another number: the first counts, all year.** *To reverse:* moderate; the file needs entries that cancel others.
2. **An end that names another number of the same token still ends it.** *To reverse:* small, but an end could then be lost unseen.
3. **One number given to two accounts: the first keeps it**, and a purchase of 20.00 by the second holder is charged to the first (N07). *To reverse:* moderate; the program that rejects records does not see the list.
4. **A request with an unknown number uses nothing up and is not answered.** A real issuer answers "invalid card number". *To reverse:* large; a response code and a place for strangers. **The one I would ask a specialist about first.**
5. **A list file that is too short is refused, not rebuilt from the input.** *To reverse:* small; no result changes.

And the fork above them all: build it, or check only.

**Mid-year.** Refused in both directions (`RUN-253`, `-254`, `PROOF-1487`). Design §11 states the rule that would allow it: every open account gets the number that version 12 would compute. Nothing would judge it.

## Not verified

- No Rust was compiled or run. That a second `Storage` can be handed through `Wrappers` and `Seams` as engine §13.4 says is read from the signatures.
- **No cost was measured.** Design §12 says what to measure.
- The counts of the generated set come from a Python model of the generator. Digests are pinned by the builders.
- The kill model (`numbers_kills.py`) is a model of the engine's loop, written from its code. It says nothing about the engine itself.
- W1, which is about the bytes of the generator itself, was judged by no program.
- The branches of the neighbours were searched for numbers, not read.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range up to 4, used as one in `src/run/inputs.rs:49`, `:55`, `:72` and `src/wire/plan.rs:245`.
- `src/run/assemble.rs:16`: `Seams` gets a fifth field. It is built in `src/run/start.rs:56`, `src/proof/memory.rs:137`, `power.rs:241`, `errors.rs:81`, `sim/runner.rs:231`, `compare/worlds.rs:207`, `engine_attacks/sides.rs:236`, `measure/seams.rs:127`, `src/run/assemble_tests.rs:178`, `src/proof/compare/worlds/tests.rs:92`, `tests/run-assemble.rs:365` and `:626`, `tests/settle/index.rs:620`, `tests/settle/expiry.rs:282`, `tests/settle/fees.rs:364`, `tests/run-start.rs:406`, `tests/limits.rs:260`.
- `src/run/assemble/addressed.rs`: stays the outer wrapper.
- `src/proof/probe.rs`: takes a read at offset 0 for a savepoint header; the restore gets up to five calls more. `src/proof/probe/tests.rs:252`, `:372`, `:689`, `:771` and `tests/proof-schedule.rs:568` count restore calls and must stay as they are below version 21.
- `src/proof/power.rs`: compares the order of calls over all files; it has to be compared per file.
- `src/proof/scale.rs`, `src/proof/epochs.rs` (two fields), the digest of a run (one line).

## Faults of the checking programs, found and mended

The rules and both models agreed each time.

- N09 in its first form let the wrong number lead to an account of another issuer and expected a refusal of the value. Both models said code 4, no route, and were right. The example has both rows now.
- The table of planted entries expected VN2 alone for a changed byte; VN1 and VN4 see it as well.
- One planted kill defect, "new entries go to the end of the file", is the right program: the file has been cut by then. It was taken out.
- Three misreadings about creations showed on no stream. The stream `forms` was made for them, and for two more about the form of a request.
- The mutation `number_given_twice` gave the number to an account whose place was settled, and nothing changed. World §17.6 now asks for a free place.

## Fix round

Answers `out/card-numbers/text-inspect/INSPECT.md`. Each finding was checked against the text and the code before it was taken. The sections above describe the state after this round.

### The coordinator's points

**1. B1, the kinds 1 to 75: taken.** World §17.6 has two tables. The first gives each of the 75 one of four readings; the second gives target, edit and "Breaks" for those that differ. `WORLD-676` binds them, and the exceptions table of the part names `WORLD-151` and the lines of the kinds.

| Reading | Kinds |
|---|---|
| holds as written | 1 to 4, 6 to 13, 21 to 30, 32 to 52, 54 to 60, 62 to 64 |
| reworded | 5, 14 to 20, 31, 53, 61, 65 to 75 |
| cannot occur | none: 17, 18, 20 and 61 cannot be made as version 12 writes them, and can with the new reading |

`numbers_mutations.py` is new: a judge of W2 to W24 for a version 21 stream, and all 93 kinds. On `resolved`: **2,599 applications of the kinds 1 to 75 on up to 40 targets each, and 2,599 break every property that their row names** (kind 68 names none and breaks none); with 76 to 93 it is 3,265 of 3,265. `hostile-resolved` finds a target for each of the 93 (`WORLD-677`).

*Found by it:* my generator gave early requests category 5411 whatever the merchant, so `resolved` broke W13. The world text says now that they have the merchant's own category.

**2. B2, B3, B4: taken.**

- *B2.* `RUN-121` ends at 20; `RUN-256` gives the order `source`, `egress`, `dlq`, `storage`, `storage`, `tick`. Engine §5.1 has the sentence.
- *B3.* `RUN-069` and `-129` end at 20; `RUN-257` is the counterpart.
- *B4.* `PROOF-1535` puts `numbers.bin` into the lists of `PROOF-058`, `-063` and `-983` to `-985`; `WORLD-678` makes it a result entry at every version, since a directory without a manifest does not say its own. `PROOF-1484` lost its half sentence on `--fresh`.

*Siblings searched for:*

| Asked | Lines read, and what became of them |
|---|---|
| Which lines list the names of a run directory? | `RUN-044` (now with `-259`), `-045` (`-258`), `-160` (`-247`), `-112` (`-248`), `-161` (`-259`), `-162` (`-249`), `-142` (`-250`), `-170`, `-171`, `-173`, `-174` (`-249`, `-260`); `RUN-065` to `-067`, `-113`, `-116`, `-119`, `-123` to `-125`, `-193`, `-194` hold. `PROOF-058`, `-063`, `-983` to `-985`, and `-733`, `-997`, `-998` through them (`-1535`); `-1013`, `-1014`, `-1154` (`-1536`); `-474` (`-1486`); `-354` (`-1517`); `-937`, `-945`, `-947` (`-1518`); `-069`, `-219`, `-291`, `-314`, `-316`, `-321`, `-349`, `-502`, `-562`, `-700`, `-926`, `-1114` hold. `WORLD-328` to `-330` (`-678`) |
| Which count wrappers or calls? | `RUN-121` (`-256`); `RUN-012`, `-016`, `-017`, `-070`, `-117` to `-120`, `-122`, `-128`, `-133` hold; "the four seams" in the proof (five, said in the header of the part); `PROOF-435` ends at 20 (`-1537`); `-846` (`-1517`); `-078`, `-089`, `-159`, `-163` hold |
| Which say that a record leaves the source unchanged? | `SETTLE-078`, `RUN-069`, `-129`, all bounded; `RUN-128`, `WIRE-088`, `-092` hold, read on the resolved record |
| Which say how many dead letters a good stream has? (asked after point 7a) | `WORLD-053` to `-055` (`-662`), `PROOF-050` ends at 20 (`-1538`). **Missing in the first round:** `run` would have expected 0 |

**3. The record index after a restart: taken.** `SETTLE-108`, engine §13.3, rules design §6.3, and N16, whose file row names the record behind the restart.

**4. The five wrong rows: taken.** `judged` plays each stream in one life and once more with a restart after every accepted CHECKPOINT, with the file as the next barrier will leave it and half an entry behind that. It needs both: with restarts alone "an end takes the number out of the list" stays hidden. The table of mutants marks a row now only where neither shows it.

**5. The five faults: each is planted as a misreading now, and shown by a stream and an example.**

| Fault | Shown by | What kept it away |
|---|---|---|
| issuer read modulo 100 | N19, stream `wide` | no more than 4 issuers anywhere |
| low 32 bits of a number compared | N18, streams `wide` and drawn ones | digits were drawn, and two such numbers meet once in 2^32 |
| places of accounts seven apart mixed up | N23, `wide` | 9 accounts at most, and never two of them with creations of one class where it matters |
| an opening settles the next account above 9 | N23, `wide` | the same |
| a creation outside the year settles its place | N19, `ended first`, drawn ones | every creation was timed inside the year |

N23 has 160 accounts at 150 issuers. Drawing more accounts did not suffice: on 12 streams, nine of them drawn, two of the five showed on none. So `numbers_kills.py` has `wide`, a stream made for the five, and it stands in the pool of the misreadings and in `vectors.json`. A sixth was planted beside them, records counted from 0 after a restart.

**6. The rest.** Table below.

**7a. The changed front rule.** Read at `cc/fop-text` `6f4a22e4`, not merged. A leg refused for its presentation is a dead letter here too. **Which comes first:** the number. The resolver finds the account in front of the engine; `card.edge` computes the value from the resolved record. A request whose number is nobody's has no account to compute a value from, so it fails for its number whatever else is wrong. **Which reason:** 11 with operator index 0 in both cases. `domain_id` tells them apart: 0 when the number led nowhere, otherwise the account or its approval.

| Changed | How |
|---|---|
| `NUMBER-050`, new | a resolved leg that is refused is a dead letter with its account, and changes no slot |
| `NUMBER-023` | accepts a leg that is proven or claimed |
| Design §5.3 | the table in the order in which it is asked, a paragraph on that order, the sentence on another's number |
| Design §5.4, §7.2 (T09), §9, fork 4, §18 | the dead letter with an account; T09 is one in both versions; what the dead letters show |
| N09 | the first request is a dead letter, `decision_log` `0x410` where it was `0x418`; a second one while the issuer is silent |
| N18 | two rows that said "accepted" are dead letters with their account; three rows new |
| World §17.3, §17.4, §17.6 (kinds 19 and 79), `WORLD-662` | which dead letters the oracle may give; `requests_expected_declined` holds the refused ones |
| `PROOF-1538`, proof §19.1, §19.7 | the dead letters that `run` expects |
| Both models, the generator, three misreadings, `vectors.json`, the counts of `resolved` | played with the new rule at 21 |

**This branch stands on `ace46660`, where the tokens and front pages have the old rule, and contradicts them there** (`FRONT-024` to `-029`, `TOKEN-036`, `-039`, code 8). `cc/v12-text` `e80b6235` has the new one, so the joining settles it. My comparisons with version 12 play `Closed` in `numbers_a.py`, which is version 12's model with that one rule; after the joining it changes nothing and can go.

If the rule moves again: a changed *reason or place* of the dead letter touches `NUMBER-050`, §5.3, N09 and N18; a return to an *answer* touches everything in the table.

**7b. Where a kind's number is written.** Nothing was renumbered. World §8.3, §17.6 (both tables of the older kinds, the table of 85 to 93, the lists under them); `WORLD-670` to `-677`; `PROOF-1489`, `-1490`, proof §19.2 ("nine kinds"); `MUTATION_KINDS: [&str; 93]` in world §17.7. In Python: `KINDS`, `OLDER`, `targets_of`, `mutated`, `attacks` in `numbers_world.py`; `FIXED`, `OFFERS`, `targets`, `mutated`, `later`, `touched` in `numbers_mutations.py`; `facts` and `kinds` in `numbers_docs.py`. The same script has to move draw concerns 22 and 23 and defective subject D40.

### The inspector's findings that do not block

| No. | Done |
|---|---|
| 1 | taken, point 4 |
| 2, C2 and C3 | taken into VN5: `NUMBER-048`, `-049` |
| 2, C1 at the start | **refused.** C1 follows from VN2, which is judged at every barrier. At a start it could catch only a file and an image of two inputs with one `RUN_TAG`: anything cut, damaged or exchanged fails its length or a checksum first, and no other part of the start looks for that case (design §16) |
| 3 | taken, the design says what the line says |
| 4 | taken, `SETTLE-102`: read and check, then cut |
| 5 | taken, `NUMBER-027` defines the twin of every record whose own number is right, refused or not |
| 6 | taken as `RUN-258`. `RUN-045` is extended and not bounded: its order stays true, the new checks have places in it |
| 7, 8, 10, 11 | taken |
| 9 | true: the changed patterns of `tokens_docs.py` belong to this branch and must not be carried back alone |
| Checksums are not in the kill model | **refused there:** a kill or a power cut damages no byte that was synced, so no run of that model could show it. N17 and the 768 changed bits do |
| Places without a number forgotten at a restart | taken, a planted defect of the kill model now, shown by the stream `ended first` |
| 12 of 21 changed facts unnoticed | taken; see the replay below |
| Text silent: `assemble` without `start` | `SETTLE-109`: the resolver opens the file and never creates it; a missing one is `CARD-E-NUMBERS` |
| — the record index | point 3 |
| — `File: Send` | engine §13.4, §13.6 |
| — order of the start checks, place of the second `storage` | `RUN-258`, `-256` |

**Faults of the base,** named and not mended here: `OPS-080` against `-129`; `WORLD-509` against `-640`; W11 and a `CREDENTIAL` in a wrong slot (at 21, §17.5 says it); `PROOF-1462`; the paragraph on `CARD-E-MANIFEST`.

### The forks, both views

| Fork | The text | The inspector |
|---|---|---|
| 1. A second issue: the first counts | keep, as version 12 | keep; a specialist will object that a reissue normally replaces |
| 2. An end with another number ends the token | yes | defensible; half-way, a count of mismatches in the summary of a run. Design §17 names it as the middle way |
| 3. One number for two accounts: the first keeps it | yes, a house rule | cannot happen at a real issuer; to be read as an attack. Design §17 says so |
| 4. An unknown number uses nothing up | **no answer, the working reading** | right. An answer would need a place that remembers it, an operator that owns that place, response code 14, and an exception to V17. Design §17 lists the four |
| 5. A short file is refused | yes | right; rebuilding would hide a missing sync |

### What ran in this round

The table "What was run" above. The inspector's own planted errors, played again on the changed work:

| His program | Result |
|---|---|
| 15 changes in model A | 11 are noticed by examples, vectors or streams. Four are not, and none of the four is a fault: one never acts as it is written ("only the first unbound creation"), one writes the file only at a CHECKPOINT with a good CRC, and the engine commits no other, "resolves after the END" is harmless as he says, and "issuer modulo 100" is harmless in model A, which makes the number again with the full issuer. Planted in model B it shows (N19) |
| 14 changes in the kill model | 5 show. 4 show nothing and are harmless, the ones he calls so. 3 no longer fit the changed program; two of them are planted defects of mine now (the index, places without a number), the third (the checksum's place counts from the restart) I did not play again. One stops the program, and one needs a check that is not in that model |
| 22 changed facts in the documents | 3 no longer fit the text, one hit an older line with the same words; the other 18 are all reported |

### What was half-done at the stop

The work stopped at about 21:30 on 30 December. The changed front rule was in the models, the texts and one commit (`5bcffde6`). Not committed were the sharper VN5 and one sentence in engine §13; the table of mutants lacked the three new rows, and world §17.2 had the old count of records (3,919). The queued checks had all ended by 21:39, before the suspend. Finished on 31 December: these four, the checks that read them, and this page.

### Texts that became final since

- **Front page `7d730d73`, tokens `e80b6235`** (not merged). Both say what `NUMBER-050` says: one dead letter, reason 11, whether the number is good or not. **I cite none of the ids that are gone** (`TOKEN-036`, `-039`, `-074`, `-075`), compared by script. `TOKEN-009` now asks for "proven or claimed", as `NUMBER-023` does.
- **Entry limits `3282300a`: `card.network` drops an unproven request numbered `network_next + 16` or more.** It meets version 21 in these places:
  - *A request that finds no account* never reaches `card.network`, so it neither moves `network_next` nor is dropped. My early requests carry `N − 1` and are of this sort.
  - *The gap it leaves.* Sixteen lost requests in a row put the account's next claimed request out of reach. In `resolved` the furthest is 10 above `network_next`, so none is dropped there.
  - *Streams.* Two of the drawn ones (seeds 3 and 28) have one such request each. Seed 3 is within the 14 streams of the misreadings.
  - *Kind 18* moves a request 16 to 31 numbers up: an unproven one is dropped then. W10 breaks as before; what becomes of the request changes.
  - *`NUMBER-023` and VN5* hold: a dropped request is no dead letter. `NUMBER-004` compares with version 12, which has no such rule; at the joining the twin has to be one of the highest version below 21.

### For the builders, added

- `gym/card-year/src/proof/compare_cmd.rs:306-325`: `Taps::storage` panics at a second call. `src/run/options.rs:65`: the comment "once". `tests/run-start.rs`, about 1711 to 1724: asserts the calls.
- `src/proof/rundir.rs:176`, `:192` (`RESULT_FILES`, `RESULTS`), `src/run/start.rs:23` (`WRITTEN`), `:64`.
- `src/proof/compare.rs:692`; `src/proof/life.rs:223`; `src/proof/power.rs:235`; `src/proof/errors.rs:80`; `src/run/files.rs:23-25`.
- `src/world/request.rs:9`, `:60`: `MUTATION_KINDS`.
- Tests that count or name: `tests/proof-errors/starts.rs:19`, `tests/run-start.rs:1604-1687`, `tests/run-assemble.rs:628`, `tests/proof-core/directory.rs:152`, `:176`, `:269`, `tests/sync-calls.rs:70`, `:80`.
- `File: Send` on `Wrappers`, `start` and `assemble`. Whether the storage file of the probe is `Send` was not checked.

## Bounded and extended lines

Before and after, the changed words only. All markers are as they were.

### rules/rules-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-WIRE-124 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| RULES-WIRE-013 | [ ] | 6, 10 or ... or 12), in | 6, 10, 12 or ... or 21), in |
| RULES-WIRE-083 | [x] | check, has | check, has a `category_code` other than 1 where the run parameter `R` is 21 or higher, has |

### rules/tokens-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-TOKEN-005 | [ ] | 12 or higher, the | 12 to 20, the |
| RULES-TOKEN-007 | [ ] | 12 or higher, the | 12 to 20, the |
| RULES-TOKEN-008 | [ ] | 12 or higher, if | 12 to 20, if |
| RULES-TOKEN-009 | [ ] | 12 or higher, when | 12 to 20, when |
| RULES-TOKEN-010 | [ ] | 12 or higher, if | 12 to 20, if |
| RULES-TOKEN-013 | [ ] | 12 or higher, if | 12 to 20, if |
| RULES-TOKEN-045 | [ ] | 12 or higher, when | 12 to 20, when |

### engine/engine-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| ENGINE-SETTLE-078 | [x] | The source | Where `R` is 20 or lower, the source |
| ENGINE-RUN-144 | [x] | 6, 10 or ... or 12, `Options::apply_version` | 6, 10, 12 or ... or 21, `Options::apply_version` |
| ENGINE-RUN-145 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| ENGINE-RUN-146 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| ENGINE-RUN-148 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| ENGINE-RUN-036 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| ENGINE-RUN-069 | [x] | When the | Where `R` is 20 or lower, when the |
| ENGINE-RUN-121 | [x] | When every | Where `R` is 20 or lower, when every |
| ENGINE-RUN-129 | [x] | `start` | Where `R` is 20 or lower, `start` |
| ENGINE-OPS-126 | [ ] | 12 or higher, `card.edge` | 12 to 20, `card.edge` |
| ENGINE-OPS-130 | [ ] | 12 or higher, when | 12 to 20, when |
| ENGINE-OPS-134 | [ ] | 12 or higher, `card.limit` | 12 to 20, `card.limit` |

### world/world-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| WORLD-005 | [x] | §2.8, §15.1 or ... or §16.1 the | §2.8, §15.1, §16.1 or ... or §17.1 the |
| WORLD-243 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| WORLD-244 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 21, an |
| WORLD-303 | [x] | 6, 10 or ... or 12, and ... 6, 10 or ... or 12, and ... 6, 10 or ... or 12, and | 6, 10, 12 or ... or 21, and ... 6, 10, 12 or ... or 21, and ... 6, 10, 12 or ... or 21, and |
| WORLD-304 | [x] | 6, 10 and ... and 12 an | 6, 10, 12 and ... and 21 an |
| WORLD-305 | [x] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| WORLD-344 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 21, an |
| WORLD-345 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 21 parameters |
| WORLD-346 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 21 parameters |
| WORLD-374 | [x] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 21, an |
| WORLD-375 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 21 parameters |
| WORLD-376 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 21 parameters |
| WORLD-377 | [x] | 6, 10 or ... or 12 parameters | 6, 10, 12 or ... or 21 parameters |
| WORLD-409 | [ ] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 21, an |
| WORLD-410 | [ ] | 6, 10 or ... or 12 have | 6, 10, 12 or ... or 21 have |
| WORLD-411 | [ ] | 6, 10 or ... or 12 have | 6, 10, 12 or ... or 21 have |
| WORLD-412 | [ ] | 6, 10 or ... or 12 whose | 6, 10, 12 or ... or 21 whose |
| WORLD-469 | [ ] | 6, 10 and ... and 12, an | 6, 10, 12 and ... and 21, an |
| WORLD-085 | [x] | 6, 10 or ... or 12), or | 6, 10, 12 or ... or 21), or |
| WORLD-088 | [x] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 21, and |
| WORLD-273 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-276 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-278 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 21 has |
| WORLD-279 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 21 lacks |
| WORLD-358 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-359 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 21 has |
| WORLD-360 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 21 lacks |
| WORLD-361 | [x] | 6, 10 or ... or 12 manifest | 6, 10, 12 or ... or 21 manifest |
| WORLD-381 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-382 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-383 | [x] | 6, 10 and ... and 12 has | 6, 10, 12 and ... and 21 has |
| WORLD-384 | [x] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 21 lacks |
| WORLD-385 | [x] | 6, 10 or ... or 12 manifest | 6, 10, 12 or ... or 21 manifest |
| WORLD-423 | [ ] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-424 | [ ] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-425 | [ ] | 6, 10 nor ... nor 12 has | 6, 10, 12 nor ... nor 21 has |
| WORLD-426 | [ ] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 21 lacks |
| WORLD-427 | [ ] | 6, 10 or ... or 12 has | 6, 10, 12 or ... or 21 has |
| WORLD-429 | [ ] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 21, and |
| WORLD-499 | [ ] | 6, 10 nor ... nor 12 has | 6, 10, 12 nor ... nor 21 has |
| WORLD-500 | [ ] | 6, 10 or ... or 12 lacks | 6, 10, 12 or ... or 21 lacks |
| WORLD-503 | [ ] | 6, 10 or ... or 12, and | 6, 10, 12 or ... or 21, and |
| WORLD-280 | [x] | 6, 10 and ... and 12 and | 6, 10, 12 and ... and 21 and |
| WORLD-313 | [x] | 6, 10 and ... and 12. | 6, 10, 12 and ... and 21. |
| WORLD-325 | [x] | 6, 10 or ... or 12, then | 6, 10, 12 or ... or 21, then |
| WORLD-109 | [x] | 6, 10 or ... or 12, W21 ... 6, 10 or ... or 12, W22 ... is 10 or ... or 12 and W23 ... is 12, that | 6, 10, 12 or ... or 21, W21 ... 6, 10, 12 or ... or 21, W22 ... is 10, 12 or ... or 21, W23 ... is 12 or 21 and W24 where it is 21, that |
| WORLD-113 | [x] | 6, 10 nor ... nor 12, if | 6, 10, 12 nor ... nor 21, if |
| WORLD-121 | [x] | 6, 10 nor ... nor 12, if | 6, 10, 12 nor ... nor 21, if |
| WORLD-128 | [x] | 6, 10 nor ... nor 12, if, | 6, 10, 12 nor ... nor 21, if, |
| WORLD-223 | [x] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 21, `world::check` |
| WORLD-225 | [x] | 6, 10 nor ... nor 12, when | 6, 10, 12 nor ... nor 21, when |
| WORLD-281 | [x] | 6, 10 or ... or 12 is | 6, 10, 12 or ... or 21 is |
| WORLD-282 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-283 | [x] | 6, 10 or ... or 12, the | 6, 10, 12 or ... or 21, the |
| WORLD-284 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 21, a |
| WORLD-285 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 21, a |
| WORLD-286 | [x] | 6, 10 and ... and 12, `world::check` | 6, 10, 12 and ... and 21, `world::check` |
| WORLD-388 | [x] | 6, 10 or ... or 12, a | 6, 10, 12 or ... or 21, a |
| WORLD-389 | [x] | 6, 10 and ... and 12, where | 6, 10, 12 and ... and 21, where |
| WORLD-437 | [ ] | 6, 10 or ... or 12, if | 6, 10, 12 or ... or 21, if |
| WORLD-438 | [ ] | 6, 10 or ... or 12, if | 6, 10, 12 or ... or 21, if |
| WORLD-439 | [ ] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 21, `world::check` |
| WORLD-515 | [ ] | 6, 10 nor ... nor 12, `world::check` | 6, 10, 12 nor ... nor 21, `world::check` |
| WORLD-312 | [x] | 6, 10 and ... and 12, `world::check` | 6, 10, 12 and ... and 21, `world::check` |
| WORLD-132 | [x] | 6, 10 and ... and 12, or | 6, 10, 12 and ... and 21, or |
| WORLD-150 | [x] | 6, 10 or ... or 12, `payments` | 6, 10, 12 or ... or 21, `payments` |
| WORLD-287 | [x] | 6, 10 and ... and 12, in | 6, 10, 12 and ... and 21, in |
| WORLD-289 | [x] | 6, 10 or ... or 12, `world::mutate` | 6, 10, 12 or ... or 21, `world::mutate` |
| WORLD-445 | [ ] | 6, 10 or ... or 12, `world::mutate` | 6, 10, 12 or ... or 21, `world::mutate` |
| WORLD-364 | [x] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 21 base |
| WORLD-394 | [x] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 21 base |
| WORLD-447 | [ ] | 6, 10 or ... or 12 base | 6, 10, 12 or ... or 21 base |
| WORLD-164 | [x] | at version 12) and | at versions 12 and 21) and |
| WORLD-191 | [x] | 6, 10 nor ... nor 12 and | 6, 10, 12 nor ... nor 21 and |
| WORLD-194 | [x] | 6, 10 or ... or 12, `payments` | 6, 10, 12 or ... or 21, `payments` |
| WORLD-539 | [ ] | than 10 and ... and 12, an | than 10, 12 and ... and 21, an |
| WORLD-540 | [ ] | version 10 or ... or 12 have | version 10, 12 or ... or 21 have |
| WORLD-541 | [ ] | version 10 or ... or 12 have | version 10, 12 or ... or 21 have |
| WORLD-542 | [ ] | version 10 or ... or 12 in | version 10, 12 or ... or 21 in |
| WORLD-569 | [ ] | is 10 or ... or 12, the | is 10, 12 or ... or 21, the |
| WORLD-570 | [ ] | is 10 or ... or 12, the | is 10, 12 or ... or 21, the |
| WORLD-571 | [ ] | neither 10 nor ... nor 12 has | neither 10, 12 nor ... nor 21 has |
| WORLD-572 | [ ] | is 10 or ... or 12 lacks | is 10, 12 or ... or 21 lacks |
| WORLD-573 | [ ] | version 10 or ... or 12 has | version 10, 12 or ... or 21 has |
| WORLD-575 | [ ] | is 10 or ... or 12, and | is 10, 12 or ... or 21, and |
| WORLD-577 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 21, if |
| WORLD-578 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 21, if |
| WORLD-579 | [ ] | is 10 or ... or 12, if | is 10, 12 or ... or 21, if |
| WORLD-580 | [ ] | neither 10 nor ... nor 12, `world::check` | neither 10, 12 nor ... nor 21, `world::check` |
| WORLD-583 | [ ] | version 10 or ... or 12 base | version 10, 12 or ... or 21 base |
| WORLD-605 | [ ] | than 12, an | than 12 and 21, an |
| WORLD-606 | [ ] | 12 have | 12 or 21 have |
| WORLD-617 | [ ] | 12 base | 12 or 21 base |
| WORLD-619 | [ ] | is 12, the | is 12 or 21, the |
| WORLD-620 | [ ] | is 12, the | is 12 or 21, the |
| WORLD-621 | [ ] | is not 12 ... 12 has ... 12 lacks ... 12 has | is neither 12 ... 12 nor 21 has ... 12 or 21 lacks ... 12 or 21 has |
| WORLD-641 | [ ] | is 12, and | is 12 or 21, and |
| WORLD-638 | [ ] | is 12, `world::check`, | is 12 or 21, `world::check`, |
| WORLD-640 | [ ] | is 12, `world::check` | is 12 or 21, `world::check` |
| WORLD-623 | [ ] | is 12, `world::check` ... is not 12 ... 12 never. | is 12 or 21, `world::check` ... is neither 12 ... 12 nor 21 never. |
| WORLD-643 | [ ] | version 12, `world::mutate` | version 12 or 21, `world::mutate` |

### proof/proof-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| PROOF-575 | [ ] | 6, 10 or ... or 12. | 6, 10, 12 or ... or 21. |
| PROOF-577 | [ ] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| PROOF-646 | [ ] | 6, 10 or ... or 12 and | 6, 10, 12 or ... or 21 and |
| PROOF-666 | [ ] | 6, 10 and ... and 12, also | 6, 10, 12 and ... and 21, also |
| PROOF-050 | [x] | When `card-year | Where the rules version of the manifest is 20 or lower, when `card-year |
| PROOF-435 | [x] | When a | Where the rules version of the manifest is 20 or lower, when a |
| PROOF-083 | [x] | The kill | Where the rules version of the manifest is 20 or lower, the kill |
| PROOF-088 | [x] | When a | Where the rules version of the manifest is 20 or lower, when a |
| PROOF-597 | [ ] | 6, 10 and ... and 12, then | 6, 10, 12 and ... and 21, then |
| PROOF-1435 | [ ] | than 12, whatever | than 12 and 21, whatever |
