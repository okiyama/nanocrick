# sk-stand-in: inspection A

Inspected: commit `658499a` on `claude/sk-stand-in`, files `rules/stand-in-design.md`, `rules/stand-in-specs.md` (`STANDIN-001` to `087`), `rules/stand-in-examples.md` (S01 to S45), against `rules/rules-specs.md`, `rules/rules-design.md`, `decisions/stand-in.md`, `AGENTS.md` and the handoff note `sources/stand-in.md`. Read 25 December 2026, 12:07 to 12:25 UTC. The model folders were not opened. No file of the worktree was changed.

## Counts

- BLOCKING: 0 for the stage this text serves, which is writing models from the rules.
- NOT BLOCKING: 14. Two of them (N1, N2) become blocking before a generator or a pipeline is built for version 4.
- FORKS left open: 4.
- Examples recomputed: 41 of 45 by script (S01 to S41), 4 by hand or by CRC (S42 to S45). None disagrees with the requirement lines.
- Not verified: the page text of the Mastercard PDF. See "Sources" below.

## The seven cases of the handoff note

| Case | Settled by | Verdict |
|---|---|---|
| 1. The late answer | By construction: one `answer_ms` per request, so one party answers. A second copy is dropped by `STANDIN-051`; one egress record per approval by `AUTH-024` and `STANDIN-054`. Examples S16 to S19 | Settled. The issuer's own late answer is left out, and design §5.5 row 1 says so. The requirement lines do not say it; see N6 |
| 2. The disagreement | `STANDIN-036` (the network is blind), `060` to `062` (the hold, without regard to the limit or to `status`). S23 to S26 | Settled |
| 3. The advice lost, repeated, out of order | Lost: `063`, `066`. Repeated: `057`. Before or after the clearing: `060` with the confirm-then-post order, `067`. Before its request, or for a request nobody approved: `025`, `055`. S27 to S38 | Settled. The advice is always an input record; see N6 |
| 4. The accumulative limit raced | `039` to `043`: each test reads the counters "before the record", in stream order; `INV-027` holds as written. S08 to S10 | Settled |
| 5. The issuer's return mid-burst | Each request carries its own answer time. S21 | Settled by construction. The exposure it leaves is understated in the design; see N8 |
| 6. The crash between decision and advice | `INV-028` holds at `R = 4` as written (the closing paragraph of the specs names it). S41 | Settled for what the pipeline holds: counters, `network_next`, log entry and approval come back from the committed table. "The advice exists exactly once" has no meaning here, because the pipeline never writes an advice. That is not said plainly; see N6 |
| 7. The long outage | Daily reset `068`, `069`; across a cycle close nothing new (S40); a hold never expires in the card year, and design §8 and §13.3 hand expiry to the life of an approval | Settled or plainly left out. Limits restart every day, where the published ones accumulate; design §10 and §13.2 say so |

## BLOCKING

None. Every requirement line was read alone and then against the lines it replaces. No line was found on which two model writers would produce different bytes. The network's part and the account's part can each be written from the lines without the design. The checks behind this are listed under "What was checked and found right".

## NOT BLOCKING

**N1. The world leaf refuses what these lines require of a manifest.** `STANDIN-007`, `008` and `010` require a version 4 manifest to state the late fee amounts and four stand-in parameters. `../world/world-specs.md` refuses such a manifest: `WORLD-278` (a payment setting where `rules_version` is neither 2 nor 3), `WORLD-359` (a late fee line where it is not 3). No line names the four manifest lines or their order. A model takes `Params` and is not touched. Smallest fix: a note in the specs that the manifest lines of version 4 are not yet specified, or the world lines. Blocking before a pipeline or generator for `R = 4`.

**N2. "Approved by stand-in" has two meanings.** Design §7, third bullet: "A clearing names a request approved by the issuer or by stand-in." The specs define "stand-in approves" by `STANDIN-037` to `041`, which includes a request beyond the sixteen log entries (`052`, `053`): the counters rise, nothing is logged, nothing reaches egress. Under that meaning a well-formed stream may carry a clearing for such a request. It is then posted with `NO_APPROVAL` and response 15, against the next sentence of §7 ("on approvals with code 5 only"). `STANDIN-084` is safe, because its condition speaks of egress. Smallest fix: "a request whose `AUTH_DECIDE` the run writes to egress", as `INV-024` has it. Blocking before the generator.

**N3. Design §5.4, "That errs toward fewer approvals", is false for a calendar day.** With daily TICKs at 01:00 and none at midnight, five approvals stamped 2 January 00:10 to 00:14 and five stamped 02:00 to 02:04 are all approved: ten on one UTC day with `STANDIN_DAY_COUNT = 5` (`scratch/sk-stand-in-inspect/day.py`). The lines themselves are right (`004`, `005` say "between two resets"; VS4 claims only well-formed streams). The sentence and HR-S3 "for an account and day" should say "between two steps that close a day".

