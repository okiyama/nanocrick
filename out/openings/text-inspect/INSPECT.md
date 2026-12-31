# Rules version 18, accounts opened during the year: inspection of the text

Branch `cc/openings-text`, `8836746e..752a3bb9`, seven commits, read in the worktree without changing it. My model, streams and scripts are in `model/` beside this page.

**DO NOT MERGE.** Three things have to change first, and each is one to three sentences. No rule and no stated value of version 18 is wrong. My own model equals all 37 examples, all 160 vectors and both of the author's models on 1,500 random streams. Its version 18 part was written from the text before I opened the author's; the part below is the version 7 inspector's. The old fault is real and is gone at version 18.

**The branches have moved since.** This page judges `752a3bb9`, the head I was given. While my last runs waited for the machine lock, `cc/openings-text` went on to `26567cd3` (three commits, 19:57 to 20:52) and `cc/v7-text` to `de7851bc` (18:46). I looked there for the three blocking findings alone:

- Finding 1 is closed in the words of the new `OPEN-015`. They are the condition that was exact on all of my 1,500 streams.
- Finding 2 is closed in the decision, which now says that one missing TICK is enough, names the late message and lists the third reading.
- Finding 3 has a new line on `cc/v7-text`, `LIFE-117`. That commit is not yet part of `cc/openings-text`.

The verdict on `26567cd3` is in the section "Second look" at the end.

## Blocking

**1. `OPEN-015` does not say what holds in the ordinary case.**

- Place: `rules/account-openings-specs.md`, `NC-GYM-CARD-RULES-OPEN-015`.
- What is wrong: it promises that versions 7 and 18 agree when no cycle day lies "from the first closed day of the step that finds an account up to and including the opening day". With an hourly TICK the finding step usually closes no day, so there is no first closed day. A reader who takes the empty span as satisfied gets a false line: an account opened at 14:00 on its own cycle day is cut that night by version 7 and not by version 18.
- How known: on 32 of my 1,500 streams the line read that way promises equality and the tables differ. Read with the design's wording there is no such stream.
- Smallest change: the wording of design §1: "no account has a cycle day that is its opening day or a day that the step finding it closes".

**2. The price of the main choice is described wrongly to the person who decides it.**

- Place: `decisions/account-openings.md`, option table 1, third row: the chosen reading "differs from the option before only where TICKs are missing for a day or more". The author's page says the same in fork 1. `rules/account-openings-design.md` §13.2 says: "With a TICK in every hour it cannot" leave out a statement.
- What is wrong: one missing TICK is enough, and so is none at all.
  - *One TICK missing.* Opened 9 January 23:20 with cycle day 10, purchase of 10,000 at 23:30, only the TICK of 10 January 00:00 missing. The step of 01:00 stores the 10th. The statement of 10 January is left out and the first one is that of 10 February.
  - *No TICK missing.* The same account, its message stamped 23:59 and read at 00:01, after the midnight TICK. The result is the same. The text's own example C8 has this arrival, without a purchase.
- How known: both streams run on my model (`late.py`). With the day of the message, the statement of 10 January is cut in both, with 2,500 due on 5 February.
- Why blocking: this is the choice on which the text departs from 12 CFR 1026.5(b)(2)(i). Julian would rule on it believing that it takes an outage of a day. Code can be written either way, but the code is what the ruling decides.
- Smallest change: in the decision, "only where the TICK of a midnight after the opening is missing, or the message is read after it"; in §13.2, "with a TICK in every hour and every message in its own window it cannot".

**3. Inherited: no requirement line sets the start of an approval's term from version 7 on.**

- Place: `rules/rules-specs.md`, `SETTLE-047` ("`R` is 6 or lower"); nothing in `approval-parts-specs.md` replaces its half on the confirm rule.
- This is the blocking finding of the version 7 inspection. The base `8836746e` has it. Version 18 rests on it: example P1 states a `settled_s` that follows from no line.
- Smallest change: the one line proposed there, on `cc/v7-text`, and a merge into this branch.

## Not blocking

**4. A statement about the regulation is contradicted.** Design §13.1 (last paragraph) and the decision ("What published text says") say that the regulation does not say from which day a new account counts as open. 12 CFR 1026.52(a)(1) does, for the limit on fees in the first year: an account is considered open no earlier than the date on which it may first be used for transactions. In the card year that is the moment the opening is read, so the clause is nearer to the message than to the finding step. Change: name the clause and say that it speaks for that limit alone.

**5. The need stated for stand-in contradicts the text of version 6.** Design §12 says that an advice for an account that is not open "is a purchase without an approval on the issuer's side". `cc/v6-text` says otherwise (`stand-in-design.md`, table of response 6, and example S25): the approval is `OPEN` with a hold of the request amount, and the hold counts when the account opens. Change: say that.

**6. The list of what interest must change misses its requirement line.** The author names §6.2 and example E49. That claim is right: §6.2 says such an account "is open on all of them", and E49 has a sum of 3,000 that becomes 1,000, since only 5 January counts. `INTEREST-030` states the old rule for "`R` is 8 or higher" and contradicts version 18 as it stands. So do the decision row on days before the opening and the reason given in the version 8 proof section for E49. The same lines are on `cc/v11-text`, `cc/rate-text` and `cc/statement-text`.

