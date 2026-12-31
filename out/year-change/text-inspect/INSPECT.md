# Inspection of the year-change text: a year that changes its rules version while it runs

Inspected: branch `cc/year-change-text`, `792f11d5..a4af7ff3`, documents and Python only. Base: `cc/v6-text` at `792f11d5`. The later commit `0228d4dd` of that branch is not under this text and was not looked at. I did not write any of it. My model was made from the documents before I opened the author's Python, vectors and page.

**This page has two parts.** The first judges `a4af7ff3`. The fixes at `14d2f2ed` are judged under *Second look* at the end, and that verdict is the one that counts now.

## Verdict on `a4af7ff3`: DO NOT MERGE

The rules themselves are right. My own model, written from the text, gives the stated value at each of the 951 places of J01 to J27, and agrees with both of the author's models on 400 streams of my own. The second manifest holds against every attack but one small one (N2).

What stops a code lane is the requirement lines. The page says that every old line which the change makes untrue was bounded, and names 21. I found 20 more that are untrue or say the opposite of a new line, and 16 of these are marked `[x]`, held and tested. For one of the four commands of the documented recipe the text gives two exit codes. The repair is a set of bounds on existing lines. No rule changes.

## Blocking

**B1. Old requirement lines contradict the new ones and were not bounded.** Found by reading the four leaves in full against the new lines. In each case the old line speaks of every directory, and the new one says otherwise for a directory with a successor manifest.

| Subject | Old lines | New lines | What a builder cannot know |
|---|---|---|---|
| `card-year compare second --epochs all`, the fourth command of proof §2.4 | PROOF-221 `[x]`: every entry of the barrier list. PROOF-471 `[x]`: exit 2 for a requested epoch without an `epoch` line. PROOF-561, -562 `[x]`. Design §9.2: "never 0" | PROOF-1392 compares from `change_epoch` on. Proof §2.4 excepts the epochs before `E` | Whether a faultless changed year ends with 0 or with 2. PROOF-1392 names no exit code. By the old lines the recipe can never succeed |
| A directory without a savepoint image | ENGINE-RUN-071 `[x]`: `start` runs from the first record. PROOF-065 `[x]`: so does `run` | ENGINE-RUN-249: refused with `CARD-E-PREDECESSOR` | Which one holds. By the old ones version 6 would run over records of the first part, which is the forgery this landing is to stop |
| `card-year run --fresh` | PROOF-061 `[x]`: starts from record 0. PROOF-995 `[x]`: succeeds after a killed `compare`. PROOF-056, -057, -994, -1021 `[x]`: the message names `--fresh` as the way out | PROOF-1388: refused with 64 | Four messages would send the user to a command that refuses him |
| The invariants at `E` | PROOF-174, -1341, -1344, -1345 `[ ]`: by the rules version of the manifest | PROOF-1390, SWITCH-074: the image of `E` by the older version | By the old lines `check` over the image of `E` judges version 5's table with version 6's invariants |
| `--check-invariants` and `--keep-images all` | PROOF-194, -425 `[x]`: incomplete, exit 2, when an epoch of the list has no image | none | Over the second directory the epochs before `E` can never have one but `E`. Whether these runs always end with 2 is not said |
| `card-year generate` into a second directory | WORLD-088 `[x]`: succeeds when a `well-formed` manifest has the requested parameters and version. WORLD-091 `[x]`: such a manifest has exactly the lines of §6.1 | WORLD-539 to -555 | `generate` would say that the directory holds the stream asked for. It holds another one: its first part was made for the older version |

*Smallest change.* Add to each of these lines "but under a successor manifest" with the id of the new line. Add to PROOF-1392 that epochs below `change_epoch` are not requested epochs, that the command names their number, and that it exits 0 when nothing differs. Say the same in design §9.2. Say for PROOF-194 and -425 that the list begins at `change_epoch`. Refuse `generate` and `mutate` with 64 where a successor manifest stands.