**N4. Design §10 against what the public file gave this inspection.** See "Sources". Two statements could not be confirmed or are too narrow: "Public figures were found for debit cards only", and the attribution of the debit floors to the United States region. No requirement line depends on either.

**N5. `stand-in-design.md` §8 cites `../decisions/mid-year-rule.md`, which is not on this branch.** The claim that that draft takes response code 5 cannot be checked from the tree.

**N6. What is left out is said in the design, not beside the lines.** Three things a reader of the handoff note will look for: the issuer's own late answer is never a record; the pipeline never writes an advice, so loss, repetition and the crash before the advice are edits of the input only; the generator has to know which late requests reached egress before it can write advices and clearings (draft §3, question 3). The first is in §5.5, the second half-said there ("The advice is a record of the stream"), the third nowhere in the two rules files.

**N7. `AUTH-018` to `AUTH-021` and a late request without a route.** The table of replaced lines says these hold "wherever the issuer takes the credit decision, and for a late request it takes none". A late request with the wrong issuer gets code 4 (`STANDIN-032`), which `AUTH-019` and `AUTH-021` would cover, but by that sentence they do not apply. The outcome is still fixed, by `STANDIN-054` (no egress) and `STANDIN-059` (no other byte). One sentence would remove the detour.

**N8. Design §5.5 row 3 understates the exposure.** "At most `STANDIN_DAY_SUM` for each day of silence": the issuer stays ignorant after the advice too, until the step that ends the advice's window (`STANDIN-060`), and the day before the range shares its limits with the first day. The draft lists the first under "What is given up"; the design does not carry it.

**N9. A missing record leg of a stand-in approval is counted nowhere.** `STANDIN-071` keeps code 5 out of `recon_breaks`. Design §12 gives up the count of legs that disagree; it does not mention the leg that never comes (S37 before 10:30). Such an approval stays `PENDING` with no mark.

**N10. Choices with no row in the design's Decisions table.** `FOR-INSPECTOR.md` items 8 and 9 (version 4, record kind 6, `legs` bit 2, codes 5 and 6, the facet `STANDIN`) stand in §8 and §9 only. A second design file and a second specs file inside the leaf `rules/`, with a table of replaced lines in place of edited lines, is also a choice; `AGENTS.md` describes one design and one specs file per node. `rules-design.md` §14 does not list the facet.

**N11. Compound lines.** `STANDIN-017` has two triggers (a non-zero `answer_ms`; `category_code` 6), and a test could pass one. `STANDIN-006`, `025`, `074` and `076` state several conditions each; the file's preamble declares each invariant one predicate, which covers the last two.

**N12. Text that reads as an answer to an earlier discussion.** Design §10 ("direct download of the Mastercard file was refused by the site") and §11 row 1 ("The premise no longer holds") narrate. The decision draft, copied unchanged, still says in §1 and §6.1 that no text on stand-in could be opened; `FOR-INSPECTOR.md` names that tension. Julian's question 1 therefore reaches him with a premise the design has withdrawn.

**N13. Gaps in the examples.** No example has `answer_ms` one below the timer (1,999), which draft §5 lists. None shows an advice or a clearing for an approval beyond the log, an in-time request between an advice and the step that confirms it, or a 5 in log entry 15.

**N14. `STANDIN-009` covers values "other than by a manifest" only.** What a version 1 to 3 manifest that carries a stand-in line does is unsaid here; for the late fee the world leaf refuses it (`WORLD-359`). Same remedy as N1.

## FORKS

Both readings stated, none chosen.

1. **Version number.** `rules-design.md` §12 plans interest as version 4. Here stand-in is 4. Input on which they differ: any run with `R = 4`.
2. **Response code 5.** Here `STANDIN_APPROVED`. The design reports that the mid-year-rule draft wants 5 as a decline. A table with `response = 5` means an approval under one and a decline under the other.
3. **Record kind 6 and bit 2 of `legs`.** `rules-design.md` §12 holds "new record kinds from 6" for the life of an approval. A record with `category_code` 6 is an advice here.
4. **A late request overtaken by a higher number.** Chosen here: declined with code 6 though never answered (`STANDIN-037`, S20). The other reading approves it when the limits allow, and needs more than one number of memory at the network. Julian may want to see S20 before this stands: request 0 arrives one minute after request 1, both late, and is refused.

## Provisional answers

Every question of the draft has a row in design §11: questions 1 to 4 of §3 (1A, 2A, 3A, 4A) and questions 1 to 5 of §6. Each row says what changes if he takes the other option. Nothing else of his was found decided without a row, with the reservation of N10 and fork 4.

The first line of all three files is the required sentence.

## Sources

The task was to open the Mastercard PDF itself for any line that rests on it. That was not achieved, and nothing below is a reading of the page.

- Direct download of `https://www.mastercard.com/content/dam/mccom/shared/business/support/rules-pdfs/transaction-processing-rules.pdf` returned 403 from the site. A second attempt with other request headers was stopped by this session's permission system, and was not pursued.
- The only route left was the same kind of summarising reader the author used. It answered for two spans of the file (the global chapter 2, and the regional chapters up to Latin America). A third request, for the United States region, was stopped by the permission system. The reader also declined to return the text word for word.