**7. "2 to 32 such days" (design §12, interest) is false for an account opened before the range.** Its opening day is never a closed day, so its first cycle has 1 to 31.

**8. Design §1 claims more about version 7 than is true.** "This is so for every stream whose accounts all open before a first TICK at `START_NS`", and "where the condition fails, version 7 cuts at least one statement that version 18 does not". Take a range that starts on 11 January and an account with cycle day 10, open before it. The opening day is its cycle day, so the condition fails, and the tables are equal. The same happens when the run ends before the opening day is closed. On 101 of the 784 streams of mine where the condition fails the two versions agree. The author's 113 failing streams contained no such case. Change: "the opening day" becomes "the opening day, when a step closes it"; that condition was exact on all 1,500 streams.

**9. "The opening day is the last day that the step closes" is false in two places.** Engine §12.2 ("Before the days, not between them") and proof §18.5 (first row of what is not claimed). A finding step at 12 January 05:00 stores the 12th and closes the 11th as its last day. The proof row also says the claim is false only "where TICKs are missing" and cites C6 to C8, in which none is missing.

**10. The table of wrong programs that pass every invariant is not complete.** Design §11 has four rows and proof §18.4 says that the table "lists them". The four are right, each is caught by the example named, and the design names them. Of 25 wrong programs of my own, nine pass every invariant on up to 24 streams each. Three are forms of rows that are there. A fourth, an open-to-buy cut off at 0 by the opening, shows only until the next step. Five are new:

- a request in the opening window is approved above the credit limit (R2 shows it);
- a request beside clearings from before the opening is judged by the full limit (R2);
- a repeated opening adds its limit to the open-to-buy until the next step (no example);
- a repeated opening forgets the holds of the window (no example);
- a wrong issuer is not looked at until the account is found (no example).

The vectors show every one of the 25. Change: add the rows, or begin the table with "among them", in both places.

**11. The examples leave combinations out.** No example sends a request to the wrong issuer around an opening, and none has a request after a repeated opening in the same window. Nine of my 25 wrong programs therefore pass all 37 examples. The two that matter most: one skips the route test until the account is found, and also passes all 60 streams of `misreadings 48`; three of the 160 vectors show it. The other adds the limit of a repeated opening to the open-to-buy and so approves purchases above the limit; four vectors show it. The mutant table of proof §18.7 has neither. Change: one example with a wrong issuer directly after the opening, and one with a request limit, a purchase, a second opening with other values and a request above what is left.

**12. Version 7 is still named alone in changed neighbourhoods.** `engine-specs.md`, Words: `REVERSAL` is the kind with code 8 "in a run with `R` 7", while `RUN-234` now says 7 and 18. `world-design.md` §15.2: the draws are made "in version 7 worlds only". §15.3: the reader refuses the eight lines "at another version" and `to_bytes` writes them "at version 7 alone"; `WORLD-506`, `-507` and `-510` say 7 or 18.

**13. Sentences are hardly protected.** I planted 28 errors in facts that the design, the lines, the decision, the engine and proof sections and the prose of the examples state. `openings_prose.py` and `openings_check.py examples` noticed none. Among them: the formula of `OPEN-005`, the comparison of `OPEN-011`, the count of 35 streams, a survivor of `R5-aimed`, "10 June". Four control errors in the tables that the script does read were noticed. I checked the 28 originals by hand and they are right. The author's page does not claim more than the script does.

## Places where the text was silent or double

- `OPEN-015` with a finding step that closes no day (finding 1). I met no other place where the lines left my model a choice.
- "First cycle": §1 lets it run from the opening day, §2 from the day after. The count of days is the same in both, and purchases of the opening day are in it either way.

## The seven hard places

1. **The old fault.** From the text of versions 1 to 5 and 7 alone my model cuts a statement for a day before the opening. My stream: cycle day 17, opened 19 March 09:30, no TICK from 16 March 12:00 to 20 March 06:00, one purchase of 20,000. Versions 1 to 7 cut 17 March, from version 2 on with a minimum of 2,500, and from version 3 on charge 2,500 for missing it. Version 18 stores 19 March and cuts 17 April first. My second stream (two months without a TICK) gives two such statements. The built program of this branch does the same: at versions 3 and 4 its reports show the statements of 17 March, and of 5 March and 5 April, and its exported tables equal my model's in all four runs in every byte but the run tag. (`--check-invariants` ends these runs with exit code 1, 256 lines for V2, V3 and V4. Those I looked at are late fees that the checker of this branch does not count yet; its code knows versions 1 and 2. It is no finding on this text.) Versions 1 to 7 keep their bytes: my model at 18 leaves their code untouched, and on 3,000 runs at versions 1 to 7 it equals both of the author's models.
2. **What 0 means, and the refused change.** The first departure is forced by what this version may use, and not beyond that.
   - *0 as "before the year", nothing else changed:* a step meets status 1 and 0 for an old account and for one opened a minute ago. My stream (opened 16 May 10:00, cycle day 15, no TICK from 14 to 17 May) then cuts 15 May: the fault stays.
   - *0 as "before the year or before the change", with a mark:* intake sets one bit on the AUTH slot of a new account and the finding step clears it. Then the change from 7 to 18 works: with a change at the CHECKPOINT of 15 May the statement of 15 May is kept, which the text's encoding loses. The costs are a byte that is not allotted, an intake that is no longer version 7's, VO2 and VO3 without force for old accounts, and one gap: an account opened under version 7 and not yet found at the change can still get the old fault once.
   - The text's choice is right for a year that starts at 18. The rejected option in the decision should name the mark, since it is what "to reverse" would cost.