## Not blocking, to be corrected

**N1. "Nothing is approved that a whole year declines" is false.** It stands in rules §5.2 ("none is approved that the whole year declines, when `E` is a closed barrier"), in `decisions/year-change.md` (line 48, "approves nothing that a whole year declines (K4)"), and on the author's page as claim 2 and in fork 1. A case by hand (`model/hand.py`), at a closed barrier with every limit at its default:

- Credit limit 300 dollars. Before the change request 0 of 200 dollars is approved, and requests 1 and 2 of 200 dollars each are declined for want of funds. Hourly settlement, then the change.
- After it requests 1 and 2 are repeated, and the issuer answers late. The network does not know the numbers, answers yes twice, and has used 400 of its 500 dollars. Neither repeat reaches the merchant.
- Request 3 of 200 dollars is late. The network declines it, since 600 is above 500. In the whole year it knew requests 1 and 2, had used nothing, and approves it.
- After the next settlement request 4 of 200 dollars is answered in time. In the whole year request 3 holds the money and it is declined. In the changed year it is approved.

The credit limit is kept in both. True is only: *the network itself approves nothing that it declines in a whole year*. My 400 random streams never showed the case, so a random search is no proof here. The sentence must be corrected before Julian or a specialist judges fork 1. No requirement line rests on it: SWITCH-069 leaves such streams out.

**N2. The check of the image of `E` leaves two fields of its header out.** ENGINE-RUN-246 compares epoch, root, record offset and tag. The header also holds the numbers of egress and dead-letter records. I lowered one of them by one and computed the header's checksum again: the start answers "resumes at 2" and cuts the sink to the smaller number. The same holds when `change_egress_records` says 0 or 1 in place of 2 with the hash of that prefix. Neither gives a result that passes: the comparison finds both. *Change:* let ENGINE-RUN-246 ask that both counts equal `change_egress_records` and `change_dlq_records`, and add the two rows to J29. The engine's header has the fields, so no engine change is needed.

**N3. The witness from 5 to 6 is claimed too widely in three places.** The rules leaf says rightly "with an accepted `AUTH_DECIDE` before `E`". But `card-year-design.md` line 143 ("from 5 to 6 the bytes at the change show that the older version ran"), proof §9.9 ("the older version is in the bytes of every generated year") and proof §13, row R4 ("For a year from 5 to 6 it is observed") have no condition. WORLD-544 allows `E = 1`, and a year may have no request before it. The words "one request stands before it" in the decision document are too wide as well: a record leg without its decision leaves no witness. That was 1 of my 307 streams from 5 to 6. A program that puts back the older bytes defeats all three sentences, as the rules say themselves. *Change:* add the condition to each.

**N4. HR-Y is taken.** The allocation page (line 141) gives VY and HR-Y to payments completed, and gives this landing no series. *Change:* rename HR-Y1 to HR-Y5.

**N5. "From 4 to 5 at every CHECKPOINT" (HR-Y4, rules §6) has an exception.** A barrier before the first TICK carries no tag, and ENGINE-RUN-055 refuses its image with `CARD-E-IMAGE-UNTAGGED`. This was in the earlier review (its finding 13). *Change:* "after the first accepted TICK".

**N6. The first run can itself be a changed run of the old form.** A version 5 directory whose first life applied version 4 can be continued under version 6. That is 4 to 5 to 6 in one year, which SWITCH-080 and "once in a year" exclude for two manifests. `succeed` does not read the first run's `epochs.tsv`, and the text does not say that it should. The bytes are right, since the old form changes none. *Change:* refuse it, or say that it is allowed and why. The same goes for a first run whose `epochs.tsv` has a `changed` line.

**N7. `card-year succeed` is not specified to the end.** I found these questions open:
- A finished first run is `CARD-E-PREDECESSOR` (65) in J30, but WORLD-549 refuses the epoch with 64, and the text does not say which is reached first through the command. PROOF-1411 speaks of the command.
- The exit code when WORLD-547 refuses.
- Whether `SECOND` and its lock files exist after a refusal, and what a missing `FIRST` is (66 by the general rule).
- The order of refusals. All other commands have one.
- A first manifest of another generator version.

