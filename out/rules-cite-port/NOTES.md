# rules-cite-port: notes

Worktree `/home/julian/Projects/nanocrick-rules-cite`, branch `cc/rules-cite-port`, on `0a9ee75c`. Documents only.

| Commit | What |
|---|---|
| `8abe9f96` | port of `b7313a4e`, without its version 3 sentences (original author kept) |
| `e4e8e1ba` | port of `1fcc25b0`: registry and gaps draft only; everything it changes in the rules text is about the late fee |
| `d28d80ba` | the seven answers: decision document, rules, registry note, README |

The gaps draft inside the first two commits still speaks of version 3 as running; the third replaces it. Judge the end state.

## Conflicts

`rules-design.md` had ten hunks, as expected. In each I took the line's side and then put in by hand what concerns versions 1 and 2. Text that merged without a conflict also spoke of version 3 in two places (§6.5 last paragraph, §13 row on 1026.10(c)); both edited. The second pick conflicted in `card-year-design.md` too, because I had already changed the pointer in the §8.2 note.

Every sentence the two commits added to the rules, the registry, `intake-and-settlement.md` and the README was compared by program with the port and with `V3-SENTENCES.md`. What is in neither was reworded or replaced because of an answer: HR-26, §13 and §15 "Cut-off" (no place named, answer 4), §16 questions 3 and 8 (decided), §6.4 (now a list), and the registry's "No official text published since the vacatur says" (see below).

## "The line says statement contents follow Regulation Z without mentioning the gaps under 1026.10 and 1026.11"

True in part, at `0a9ee75c`:

- README: true. "Statement dates and contents follow Regulation Z", no gap named. Corrected.
- Rules §6.4: it already said "does not claim a complete Regulation Z statement", but named neither the seller's name and place nor the billing-error address. Corrected.
- 1026.11: §13 already said that the refund duties of (a)(2) and (a)(3) are not modelled, and HR-28 "not refunded"; neither §6.5 nor HR-28 said that the regulation asks for it. Corrected.
- 1026.10: the lost overtaken payment was stated (§5.6, §15, proof design §13.2) and never set against 1026.10(a). Corrected.

## Official texts opened (28 December 2026)

Fetched with curl from the eCFR's versioner API, issue of 2026-12-22, which the API still names as the latest. All 18 files of registry §8.2 were fetched and every SHA-256 equals the registry's (16 of 2026-12-22, and 1026.52 and Supplement I of 2024-05-01).

Read, each clause the edited text cites:

| Clause | Finding |
|---|---|
| 1026.2(a)(4), comment 2(a)(4)-3 | agrees |
| 1026.5(b)(2)(i); (b)(2)(ii)(A)(1), (2) | agrees |
| 1026.7(b)(1), (2), (3), (9), (10), (11)(i)(A), (11)(i)(B), (12), (12)(v), (13); comment 7(b)(3)-3 | agrees |
| 1026.8(a)(1)(ii) | agrees. For internet, mail and telephone sales the place may be omitted; the text does not say so, and the name is needed in any case |
| 1026.10(a), (b)(2)(ii), (c), (d)(1); comments 10(a)-1, 10(a)-2, 2.iv | agrees |
| 1026.11(a)(1) to (3); comment 11(a)-1 | agrees |
| 1026.52(b)(1)(i), (b)(1)(ii) with (A), (B), (E), (b)(3); 1026.52(b)(1)(ii) as of 2024-05-01 | agrees: $8, $32, $43; $30, $41 |
| comment 53-1 | agrees |

Also opened: the three court orders (documents 82, 128, 150; SHA-256 as in the registry): stay of 10 May 2024, refusal of 6 December 2024 with "The current safe harbor caps penalty fees at $30 for a first violation and $41 for subsequent violations", vacatur of 15 April 2025. 89 FR 19128: effective date 14 May 2024. The CFPB's page: vacated on 15 April 2025.

**No cite was found wrong.** One claim was wider than its evidence: "No official text published since the vacatur says which amounts are in force". It now says "No official text read here that was published since the vacatur". I did not search for such a text.