3. **The fork on the opening day.** Finding 2, and the first fork below. Neither reading bills a day before the opening when messages carry the right time. With a wrong time the message reading can: stamped 13 May, read 16 May, cycle day 15, it cuts 15 May. The text's reading cannot bill a day before the message was read.
4. **The first cycle.** I rebuilt the expected values from Python's calendar and the rule "at least 21 days, always the same number". All 10,276 pairs of 2028 are right on my model with a TICK a day, and 1,708 more in a range that starts on 15 January and contains 29 February, with a TICK every six hours. The design's counts of lengths and of days to the due date are exact. The author's 10,276 are compared with a formula in the script that counts from the calendar and not from a model. The first late fee and its cap are as C1, C4 and C13 state them, on my model as well.
5. **Records around an opening.** All in my streams: 2,603 repeated openings, 1,896 gaps, 3,527 ignored TICKs, 581 accounts found by a step that closes no day, 462 on their own cycle day. A restart at every one of 52,340 barriers changed nothing.
6. **Pairs with other versions.** P1 to P4 are right. For versions not under this text: findings 5, 6 and 7. The credit-balance example is right: the sixth statement is that of 10 June, five months and a day after 9 January.
7. **Four planted misreadings.** Finding 10.

## What I ran

| What | Result |
|---|---|
| My model on the 37 examples, every value I could read, once plainly and once with a restart at every barrier | 4,162 values, 0 differences |
| My 1,500 streams at version 18, 246,011 records, 52,340 barriers | invariants of my own: 0 violated; restart at every barrier: 0 differences |
| The same records on the author's models A and B at version 18, at 7, and at one of 1 to 5 | 4,500 runs against each model, table after every TICK and CHECKPOINT, both sinks: 0 differences |
| The 160 vectors on my model | 80,716 records, 0 differences |
| First cycles against the calendar | 11,984 accounts, 0 wrong |
| Skipping every close after the first at version 7 | 17 of 60 streams end with another table; 1,917 barriers, no invariant of versions 1 to 7 violated. Design §8 is right |
| Requirement lines by script | 135 new, all `[ ]`, one "shall" each, no gap and no duplicate; none lost; no marker changed; 130 reworded, 69 of them `[x]`, as the author lists |
| The author's commands, in a scratch copy | `examples` 37 of 37 in both models, 1,576 values each; `vectors` 160, 0 differences; `compare 300 1000` 375 streams, 116,661 records, 0 differences, 0 violations; `pairs` 10,276, 0 wrong; `planted` 8 as stated; `raised` 1,356 numbers, 0 not noticed; `openings_prose.py` 328 raised, 0 not noticed; `openings_world.py` 9,237 records, W18 and W23 hold, floors met; `attacks` 12 targets for each of the kinds 69 to 72, as stated; `misreadings 48` 37 of 37 shown by a stream and by an example, the same four silent |
| The older checks at this head | versions 1 to 4: 34 examples; versions 4 and 5: 49; version 7: 47, and its prose check 268 raised, 0 not noticed |
| Errors of my own, 53 in all | 25 wrong programs planted in model B: each shown by the author's vectors, 9 by no example, 9 by no invariant. 28 wrong facts in the documents: none noticed (finding 13). 5 controls in checked tables: 4 of 4 tried were noticed, the fifth did not finish |
| `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` at `752a3bb9`, under the machine lock, 20:54 to 21:00 | 1,134 passed (826, 234, 74), 0 failed, 4 ignored; load 31 to 53; no suspend during the run |
| The built program at versions 3 and 4 on my two streams of the old fault | 4 runs; tables equal to my model's apart from the run tag |

**How independent are the author's two models?** Less than two models would be. Each is version 7's model A or B with about ten lines on top. Those lines do differ: A stores the day before the closed days from the timestamp, B after the step from the count of closed days. Both come from one author and one reading of the text, so they cannot show a misreading. My model rests on that of the version 7 inspector and shares no code with them.

**The reworded lines marked `[x]`.** They keep the marker by the rule at the head of each specs file: a version that the program does not follow yet is not counted. That is legitimate, and it means that no `[x]` says anything about version 18.

## Statements about outside sources