What the reader returned, and what it means for the lines:

| Line or statement | Rests on | Result |
|---|---|---|
| `STANDIN-035`, `077` [MC 2.3] | An answer that misses its time goes to stand-in or to another provider the issuer names | Agrees with the reader's account of 2.3 |
| `STANDIN-060`, `062`, `066` [MC 2.2.2, liability] | The issuer is liable for every stand-in approval | Agrees |
| `STANDIN-002` [shape MC 2.3] | A timer exists | Agrees. No number of seconds is printed in 2.3; it points to a timer table in another manual. So "the timer values are not in the public manual" holds |
| `STANDIN-003` to `005`, `038` to `041`, `068`, `076` [shape MC 2.2.2] | Limits for one transaction and accumulated ones by day | Agrees in shape. The global rule prints no amount and points to a form. Regional tables give, for debit cards, accumulated floors of 4 transactions and 50 US dollars on day 1 rising to 6 and 200 on day 4 (Canada: 5 on day 4) |
| Design §10, "Public figures were found for debit cards only" | — | Too narrow by this reading: the regional tables for Asia/Pacific, Canada, Europe and Latin America also give a floor for one card-not-present transaction on cards that are not debit cards (30 to 50 US dollars) |
| Design §10, the United States debit figures | 2.2.2, United States region | Not read. The numbers equal those of the other regions' tables |
| Design §10, checks that run in stand-in; use is mandatory | 2.2.2 | Agrees |
| `STANDIN-033`, `047` [Visa] and the 10 seconds | Visa rules | Not opened |

The grade in the specs' source table ("read through a summarising reader, not compared with the page itself") is still the true grade of every Mastercard mark. No requirement line takes a value from either rule book: the timer, the three limits, the codes and the advice are house rules, and the lines say so.

## What was checked and found right

- **Lines replaced.** Every line of `rules-specs.md` whose condition stops at version 3 (`WIRE-008`, `013`, `124`, `143`) is in the table. So is every line that names the response codes, the bits of `legs`, record bytes 80 to 127, AUTH bytes 32 to 63 or the kinds of record in a way version 4 changes. Lines left to hold as written were read against the new ones: `AUTH-008`, `013`, `017` to `023`, `SETTLE-012` to `031`, `046` to `049`, `058`, `WIRE-083`, `112`, `114`, `INV-001`, `007`, `009`, `014`, `015`, `018`, `023`, `029`. No contradiction.
- **`STANDIN-051` against `STANDIN-045` and `042`.** A request below `window_base`, or with its entry taken, must change no byte, while `045` raises `network_next` and `041` could approve. They agree because `network_next` equals `window_next` after every record of every stream that starts from an empty table, so such a request is below `network_next`: declined, nothing counted, nothing raised.
- **Application checks of an advice.** `STANDIN-021` to `024` and `014` mirror `WIRE-072`, `077` to `079`, `081` and `082`; amount, time, CRC flag and `secondary_value` are covered by the lines for every data record.
- **Closed day.** `STANDIN-069` agrees with the closed days of `STMT-002`.
- **Invariants.** A model written from the lines (`scratch/sk-stand-in-inspect/model.py`) was driven with 3,000 seeded random streams, not well formed, limits of 0 and repeats included; 56,349 checks of VS1, VS2, VS3, V1, V7, V8, V10, V11, V16 and V17 in their `R = 4` form, none violated (`fuzz.py`). VS4 and VS5 were checked by argument against `rules-design.md` §9 only.
- **Examples.** `ex.py` recomputes S01 to S41: every outcome and the listed slot fields, 0 mismatches. Some "egress so far" cells are not asserted separately; they follow from the outcomes, which are. Not modelled: the STATEMENT fields of S40 (checked by hand against the version 3 rules: minimum 2,500, due day 21,207) and the stop of S41 (computed as an unstopped run, which `INV-028` makes equal). S42 to S44 were checked row by row against `STANDIN-001` to `025` and `WIRE-051`, `068`, `069`, `073`. S45: both input CRCs and the egress CRC recomputed and equal (`crc.py`), timestamps and payload fields decoded and equal.
- **Form.** 87 ids, unique, house form, all `[ ]`, a source mark on every line, no measured number, no real network as a party.

Commands: `cd /home/claude/nc/scratch/sk-stand-in-inspect && python3 ex.py && python3 fuzz.py && python3 crc.py && python3 day.py`.

## Where I looked hardest, and what I did not check

Hardest: the seam between the network's counters and the account's log (repeats, overtaken numbers, the seventeenth request), the confirm and post order around an advice, and the limits' day.

Not checked: the Mastercard page text and the United States region; either Visa rule; the engine, world and proof leaves beyond the lines named above; VS4 and VS5 by execution; anything under `model-a/` and `model-b/`. Two folders in the scratch directory (`mcpdf/`, `scripts/`) predate this inspection and were neither read nor used.