No line asks the engine for something it does not have.

**N8. The table of later areas disagrees with the texts of those areas.**

| Area | This table | The area's own text |
|---|---|---|
| Accounts opened during the year | missing | `cc/openings-text` §9: no, because a 0 would say something false. The third condition here predicts that |
| Stand-in completed | "no", another layout | `cc/standin2-text` §16: possible at a clean barrier after the midnight step, not offered |
| Tokens | "to be judged" | version 12's text §11: could be defined, refused because nothing would judge it |
| Kinds of authorization | possible, not offered | version 13 agrees, up to the first marked record |
| Reversal, interest, how the card was read, card entry limits, refunds, disputes, statements, second rate | no | agree in the answer |

The texts of versions 7, 8, 9, 11, 13 and openings say that the only change is from 4 to 5, version 12's that its only pair is 4 to 5, and `cc/standin2-text` (line 302) that a change with stand-in on neither side is the only one. All of these are untrue after this landing.

**N9. Rules §10 says that only the oracle finds the eight silent misreadings. Two are found earlier.** A second part that keeps the first tag is refused as foreign at the next start and by `check` (PROOF-537). One that begins the epochs again is refused by ENGINE-RUN-247 and PROOF-066. A cheap invariant would catch the first in any table: after the first accepted TICK behind `E`, `WORLD.run_tag` equals `RUN_TAG`. The other six need the oracle.

**N10. Small things.** ENGINE-TICK-050, "any image that it or its first part committed", is too wide: only one image of the first part is accepted. SWITCH-062 and -063 do not say that a repeat which is in time, not routed or declined leaves the sum and the count alone; J13 shows it. STANDIN-073, read alone at `E`, asks for version 6's value in a version 5 table; SWITCH-058 settles it. World §4.10 counts the days of `E` from 1 and `request_limit_first_day` from 0; the numbers are right, one sentence would help. J29 has no row for the four plants on directories listed under *Evidence*.

## The eight hard places

1. **Nothing recorded moves: confirmed.** 2,777 old lines, none lost, no marker changed, 21 with other words. None of the 102 digests and tags in the base's documents, Rust sources and tests is gone. No Rust, engine or conformance file changed. Old and new form are told apart by the first line of the manifest: rules §1, SWITCH-054, WORLD-214, -541, -542, world §6.1 and §6.4, preface of the engine specs. All say the same. `format = 1` with the ten lines and `format = 2` without them are refused with 65. A `first.manifest` beside an ordinary manifest means nothing (engine §5.3).
2. **The manifest under attack: holds, but for N2.** With my own second implementation of the checks all 48 rows of J28 to J30 agree. Every one of the ten lines missing or written twice: `CARD-E-MANIFEST`. Every one edited with the identity computed again: `CARD-E-PREDECESSOR`, or `CARD-E-IMAGE-FOREIGN` for the root, but for the case in N2. Another year, a point before the first savepoint or after the last CHECKPOINT, equal versions and going back are refused as J29 and J30 say. The forgery of review finding 5 is refused twice, for its stream and for its image.
3. **The levelling: right, and "exactly" equals "at least".** `network_next` never exceeded `window_next` at any barrier in the stretch (59 in my first 40 streams, 410 in the 400). Restarts at every barrier, `E` included, changed nothing. The loss of the number: with "the first TICK levels" it is found in 31, 45 and 40 of 50 well-formed years (0.3, 1 and 4 requests per account and day), with "every TICK levels" in 0 of 50 at each rate. The author's 38 and 0 of 50 fit. The figure for late repeats, at most 500 dollars and five approvals, is right.
4. **The bound of VS1: right and needed in the rules.** 267 of my 410 barriers in the stretch had unequal numbers. "No accepted stream reaches it" is true, because ENGINE-RUN-245 and SWITCH-077 refuse a stream without a TICK there. Only `assemble` reaches it.
5. **The witness.** From 4 to 5 no generated year has one: true, a generated year has no limit record that version 4 rejects. From 5 to 6: all 267 streams with an accepted decision before `E` had one. A year without a request before `E` has none (N3).
6. **Which versions.** See N8. The two offered pairs are right. 4 to 6 is refused.
7. **The eight silent misreadings.** The right eight, all named in design §10, each broken by at least one example. See N9. My own five wrong levellings were each noticed, except "every TICK levels", which the design says is no fault by itself.
8. **`succeed`.** See N7.