- **Confirmed** in the eCFR text of 2026-12-22: 1026.2(a)(4) and comment 2(a)(4)-3; 1026.5(b)(2)(i), (ii)(A)(1) and (2), with no exception for a first statement; 1026.5(b)(1)(i) and comments -1 and -3; 1026.7(b)(11)(i)(A) and comment 7(b)(11)-6; 1026.51(a)(1)(i); 1026.11(a)(3) and comment 11(a)-1. The hashes of 1026.6 and 1026.51 in §8.2 are those of the files I fetched.
- **Confirmed with a remark:** 1026.6(b)(1) to (5). The method of computing the balance stands below the table and not in it ((b)(1)(ii), (b)(2)(vi)).
- **Contradicted:** finding 4.
- **Silent:** the network manual and the rule books in `mc-docs`, by a search for account opening, new account and first statement.

## The nine forks

1. **From which day an account is open.** Taken: the day in which the window ends. It never bills too early, needs no byte that is held for something else, and survives a restart. Its price is higher than stated (finding 2). By my count, if settlement stops in the hour of an opening, one lost hour skips an owed statement for 0.14 % of openings, a lost day for 3.3 %, three days for 9.8 %. A specialist would expect the date in the issuer's books, and a statement for every cycle that ends with a balance. There is a third reading that the decision does not list: the day of the message, but no earlier than the window's first day and no later than its last. It skips nothing when an honest message is read in its own window (corrected in the second look: a late one can skip), and a wrong date can move the day only inside the window. It needs two bytes on AUTH. A reading that keeps the message's day in program memory is not possible: in my stream a restart between opening and step gave another table.
2. **No statement on the opening day.** Agree. Ten hours are no cycle, and it makes `OPEN-013` true.
3. **No least length.** Lawful, and the due day stays 22 to 25 days away. Issuers would usually carry a first cycle of a few days into the next one. Cheap to change.
4. **Minimum and late fee not lowered.** Agree. The cap at the missed minimum already protects small balances.
5. **Records from before the opening.** Agree for the card year. A real issuer would hold a clearing without an account in suspense and return a payment.
6. **Earlier versions keep the fault.** Agree; recorded results rest on it.
7. **No change into the version in mid-year.** Agree, as a consequence of the bytes given. Hard place 2 has what allowing it costs.
8. **What is left out.** Agree. 1026.52(a), the limit on fees in the first year, belongs in the list as well; late fees are exempt from it.
9. **The test world's shares.** Harmless; they are named as invented.

## Common conditions

- Allotment: LEDGER `30..32`, VO1 to VO5 and HR-O1 to HR-O7 are used, and nothing given to another area. The entry of `ALLOCATION.md` that the author questions was settled at 16:45: the two bytes belong to openings alone. LEDGER `28..30` is given to stand-in completed, while `rules-design.md` §12 lists it under "the rest of the account under Regulation Z".
- No card network is named in a specs file. The decision reads cold.
- The changes to shared files are needed, with finding 12 as what was missed.

## What collides at the merges

**Ids that must move.** 110 ids outside `RULES-OPEN` are the next free ones on this base. Of them these are also taken on: `cc/v8-text`, `cc/v11-text`, `cc/rate-text`, `cc/statement-text` and `cc/fop-text` 105 each; `cc/v9-text` 108; `cc/v12-text` 107; `cc/year-change-text` 62; `cc/v6-text` and `cc/standin2-text` 8 each; `cc/v13-text` none so far. They are `OPS-090`, `-091`; `TICK-044` to `-049`; `SETTLE-095`, `-096`; `RUN-236` to `-238`; `WORLD-549` to `-601`; `PROOF-1374` to `-1417`. Every branch with a new world section also has mutation kinds 69 to 72, W23, world §16, engine §12 and proof §18; `cc/fop-text` has the four kinds alone. Draw concern 16 is taken by `ADVICE_DELAY` on `cc/v6-text` and on the texts that stand on it; `cc/v8-text` left it free for that reason and took 17. `OPENING` needs another number, and with it the digest of the set `openings` changes.

**Sentences that become untrue with versions 6 and 8 to 17**, beyond the lists on the author's page:

- `rules-design.md` §1 ("none have the numbers 8 to 17"), design §1, X1 with its last sentence, `RUN-231`, engine §12, world §16, proof §18 (all refuse 8 to 17).
- Design §1 and `OPEN-015`, engine `OPS-090`, `SETTLE-095`, `RUN-236`, `PROOF-1398`: the neighbour is no longer version 7 but 17, and `LEDGER`, the record kinds and the order of the step are no longer those of 7.
- `OPEN-001` and engine §12.4: bounds and `slot_count` are those of version 7. Versions that add slot kinds change the formula.
- `OPEN-002` ("every other byte as `WIRE-104` says"): interest takes `40..48` and `57`, stand-in completed `28..30`; `cc/v8-text` ends `WIRE-104` at 7.
- `OPEN-009` (the order of `LIFE-072`) and `OPEN-021` (the invariants that `LIFE-113` names).
- Design §4, first row: a request for an account that is not open can then be approved by stand-in, or declined with codes of the front of the path and of tokens, before code 3. Refunds, credentials and offers are missing in the table.
- Design §9 and `SWITCH-037` ("every other but that from 4 to 5"), if another change of version is allowed.
- World §16.3 to §16.5: "the 30 lines of versions 2 to 7, and four more", "the 68 kinds of version 7 and four more", the lists of W properties; the first statements of the set `openings` once interest exists.
- The statements after the first in the examples stay right at an interest rate of 0 alone.
- 113 lines of the specs files say "7 or 18" or "7 and 18" (92 world, 10 engine, 9 proof, 2 rules), and 42 lines of the designs.