**Not opened by me:**

- ISO (iso.org, iso20022.org) and the Mastercard rules: 403. The registry rows on them, and what HR-10 and HR-11 report of Mastercard rules 2.7 and 2.10.1.1, rest on the earlier session, which read a tool's summary. The text says "reported".
- EMVCo and W3C links: they open (the EMVCo page names v2.4). The specifications behind them were not read, nor the versions and dates in the registry checked further.
- 90 FR 57890 and 91 FR 80837: cited only in the version 3 text that was taken out.
- Appendix M1: fetched and hashed, not read.
- The clauses cited only by version 3 text (comments 52(b)(1)(ii)-1 and -2, 52(b)(2), 7(b)(6)) were not checked against that text.

## The credit balances of `year`

Recomputed with `credit_days.py` in this folder, from files that another lane's run left in `nanocrick-readme-truth/target/card-year/year` (its `digest.txt` names `4f32e07e…`, the digest of the year in `RESULTS.md`): balances from the payments in `ingress.bin` and the postings in `export.bin`, against the final LEDGER slots, 0 of 1,000 differ. 225 accounts are in credit by more than $1 at some time; account 75 from 19 April 19:00 to 23 October 2028 12:00 UTC, 186.7 days. The next longest is 161.4 days, so account 75 is the only one beyond six months.

`python3 -I credit_days.py ingress.bin export.bin 1000 12 2048`

## The five bits

Checked by reading only. `payments_window` is a `u48` whose sum stays below 2^43 (65,535 payments of at most 99,999,999 cents), so its bits 43 to 47 are 0 in every version 2 table, hostile streams included. With `k` from 0 to 4 the lowest number that can be credited is `payment_next − 6`, that is, five below the highest one taken. "Overtaken by more than five" is therefore counted in payment **numbers**, not payments: a stream that skips from number 0 to number 10 puts 1 to 4 out of reach at once. The decision says "numbers". Not built, not modelled.

## Judgement calls

- Bits rather than bytes in rules §12: the row on the rest of the account now also names the five highest bits of `payments_window` as held.
- Rules §15 "Telling payments apart" gave as the reason against a bit map that it would need more than eight bytes. For five numbers that is not so; the reason is now that a changed outcome takes a new version.
- Rules §16 question 3 (credit an overtaken payment?) is decided; its number now holds the refund, which is the one that stays open.
- The decision document obliges version 3 to pin a hostile stream that shows the credit, and to list the date of each credit among the omissions. The first is from the rulings file's cost list, the second follows from 1026.7(b)(3).
- `card-year-design.md` §10 has a new row that links to the decision, as the workflow asks of the owning document.

## Verification

- Requirement ids: 2,408 lines in all `*-specs.md`, no id twice. No `*-specs.md` and no `.rs` file differs from `cc/card-year`.
- Links: every relative link and anchor, every named document path and every "`file.md` §n" in the five changed files resolves (98 checked by script). One bare name, `abi-design.md` in the rules text, the script could not place; it is unchanged by this branch.
- Tests: see the end of this file.

## Test run

`cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `d28d80ba`, cargo 1.101.0, under the machine lock, 21:36:53 to 21:51:48 on 28 December 2026, no suspend in between: exit 0. 35 result lines, 2481 passed, 0 failed, 17 ignored. Log: `nanocrick-rules-cite/target/rules-cite-tests.log`.

## After the inspection

All eight findings of `INSPECT.md` were checked against the clauses read earlier and applied in one commit. Two differ in wording from the inspector's proposal:

- Finding 4: "most purchases made in person" is not the clause's test; the text says that the place may be omitted for some purchases, such as an internet or telephone order.
- Finding 7: "None of the sources published since the vacatur" would include the eCFR issue, which prints amounts; the text says that none of the registry's sources says which amounts have been in force since the vacatur.

Test run at `40f5ece7`, under the lock, 2026-12-28 22:36:54 to 2026-12-28 22:50:28: EXIT 0, 35 result lines, 2481 passed, 0 failed, 17 ignored. Log: `target/rules-cite-tests-2.log`.