**The earlier review.** Finding 4 is closed (but for N1), 5 closed (but for N2), 6 closed in the rules and the decision, with N3 left, and 8 closed in the scheme, with B1 left.

## What I ran

| Check | Result |
|---|---|
| Version 6 inspector's model, kept as my base, on the 71 stand-in examples it judges | 1,992 values, 0 differ |
| My model on J01 to J27 | 951 values, 0 differ |
| My directory checks on J28 to J30 | 48 rows, 0 differ |
| My model against both of the author's, 400 streams (seeds from 1,000; 307 from 5 to 6, 93 from 4 to 5; 97,954 records), with and without a restart at every barrier | 0 differences, 0 violated invariants |
| My model on the author's 80 vectors (11,117 records) | 0 differ |
| The same 400 streams against the whole year where SWITCH-068 or -069 allows it | 173 compared, 0 differences |
| Requirement lines | 2,899 at the head, 122 new, ids unique, all new ones `[ ]` with one "shall", every cited id exists |
| New bytes, record kinds, response codes, versions | none. One new code name, `CARD-E-PREDECESSOR`, as allotted. No network named in what was added |

**The author's two models.** A stands on version 6's model A and B on version 6's model B, and what is new is written in two ways: A reads the mark in the table, B keeps a clerk beside two finished models. That claim is true for J01 to J27. The directory checks and the manifest writer exist once, as his page says; mine are now a second, independent form of the checks. No second form of the manifest writer exists.

## Evidence of the author, run again in my copy

| Command | My result | As on his page |
|---|---|---|
| `change_check.py examples` | 30 of 30, 999 values in both models | yes |
| `change_check.py raised` | 363 numbers, 0 not noticed | yes |
| `change_check.py vectors` | 80, 0 differences | yes |
| `change_check.py misreadings 120` | 49 of 49 shown on a stream and by an example, 8 pass every invariant | yes |
| `change_check.py every 200` | loses the number: J24, 103 of 120, 38 of 50. With every TICK levelling: 78 of 120 streams of any order, 0 of 50 well-formed. Loses nothing: 0 everywhere | yes |
| `change_check.py compare 1000` | not run again; my own 400 streams stand in for it | |
| `change_docs.py lines`, `bounded 792f11d5`, `facts`, `planted` | 2,899 and 122; 2,777 and 21; 73 places, 200 values; 0 of 200 changes not noticed | yes |
| `change_world.py` | ran to its end | digests agree with the documents through `facts`; I did not rebuild the generator |
| `standin_check.py examples`, `vectors`; `standin_docs.py facts`; `standin_world.py` | 72 of 72; 100, 0 differences; 412 places, 1,102 values; the last ran to its end, and with no silence and no slow answer its stream is that of version 5 but for the answer times | yes |


**My own errors planted in his scripts.** 27 plants, one at a time. The checks were `examples`, `compare 40` and `vectors` for the models, `examples` for the directories, `facts` and `change_world.py` for the generator. 13 were noticed and 14 were not. Of the 14:

- *Two are no errors.* "At least `window_next`" is the same rule, and turning at the first CHECKPOINT at or after `E` is the same here.
- *Three are gaps in the streams.* A **rejected** late request that still counts for the network, a **rejected** TICK that still levels, and entry 15 of the decision log taken as beyond the log. Two short streams of mine show the first two in model B (`model/reject.py`), one shows the third in model A (`model/log15.py`). Worth two examples: a damaged late request and a damaged TICK between `E` and the first good TICK. A builder can easily get the second one wrong.
- *Five are missing rows of J29 and J30.* A start that does not compare `issuers`, does not compare the dead letters, accepts equal tags, takes an image at another record position, or accepts a stream with no CHECKPOINT after the TICK.
- *Two are in the invariants.* No bound at all in the stretch, and the table at `E` judged by the newer version. No check here plants a bad table for them. I did not run them against the 49 misreadings.
- *Two are in the generator.* A limit on the day before `E` allowed, and a request at the very instant of `E` without an answer time. No generated year has either case.


**Errors in sentences.** I changed 16 sentences or lines, each to say something false. `facts` noticed one (3 to 4 in the table of pairs). `lines`, `facts` and `examples` passed with the other 15 in place together. Among these: the levelling on open accounts only, a stream without a TICK after `E` accepted instead of refused, a refusal with 64 instead of 65, the first tag left out of the check of the image of `E`, the locks taken in the other order. The page says that a false sentence without a number is noticed by nobody. That is so, and it is why B1 went unseen.

## Rust

No Rust test has run. The three targets were built at `a4af7ff3`, and the run waited for the machine lock from 17:32 on without a turn. I withdrew it and queued it again at `14d2f2ed`; see *Second look*. What can be said without it: no Rust source, test or manifest differs from the base, and the two passages of the documents that tests read are byte for byte the base's.

**Places in Rust that will need changing.** The author's list is right: `src/world/manifest.rs:173` and `:257`, `tests/world-params.rs:1010` and `:1210`, `tests/run-start.rs:1354`. To add, for B1: the tests of the lines that need a bound, `src/proof/compare/tests.rs:42` to `:175`, `src/proof/compare_cmd/tests.rs:48`, `tests/proof-compare.rs:121` and `:214`, `tests/run-start.rs:1919`, `tests/proof-core/pipeline.rs:1249`, `:1257` and `:1503`. They stay true for ordinary manifests and each needs a sister for the new form. Two tests read the documents: `tests/proof-errors.rs:164` (proof §6.6) and `tests/proof-core/versions.rs:606` (world lines of scale `release`). Both texts are byte for byte those of the base.

## Outside sources

The area rests on none and says so. That is right: it is a matter of how this project changes a program. No network manual was used and no statement about one was added.

## The ten forks

1. **A year may go from version 5 to 6.** I agree. In words for a specialist: on the day stand-in processing starts, the network has no memory of earlier requests. For up to an hour a repeated request that the issuer answers late can use up part of the network's daily allowance, at most 500 dollars and five approvals. A purchase may then be declined that would otherwise pass, and, less obviously, a later one may pass because the earlier did not take up the money. The credit limit is kept. The fork's sentence "Nothing is approved that should not be" must be corrected first (N1). A likely objection: a real network would be given the open requests at the start.
2. **From 5 to 6 only when no request waits for settlement.** I agree. Otherwise the network can approve a request that the issuer has already passed over (J06), and that purchase reaches the merchant.
3. **Two manifests.** I agree. It is the dearest to reverse, and the only form in which the first part is a year that did not know of the change.
4. **The old form stays.** I agree. Its recorded results stand, and its weaker claim is stated.
5. **Exactly one savepoint of the first part is accepted.** I agree, with N2 closed.
6. **From 4 to 5 the bytes do not show that version 4 ran.** I agree with saying so. A generator that writes a record no issuer sends would prove more about the program and less about a year.
7. **No version of its own.** I agree. No customer is treated by a new rule.
8. **No fresh start and no planned kills for the second part.** I agree, but this is where most of B1 comes from.
9. **From 3 to 4 not offered.** I agree. It shows nothing new.
10. **Later areas mostly cannot come into a running year.** I agree with the reason. The table needs N8. A specialist will object that real portfolios always change in a running year. The answer is in the text: that needs converted savepoints, and this project claims that it never converts one.