## For the builders

The author's list of Rust places is right. To add: `src/wire/layout.rs:475` (LEDGER has three layouts, and `layout()` gives an unknown version that of 1) and `:677`; `src/wire/plan.rs:21` and `:245`; `src/settle/settlement.rs:350` to `:354` (the condition of the close); `src/world/params.rs:297`, `:547`, `:613`; `src/proof/cli.rs:148` to `:151` (takes 1 and 2 only) with its usage text; `src/world/mutate/targets.rs`; `src/proof/compare.rs`; tests that state the reserved bytes `28..32`: `tests/wire.rs:1629` and `:1631`, `oracle/src/settle/tests/approval_life.rs:651`, `oracle/tests/payments_with_settlement.rs:360`. Two Rust tests read a document of this branch, the two the author names.

## Not verified

- The other Rust test targets were not run; none of them reads a document of this branch.
- The Rust pipeline and oracle at version 18 do not exist; everything said of them is text.
- The world `openings` on `world::generate`: only the author's Python generator made it.
- The merges were compared by id and by search, not tried.
- That the manuals are silent rests on a search of their text.
- Four files that I first wrote into the shared scratch folder (`eng.diff`, `wd.diff`, `ws.diff`, `pr.diff`) I moved into my own directory at once. I did not check whether files of those names were there before.

## Second look

Head `26567cd3`, three commits after `752a3bb9`. The older parts of this page are left as they were, except for one sentence on the third reading that was wrong (below).

**MERGE, once `cc/v7-text` at `de7851bc` is part of it.** The two blocking findings that belong to this text are closed. The third is closed on `cc/v7-text` by `LIFE-117`, and code lanes need both together. No rule and no example value is wrong. One figure on the author's page is wrong by a factor of six and has to be corrected before Julian decides the main fork: the statements left out that were owed are 150, not 25.

### The blocking findings

1. **`OPEN-015`: closed.** I evaluated the new line word for word on my 1,500 streams, against real runs at versions 7 and 18. It holds on 817, and the two versions are equal on all of them. It fails on 683, and they differ on all of them. On the author's 1,150 streams at version 18: 703 hold and are equal, 447 fail and differ. There is no stream where it holds and the tables differ. (The author's 726 and 424 are of another set of seeds.)
2. **The price of the main choice: closed in the documents.** C16 and C17 come out on my model with every stated value. The decision, design §5.4 and §13.2 say that one missing midnight TICK is enough and that a late message needs none.
3. **The start of an approval's term: closed on `cc/v7-text`, not yet here.** `LIFE-117` sets `settled_s` to `now` when the confirm rule opens or declines an approval. P1 follows from it: 12 days after 31 December are second 1,036,800, and seven days more are 1,641,600, the step of 19 January. R2 and P4 follow too: their holds are confirmed on 10 January at 15:00, run out on the 17th at 15:00 and end with the step of 18 January, before the values stated for the 21st. **P2 rests on the line as well**, which the author does not name: without it the hold would end at once, and `open_to_buy` on 13 January would be 38,000 and not 20,000. A trial merge of the two heads has conflicts in two files, `approval-parts-specs.md` (`LIFE-095` and `LIFE-096` side by side; both changes are needed) and `world-design.md` (two paragraphs that list versions).

### The figures of the main choice

Measured with my model, with one run for each of the three readings.

| | Author's figure | My model, author's 1,250 streams | My 1,500 streams |
|---|---|---|---|
| Accounts found | 2,219 | 2,219 | 2,739 |
| First statement left out by the stored day | 154 | 154 | 361 |
| ... with more than $1 on the account at that cycle's end | **25** | **150** | 342 |
| ... of these, cut by the day held in the window as well | not given | 137 | 304 |
| First statement later by the day of the message | 256, all dated ahead | 256, all dated ahead | 70, all dated ahead |
| First statement left out by the day held in the window | 13 | 13, all from late messages | 44, all from late messages |
| Latest first closing day after the message | 63 days | 63 days | 64 days |

**Why 25 is wrong.** `price` in `openings_check.py` reads the balance from model B with the misreading "the day the message states" planted. That model stores the day only after the finding step has closed its days, so the finding step never cuts a statement of the account it finds. The figure therefore counts only cycle days that a later step closes. The author's own model at version 7 shows it: it cuts all 154 statements, and 150 of them carry more than $1. In 128 of the 154 cases the finding step closes the cycle day, and the author's count contains none of these.

Smallest change: 150 in the table of "Fix round", item 2, and in `price` a balance taken from a model that finds the account before the days. No file under `docs/` states the 25. The sentence that the figures "do not make the working reading indefensible" should be read again with 150: nearly every statement that is left out was owed.

**What the words count.** "Owed" means more than $1 either way on the account at the end of the first cycle, as the day of the message would open it. 12 CFR 1026.5(b)(2)(i) also names a cycle "on which a finance charge has been imposed", which the card year does not have at version 18. "Dated ahead" means that the message states a day after the one on which its window ends. All other rows are of hostile streams and are no rates of a real year.

**"The cardholder pays later and never more" holds** where I could test it: of 4,279 accounts whose message is not dated ahead, none was charged more in late fees by the stored day than by the day of the message, 45 were charged less.

### The decision page and the third reading

The page is now an honest account. It has the case with its dates, the shares, the departure from 1026.5(b)(2)(i), and the reading that would be looked at first if the choice is reopened. The third reading is stated fairly. Two refinements, neither needed for the merge:

- "As the option before" is not quite so. The day held in the window *can* leave out a statement with an honest date, when the message is read after a midnight (C17; 13 of 2,219 accounts). The row's last sentence implies it. My first report said that this reading skips nothing with honest messages. That was wrong.
- The day of the message can also bill for a day that was over when the message was read: 3 of 2,739 accounts on my streams, which date messages back by up to 26 hours. The author's streams date back by three hours at most and show none.

What the regulation says against each, in its own words:

- **The stored day** departs from 1026.5(b)(2)(i): a statement is due "for each billing cycle at the end of which an account has a debit or credit balance of more than $1". It never goes against 1026.52(a)(1).
- **The day of the message** meets the first with honest dates. It can go below the floor of 1026.52(a)(1), "no earlier than the date on which the account may first be used". That clause is written for first-year fees, and comment 55(b)(3)-7 takes it over for rates.
- **The day held in the window** can lie below that floor only inside a window with missing TICKs, and it keeps 137 of the 150 owed statements.

**My order for a specialist:** first the message's day held inside its window, because it keeps nearly every statement that is owed and a wrong date can do harm in one window only, for two AUTH bytes and a change at intake. The stored day comes second and is defensible as built, since it errs for the cardholder and only after a missing TICK or a late message; the bare day of the message comes last.

### The findings that did not block

- **4, 5, 7, 8, 9:** closed. The condition of finding 8 is the one measured above.
- **6:** closed as far as this branch can. `INTEREST-030`, E49 and the two rows are among the author's needs, with the right change ("17 or lower", and a line for 18 with `d >= D`).
- **10:** closed. The table now begins with "Among them", and `openings_prose.py` confirms its values.
- **11:** closed. Of my nine wrong programs that no example showed, R10 shows one and R11 four, among them the two that mattered most. Two of the other four break invariants on the payment numbers and one breaks VL5 and VO5. The last, an open-to-buy cut off at 0 by the opening, is wrong only until the next step; no example and no invariant shows it.
- **12:** closed at the places I named. Two more were there before and I had missed them. World design §7.1, "Kinds": the text gives version 18 the codes 5 and 6 and "with 7 also 8", while `WORLD-511` and `-514` count code 8 at version 18 as well. World design §15.5: `clearing_above_approval` "aims at version 7 only", while `WORLD-527` says 7 or 18. Smallest change: "7 or 18" and "7 and 18".
- **13, partly:** accepted. The formulas and facts most likely to go wrong are checked now, and the page says that the rest are not.
- **LEDGER `28..30`, refused:** accepted. It belongs to the merge that brings stand-in completed.

### A change of version in mid-year

Design §9 and `cc/year-change-text` at `79daa218` agree. §9 gives that text's condition 3 in its own words and comes to the same result, and the table "Later areas" there has the same reason for openings. One remark on the author's page is not so at that commit: `SWITCH-037` has the same words on both branches. What is new there are other lines, `SWITCH-057` and `-082`.

### What I ran

| What | Result |
|---|---|
| My model on the 41 examples | 4,554 values, 0 differences |
| 150 new streams of mine, with the author's models A and B at the new head | 25,523 records, 5,184 barriers, a restart at each: 0 differences, 0 violations; versions 1 to 5 and 7 compared as well |
| The new `vectors.json` on my model | 160 vectors, 85,690 records, 0 differences |
| The author's `examples`, `vectors`, `openings_prose.py`, `planted`, `price 1000` | 41 of 41 on both models; 160, 0 differences; 348 raised, 0 not noticed; 8 right; the figures above |
| The mutation kinds of the world (`attacks`), which the author did not rerun | kinds 69 to 72, 12 targets each, the same numbers as at `752a3bb9` |
| Rust | no run needed: `world-specs.md` is unchanged, and so is the table of `proof-design.md` that `tests/proof-errors.rs` reads |

The long runs ended at 21:37 on 30 December, before the suspend of 21:43. The others ran on 31 December, without a suspend.