## What will collide

Trial merges with `git merge-tree`, which left unreferenced tree objects in the shared object store and changed no branch, index or worktree.

- `cc/v6-text`: clean.
- `cc/standin2-text` (`f0e62f16`): conflicts in `card-year-design.md`, engine specs, proof specs, rules design, stand-in specs. **68 ids are used by both with other words**: ENGINE-RUN-235 to -240, ENGINE-TICK-046 to -049, PROOF-1378 to -1418, WORLD-539 to -555. Both changed ENGINE-TICK-043, -045, STANDIN-072, -078.
- `cc/v7-text` (`8836746e`): conflicts in ten files. 11 ids: ENGINE-RUN-235, WORLD-539 to -548. Both changed ENGINE-TICK-043; version 7 also changed -041 and -042.
- The other text branches share between 11 and 73 ids with this one: version 13 11; version 8, openings and payments 65; fop 66; versions 9 and 14 and acquirers 71; statements 71; version 11 and second rate 72; version 12, entry and card numbers 73.
- SWITCH-054 and above, and the section numbers 2.4, 4.10, 5.8, 9.9 and X20, are used by nobody else.
- `standin_docs.py lines` fails here only because the new ids lie above its ranges, as the author says.

## Not verified

- The Rust tests: built, not run (see *Rust*).
- The oracle in Rust was not compared with any of the Python models. No code for version 5 or above is on this branch.
- What a killed `succeed` leaves (PROOF-1384, -1412) is argued from the order of its steps, by the author and by me. A program that is killed at each call would confirm it.
- The digests of the changed years come from the author's generator and writer alone.

## Second look, at `14d2f2ed`

### Verdict: MERGE

Code lanes may start from this text. B1 is closed, no recorded byte moves, and no rule for an account or the network changed. What is left are four points, none of which stops a builder of the rules (S1 to S4). The Rust tests have not run at this commit either.

**1. B1 is closed.**
- By script: 2,777 old lines, none lost, no marker changed, 45 with other words, 24 of them new in this round. 12 new lines, all `[ ]`. Every id is unique.
- 23 of the 24 speak now of an ordinary manifest or leave out the image of `E`, and for each of them a new line or a section says what holds in a second directory. PROOF-174 names the older version for that image.
- Of the 27 changed lines marked `[x]`, each still has at least one Rust test that carries its id. All those tests make ordinary manifests, so the narrower line still says what they test. None was run.
- My search again over all old PROOF, ENGINE-RUN and WORLD lines that speak of `--fresh`, record 0, the barrier list, `--epochs` or starting over found no further contradiction. The lines on what `--fresh` removes (PROOF-058, -060, -430, -747, -996) name no manifest, but PROOF-429 lets nothing be removed under a successor manifest.
- PROOF-471, -561 and -562 are rightly left. They speak of requested epochs, and PROOF-1421 says which `all` requests. `compare second --epochs all` has one answer: 0 when nothing differs. A list that names an epoch before `E` gives 2.
- The refusal of a changed first run does not hit the recipe. `--apply-rules 5` on a version 5 stream writes no `applied` line (PROOF-1251).

**2. N1 to N10.** N1 to N7, N9 and N10 are closed. N8 is closed for the table, but not for the list of sentences in other texts (S3).
- *The refused invariant (N9): sound.* PROOF-537 compares the tag of every image that `check`, `report` and `compare` read.
- *The refused third version (N6, SWITCH-093): sound.* The bytes would be right, but the first manifest would claim one version for a part that had two, and that claim is what the two manifests are for. It is stated in rules §6, where the offer is described, and in proof §2.4. See S2 for where it is missing.