**Not verified:** `misreadings 48`, `compare`, `raised` and the older checks were not repeated at this head; models A and B and the invariants are byte for byte those of `752a3bb9`. The joined line `cc/line-in-v7-text` was not looked at. The trial merge wrote loose objects into the shared repository and moved no branch.

---

## Third look: `cc/openings-text` at `a2570ddc`

**Verdict: MERGE, under the same condition as before:** `cc/v7-text` `de7851bc` has to be part of the branch, and at `a2570ddc` it is not. The rule has one reading, and the author's figures are right. Two things should be done first, both in words only: `OPEN-020` needs its last clause changed (finding 1), and the fork for the owner needs three costs that it does not name (below).

### The rule as written

`OPEN-005` has one reading. The opening day is the stated day, but no later than the day of `S − 1` and no earlier than the day of the `last_settle_ns` before the TICK. The line names that field itself, so at the first step of a run its value is 0 and nothing bounds the day from below. After a restart both inputs, `stated_day` and `last_settle_ns`, come from the table, so nothing depends on the process. A repeated opening leaves `stated_day` alone by `AUTH-006`.

I worked three cases of my own by hand and wrote the values down before I changed my model. `START_DAY` is 1 January 2028. The model gave every value.

| Case | Opening read / stamped, cycle day | Finding step | `stated_day`, `opening_day` | First statement: closing, cut, due |
|---|---|---|---|---|
| A gap of several days, no TICK from 14 Jan 18:00 to 19 Jan 07:00 | 18 Jan 09:00 / 16 Jan 08:00, 17 | 19 Jan 07:00 | 17, 17 | 17 Jan, 19 Jan, 12 Feb |
| The first step of a run, no TICK before 6 Jan 12:00 | 3 Jan 10:00 / 31 Dec 12:00, 1 | 6 Jan 12:00 | 1, 1 | 1 Jan, 6 Jan, 24 Feb |
| A restart after the CHECKPOINT of 20 Jan 22:40, next TICK 22 Jan 03:00 | 20 Jan 22:30 / the same, 21 | 22 Jan 03:00 | 21, 21 | 21 Jan, 22 Jan, 16 Feb |
| The same, stamped a day early | 20 Jan 22:30 / 19 Jan 09:00, 21 | 22 Jan 03:00 | 20, 21 | the same |

C14 and C16, which nobody had worked blind, I also worked by hand from their records alone: the opening days, the first statements and the first late fee. All agree with the file.

### The price

**The author is right about the first window, and I was wrong.** My 137 came from a window that begins on `START_DAY`. The text has no such bound, and design §5.1 says so. With the bound taken out, my model gives the author's figures; with it, it gives my old ones.

| | Author's 2,219 accounts, by the author | The same, by my model | My 2,739 accounts |
|---|---|---|---|
| First statement lost by the last day of the window, of these owed | 154, 150 | 154, 150 | 361, 342 |
| First statement lost by the held day, of these owed | 5, 5 | 5, 5 | 43, 37 |
| Owed statements that the held day keeps | 145 of 150 | 145 of 150 | 305 of 342 |
| The same with a first window from `START_DAY` | | 137 | 304 |
| Latest first closing day of an account | 32 days after the message | 32 | 33 |
| Accounts with more, with fewer late fees than by the last day | 12, 0 | 12, 0 | 24, 0 |

My streams lose more because they stamp messages up to 26 hours early.

### The costs, and what the owner is told

**The two costs that the author found are real, and the fork does not state them.** They stand only under "Second round" in `FOR-INSPECTOR.md`. Fork 1, the decision page and design §5.4 speak of a date "too early by mistake", with C19 as the case, which is two days early.

- **A few hours are enough.** The author counts 16 of 148 added statements that are for the very day of the opening. I can place an opening in a stream only by the records next to it. That gives 19 of 149 for that day and 3 more that I could not place to the day. This agrees in size and is no exact confirmation. For a specialist it matters because a sender that stamps in local time, or whose clock runs behind, is early for every account and not for one.
- **More late fees.** 12 accounts pay more and none pays fewer. The pages give no such count.

**A third cost, which neither of us had counted: some of the "owed" statements bill nothing from their own cycle.** What is booked in the gap stands on the first statement, also a purchase from after its closing day. Design §5.1 says that. But then "more than $1 on the statement" does not show that anything was owed at the end of that cycle. Of the statements that the held day adds and that carry more than $1, this many contain no purchase that was cleared on or before the closing day:

| Streams | Added, with more than $1 | Nothing cleared by the closing day |
|---|---|---|
| The author's mixed and regular ones | 145 | 9 |
| Mine | 306 | 37 |

(**These two counts, 9 and 37, are wrong. See "After the third look": 3 and 13.**)

So the gain of the held day is a little smaller than 145. An older account is treated in the same way, so this is no fault of the rule. It is a fault of the word "owed" in the fork.

**Two smaller effects**, for completeness:

- The added first statement also starts the count of a request limit again. 7 of the 2,219 accounts get a request approved that the last day would decline, and none the reverse.
- A wrong first date cannot be put right by a second message (R12). The fork does not say so.

**A stamped day ahead of its window** costs nothing new. The held day is then the last day, as before.

**Smallest change to fork 1**, after "nobody notices (C19)": "A stamp a few hours early is enough when it crosses a midnight in a gap: 16 of 148 added statements. 12 accounts pay more late fees than by reading 2 and none fewer. In 9 of the 145 owed statements that reading 1 keeps, every purchase is from after the closing day. A second opening message does not correct a wrong date." The first two belong in design §5.4 as well.

### Findings

1. **`OPEN-020` (VO5) has two readings.** It ends "for the first effective TICK that stands after this record and before the barrier, and for the last effective TICK before that one, or 0 when there is no such TICK". "Such" can mean either TICK. A builder who takes the nearer one demands 0 for every account that the first step of a run finds. I built that checker: it reports VO5 wrongly in C9, C14 and X3. Smallest change: "with `last_settle_ns` 0 when no effective TICK stands before that one; or 0 when no effective TICK stands between the record and the barrier". The row VO5 in design §8 has the same words.
2. **`PROOF-1405` leaves a case open.** VO5 and VO7 are to be named as skipped "if the invariant checker has no earlier image". The planted row for VO4 judges an image that has an earlier one and no ingress. There the line asks for nothing, and a checker that stays silent about VO5 and VO7 satisfies it. Smallest change: name VO4 where there is no earlier image, and VO5 and VO7 where there is no ingress, as two conditions.
3. **`OPS-092` does not say which openings.** `OPS-059` says "a `LIMIT_SET` that passes every application check"; `OPS-092` says "receives an `ACCOUNT_OPEN`". In the pipeline `card.edge` rejects the others first. For a direct call with a timestamp before the range the value does not fit the field, and the line gives no answer. Smallest change: the words of `OPS-059`.
4. **One sentence of design §5.4 is untrue for the first window.** A statement for too early a day "can reach back to the last TICK before the message and no further". Before the first TICK of a run it can reach back to the first day of the range. Smallest change: add that.

**Lines with more than one behaviour.** New in this round: `TICK-037` (two byte ranges, each with its own versions) and `OPEN-030` (status 1 and status 0). Lines that had two and grew: `RUN-236`, `OPEN-021`, `PROOF-1407`. I found no fork in any of them.

The other new and reworded lines gave me one reading each. `WORLD-599` holds for all 12 targets tried.

### What I ran

| What | Result |
|---|---|
| All 46 examples on my model, changed from the text before I opened the author's changed models | 5,032 values, 0 differences; C18, C19, C20, R12 and R13 among them |
| The new `vectors.json` on my model | 160 vectors, 90,918 records, 0 differences |
| 150 streams of mine, with the author's models A and B, a restart at every barrier | 25,523 records, 5,184 barriers, 0 differences, 0 violations of VO1 to VO7 or the older invariants |
| `OPEN-015` as reworded | exact on my 1,500 streams (942 equal, 558 not) and on the author's 1,400 (957, 443) |
| 21 wrong programs about the two days, from the table of `proof-design.md` §18.7 | each noticed by a stated value of the example that its row names |
| Five planted images, the new rows and VO5 | the invariant of the row reports each; the two for VO6 also break VO7, which those rows do not evaluate |
| The author's `examples`, `planted`, `openings_prose.py`, `attacks` | right; 399 numbers raised, 0 not noticed; kinds 69 to 72 as the text says |
| Rust | no run needed. `git diff` shows that the lines of `world-specs.md` and the table of `proof-design.md` that Rust tests read are unchanged |

**Not verified:** the author's 16 to the exact number (its script for the place of an opening would confirm it); the shares by reading 3 for the misdated accounts (32, 0, 65 and 6, 69, 30); `compare`, `raised` and `misreadings` at this head; a trial merge at this head.

---

## After the third look: `cc/openings-text` at `10ed4274`

**The third cost is 3 of 145, not 9. The author is right.** My script read the clearing time that the approval holds at the end of the run, which is that of its latest part. I counted again from the accepted clearing records, each part by itself. In all 145 cases the parts add up to the purchases on the statement.

- Six of my nine had a part cleared by the closing day: `mixed 236`, `312`, `383`, `434`, `654` and `863`, with 20, 123, 10,320, 14,001, 400,135 and 90 cents by then.
- The other three, `mixed 424`, `498` and `762`, had no purchase by then, but each had a payment of more than $1, so a balance stood on the account.
- Purchases less payments dated by the closing day come to $1 or less, either way, on three accounts: `mixed 202`, `236` and `637`. Only `236` was among my nine. This is the measure that the regulation asks for, and the 3 that the fork states.

On my own streams the same measure gives 13 of 306, not 37.

**`OPEN-020` is closed.** It now says separately what holds without an earlier TICK (`last_settle_ns` is 0) and without a TICK after the message (the value is 0). The row VO5 says the same. C14's new sentence requires `opening_day` 1 of slot 3; the other reading requires 0 there and rejects the right table.

All 46 examples at this head: 5,032 values on my model, 0 differences. My model does not read C14's new sentence about VO5; I compared that one by a script of its own (`vo5b.py`).