**3. The reworded fourth condition.** Pairs tried: all of the table, and by my own choice 4 to 6 and version 6 to stand-in completed in the middle of an outage.
- 1 to 2, 2 to 3, 3 to 4, 4 to 5, 5 to 6 come out as the table says. 4 to 6 meets the conditions as well as its two steps do, and is kept out by its own row, not by a condition. That is stated.
- Stand-in completed is let in too easily: S1.

**4. House rules.** No `HR-Y` is left on the branch. HR-X1 to HR-X5 replace them one for one, no other house rule was renamed, and the allocation page (line 167) records HR-X.

**5. My runs at this commit.**

| Check | Result |
|---|---|
| My model on J01 to J27 and J31 to J33 | 1,104 values, 0 differ. J31 to J33: 153 |
| My model on the author's 80 new vectors, 10,776 records | 0 differ |
| My model against both of his, 300 new streams (seeds from 5,000; 225 from 5 to 6, 75 from 4 to 5; 73,483 records) | 0 differences, 0 violated invariants; 134 compared with the whole year |
| His `examples`, `lines`, `bounded 792f11d5`, `tables`, `facts` | 33 of 33 with 1,159 values; 2,911 and 134; 2,777 and 45; 2 of 2; 319 values at 130 places |
| Ten errors of mine in the new and changed sentences, together | **0 noticed** by `lines`, `facts` and `examples` |

Among the ten: `compare` exits 2 instead of 0, SWITCH-093 goes on instead of refusing, `generate` exits 65 instead of 64, and the count of dead letters is left out of ENGINE-RUN-246. So the new exit codes and refusals are held by reading alone until tests exist. My directory checks were not extended to the new rows of J29 and J30.

**6. Rust.** Queued at `14d2f2ed` at 19:32 on 30 December and still waiting for the machine lock. The result will stand in `rust-14d2f2ed.txt` beside this page, with the load and a check for a suspend. The script removes its build output at the end. `git diff` shows no Rust file changed, and the table of proof §6.6 and the world lines of scale `release` are byte for byte the base's.

### Left over, none blocking

**S1. "Its value 0 means the same in both" is not true of stand-in completed** (`decisions/year-change.md`, *Later areas*). In version 6 the count 0 says that the network approved nothing today. In stand-in completed the whole byte 0 says that no block of silent days is running. In an outage that spans the change the second is false: that area's own text (§16) says that such an outage starts again on day 1, and that approvals from before the change would be called wrong by its invariant VS10. By conditions 3 and 4 as written the answer is therefore "no" unless a rule of the change covers both. *Change:* "possible only with a rule for an outage that spans the change; not offered". Nothing offers this pair today.

**S2. SWITCH-093 is missing in three places where a reader looks.** Rules §3 says "A year changes once. A second part is not the first part of another", and does not name the older form. Engine §5.8 describes `offered_change` as the judge of a first run, but that function does not read `epochs.tsv` and lets such a run through; only `succeed` refuses it. J30 has no row for it, so PROOF-1411 does not try it. The text also does not say what `succeed` does when `FIRST` has no `epochs.tsv`: the evidence is then gone, and the refusal with it. *Change:* one sentence in §3 and in §5.8, one row in J30, and a missing `epochs.tsv` refused or stated as not seen.

**S3. The author's list of sentences in other texts that become untrue is short.** It lacks `approval-parts-design.md` line 25 ("The one change of version inside a run that these rules define is that from 4 to 5") on `cc/v7-text`, with its copies on the texts of versions 8, 9, 11, 13 and openings, and the decision page of version 13, line 126. The list is on his page and not on the branch.

**S4. One message is no longer stated.** PROOF-1021 was bounded as a whole. For a second directory PROOF-1424 replaces `--fresh` by `succeed`, but no line says any more that `CARD-E-NOT-LAST` names `card-year run` in the common case. The same holds for "restoring the images" in PROOF-056. *Change:* let PROOF-1424 say that the rest of the message stays.
