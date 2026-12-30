# Review of the decision draft "stand-in completed, and a change of version in a running year"

30 December 2026. Read: `docs/intent/gym/card-year/decisions/stand-in-complete.md` on `cc/sk-standin-complete` at `e5780c61`. The reviewer did not write it. No Rust was built or run; the hand cases were checked with a short Python script.

## Verdict: ACCEPT-WITH-CHANGES

A rules text may be written from this draft once the eight findings of section 1 are closed. All eight can be closed in the document. None overturns a recommended direction, and none needs an engine change.

- **Limits over a block of days (A2, B2)** are sound, new, and the strongest reason for the area. All worked cases L1 to L8 are right.
- **The change from version 5 to 6 with a successor manifest (F2, G3, H3)** is sound in outline. Its description of what remains wrong after the levelling is incorrect, and the manifest as listed is not enough to start a run.
- **The late answer (D3, E3)** is the weakest part. It rests on a premise nobody has checked, a simpler option is missing, and the new hold it creates has no complete rule.

"No engine change" is correct. I checked it against the code (section 6).

Paths are under `docs/intent/gym/card-year/`. "Version 6" and "version 7" are the texts on `cc/v6-text` (`11759274`) and `cc/v7-text` (`8836746e`).

## 1. Findings to close before a text is written

### 1. The hold that a late yes creates after a network refusal has no complete rule, and what is said clashes with version 7

**Place.** Choice E, the table "What the advice then says" and the paragraph below it; §4, "The confirm rule follows the table of choice E".

**What is wrong.** This hold can be open for days. The draft gives one outcome for it, "released, state `REVERSED`", and leaves these open or answers them twice:

| Situation | Draft | Version 4 or 7 |
|---|---|---|
| The merchant charges while the hold is open | "posted and marked `NO_APPROVAL`". State and hold not given | Version 7 posts to an `OPEN` approval without a flag, and its V8 demands `flags = 0` while `OPEN`. A first part with more to follow would leave the approval `OPEN` with a flag |
| The charge comes after the release | `NO_APPROVAL`, "whatever the issuer thought" | Version 7, table "Post": a charge to a `REVERSED` approval gets `AFTER_END` |
| The charge comes after the hold expired (advice lost) | `NO_APPROVAL` | Version 4: `AFTER_END` |
| The advice comes after the hold expired | named as an attack, no outcome | — |
| Advice and charge in one window, or advice at the step that ends the term | no order given | Version 7 has a fixed order: confirm, post, release, over-clearing, expire |
| The advice is there before the hold would be placed | "none is placed". Final state not named: `DECLINED` or `REVERSED`? | — |

The draft says that `REVERSED` fits because it means "nothing charged and nothing left to claim". Version 7's invariant VP2 says more: `REVERSED` implies `response = APPROVED` and `reversed_amount >= request_amount`. Neither holds here. The confirm rule also applies to `PENDING` approvals only, so releasing an `OPEN` one is a new rule and not a row of that table.

**Smallest change.** Add a table for this approval: state (`PENDING`, `OPEN`, `REVERSED`, `EXPIRED`) against event (advice, charge, reversal, end of term), with state, flag and hold in each cell. Say where the release stands in version 7's order. Name V8, V10, V11, V28 and VP2 as invariants that change. If finding 2 leads to option E4, this finding disappears.

### 2. Questions 7 to 9 rest on a premise that is not asked, and the option that avoids the harm is missing

**Place.** Choice E; questions 7, 8, 9.

**What is wrong.** Question 7 says "We assume that the issuer does not know that it was too late". This assumption alone creates the harm of R3 to R5. It is stated under "Rests on" and is not a question. A specialist will probably attack it first: to my general knowledge, networks tell an issuer at once that its response came too late. I have no opened source for that, and the manual is silent.

If the issuer is told, a fourth option is the natural one:

**E4. The late yes reserves credit only where the network had approved.** On a request the network refused, the late yes is dropped.

| Case ($500 left, as in the draft) | E3 | E4 |
|---|---|---|
| R1. Both yes, $200; then `Q` $400 | `Q` refused, $300 left | the same |
| R3. Network no, issuer yes, $250; `Q` $400 next day | approved, if the advice came | approved |
| R4. As R3, advice lost | **`Q` refused for 7 days** | approved |
| R5. As R3, `Q` in the same window | **`Q` refused** | approved |
| R6. Both yes, advice lost, charged on day 3 | `Q` refused, no mark | the same |

E4 removes the only case in this area that hurts a cardholder. It keeps the gain over E1 (R1, R6). It needs one response code and not two, no advice for refusals, and none of finding 1. Its price is one attack fewer: a hold that a later message has to release.

**Smallest change.** Add E4 to the tables. Put the premise as a question of its own, before question 7: *"Is an issuer whose answer came too late told so at once?"* If yes, E4; if no, E3. Until a specialist answers I recommend E4. It is the cheaper reading to reverse, since moving to E3 later adds a code and a rule and takes nothing back.

### 3. What a late answer may contain, and what happens when it contradicts its request, is not said

**Place.** Choice D, D3 and "What the late answer meets"; §4, "Record".

**What is wrong.** The late answer "repeats the payload of the request". The amount is not in the payload but in `primary_value`, and the draft does not mention it. A record reaches one slot, so nothing at intake can compare the two amounts. A hostile stream can therefore do this:

- Credit left: $50. `P` for $200 is late and the network refuses it. The late answer names $1.
- The issuer decides on $1: yes. $1 counts as reserved in the window.
- The step places a hold of the recorded amount, $200. Credit left is −$150. The next purchase is refused although nothing was bought.

The books also disagree by $199, so `recon_breaks` should rise by 1. The draft does not say so.

Three smaller gaps of the same kind:

- **A repeat with another amount.** The draft says that one thing can turn a late no into a yes within a window, the opening of the account. A second late answer with a smaller amount does it too.
- **Another issuer number** in the late answer: which rule applies?
- **The answer time.** The request may say that the issuer never answers (4,294,967,295 in version 6), and a late answer follows all the same.

**Smallest change.** State the outcome of each, with the hold being the recorded amount as everywhere. Add them to the well-formed properties and to the attack table.

### 4. The levelling rule: what remains wrong is described incorrectly

**Place.** Choice G, the paragraph after N1 to N4, and "What holds, and from where".

**What is wrong.**

**(a) The error is not always on the side of a refusal.** The draft says that what is left under G3 is N2, that it needs a repeat, and that it ends in a refusal. A fifth case ends in an approval. `E` lies inside a window. Before `E` the account has made requests 38 and 40, so 39 was overtaken. After `E`, 39 arrives late, for $200.

| | `network_next` before 39 | Answer to 39 |
|---|---|---|
| G4, or a whole year of version 6 | 41 | code 7, declined as overtaken |
| G2 and G3 | 0 | **code 6, approved, sent to the merchant** |

My script confirms it. Nobody is approved twice, but the two runs differ in egress and in an approval. The draft lists "in the middle of a window" as a place for `E`, so this case is in its own scope.

**(b) "First step" and "first accepted TICK" are used as if they were one.** An accepted TICK that is not effective closes no window but does write the run tag (`src/settle/settlement.rs`, the `else` branch of `on_tick`). If the text ties the levelling to the first settlement step, one ignored TICK before it overwrites the old tag, and the numbers are never levelled. Question 13 says "settlement step".

**(c) Version 6's invariants change.** VS1 (`STANDIN-073`) is claimed at every barrier of every stream. In a changed year it is false from `E` to the first accepted TICK. The draft says so, but not that version 6's line must be bounded. VS6 (`STANDIN-078`) lets the counters exceed the egress only when a late request beyond the log exists. Case N2 raises them without one, so VS6 is violated in a right run. The draft does not mention VS6.

**(d) The comparison masks more than the tag.** The table of choice H says "the 8 bytes of the tag masked". For 5 to 6, `network_next` differs from a throughout run at every barrier up to the first accepted TICK after `E`. Choice F calls equality with a throughout run "the sharpest test wherever no record before `E` is treated differently". For 5 to 6 that is never so once an account has made a request.

**Smallest change.** Add the case as N5. Write "first accepted TICK, effective or not" everywhere. Name VS1 and VS6 as lines to bound. State the mask for 5 to 6.

Two points in this area are right. `max` is the correct operation in every state version 5 can leave. And the rule survives a kill, because tag and numbers are committed in one table.

### 5. The successor manifest as listed cannot start a run, and the exception in the image check is wider than one image

**Place.** Choice H, "What a successor manifest holds" and "What a start accepts".

**What is wrong.**

**(a) The parameters are missing.** The list has "its own version, the parameters that version adds". The common ones (accounts, dates, `N`, fees, term) are neither listed nor said to come from the first manifest, whose text is not in the new directory. The start then cannot derive the slot count. It also cannot check condition 2 of choice F, that the common parameters are equal.

**(b) The start could find a wrongly named first version, and the draft says it cannot.** The identity is the SHA-256 of the manifest's text, which contains `rules_version`. If the first manifest is copied into the new directory, the start can recompute the identity and read the version. That moves one of the five forgeries from "the oracle" to "the start".

**(c) The exception lets through an image that it should refuse.** Accepted is an image with the old tag that is "later than `E`" with no accepted TICK between. Construct: the first run is continued under its own manifest past `E` to a CHECKPOINT with no TICK between, and that image is copied into the second directory. Tag, slot count and barrier record all fit. The start accepts records after `E` that were applied under version 5. The draft's own planted defect ("a tag exception that accepts any image of the first part") describes this. The attack table also lists "the same with an altered root" for such an image, but there is nothing to compare that root with.

**Smallest change.** Copy the first manifest into the directory and check it. Require the second stream to have an accepted TICK between `E` and the next CHECKPOINT, which every well-formed stream has, and refuse any other. Then exactly one image may carry the old tag: that of `E`, with the root the manifest names. The command copies only that image.

### 6. The witness: demanded where no generated stream can have one, and overlooked where every stream has one

**Place.** Choice H, "Which of the two forgeries it closes"; §4, Landing 1; §5, item 3.

**What is wrong.**

**(a) From 4 to 5.** The comparison "fails … when the first part has none". The witness is a `LIMIT_SET` in a version 4 part, which is a dead letter there. `generate` fails with exit 70 when the model dead-letters any record of a well-formed stream (`world/world-design.md` §4.5). So no generated year can hold a witness, and every generated year would fail the comparison.

**(b) From 5 to 6.** Landing 1 says that answer times above 0 begin after `E`, which rules out the draft's kind of witness here too. But none is needed. Version 6 writes `network_next` on every accepted request, and version 5 leaves it 0. The table at `E` therefore shows which rules ran, as soon as one request stands before `E`. This is the best argument for this pair, and the draft does not make it.

**(c) The claim is stated without its condition.** Landing 1 claims that "its bytes show that the old rules ran up to the change". By choice H that is true only with a witness.

**(d) "Was the change unknown when the first part ran? Yes"** is attested, not observed. Nothing in the bytes shows that the first manifest was written first. By the draft's own criterion K1 it has to say so.

**Smallest change.** Demand a witness of the comparison as a whole and not of each stream, and say that a hand-made or edited stream carries it for 4 to 5. State (b). Put the condition into the claim.

**The two statements in the brief, tested.**

- *"Closed only with a witness."* True, in this sense: a program that applies the new rules leaves other bytes. A program that applies the new rules and special-cases the witness leaves the old rules' bytes and passes. The draft says this. "Closed" should read "shown false by the bytes".
- *"Hand-written evidence is narrowed, not closed."* True. The five forgeries in the table behave as described, apart from (b) of finding 5.

### 7. The block of days: one invariant is false, and two bounds are missing

**Place.** §4, "Invariants"; "What is needed".

**(a) "Replaying the blocks over the network's approvals of an account breaks no limit"** does not hold. The network also counts approvals beyond the sixteen entries of the decision log, which leave no approval behind (HR-S11 of version 6). Such an approval can open the block.

- Day 1: sixteen small requests answered in time in one window, then a seventeenth, late, for $1. The network approves it, and the block opens. No approval shows it.
- Day 2 (limit $750 in total): late requests of $200, $200, $200, $100. All approved, $701 in total.
- Replay from the approvals: the block opens on day 2, whose limit is then $500. The third brings $600. **Violation in a right run.**

Such a stream is well formed: version 6 §11 allows an approval beyond the log. VS4 of version 6 survives it, because leaving approvals out can only lower a daily sum. With a block it also moves the days.

**(b) The limits must not fall from day to day.** With $500 and then $300, an account that used $500 on day 1 stands above its limit on day 2, and "sum and number are within the limits of the block's day" fails. The draft allows any six values.

**(c) The accepted range of the count shrinks** from 0–255 to 0–31. The draft gives the bound but not that it changes a parameter version 6 already has, nor that a run with a higher count cannot change into the new version.

**Smallest change.** Judge the block from ingress and egress like VS6, or exempt accounts with a late request beyond the log. Require limits that do not fall. State the new range.

### 8. A landing without a rules version needs a place in the scheme

**Place.** Choice J.

**What is wrong.** The draft says that the change of version "adds no rules version". But it changes what a run with `R = 6` does (the levelling at a TICK), two invariants of version 6, and the refusal line `SWITCH-037`. In this project an outcome is a function of the run parameters and the records. Two runs with `R = 6` over the same stream would now have different tables, depending on something that is no run parameter.

It is well defined if the text says three things:

- The predecessor's version and `E` are run parameters. They are absent in an ordinary run, and the oracle receives them.
- The levelling belongs to the pair 5 to 6 and not to "version 6 or higher".
- `--apply-rules` stays as it is, and a run with a successor manifest accepts no version but its own.

**No recorded digest or pin of versions 1 to 5 moves.** A manifest's identity is a hash of its own text, and an ordinary manifest's text does not change. The new form must be refused by readers that do not know it, by a `kind` or `format` of its own.

**Collision.** The texts of versions 6 and 7 both say that a year may change only from 4 to 5. Landing 1 edits those sentences. It should land after both texts are merged, or name the lines it will change.

## 2. Other findings

1. **Question 12 does not rest "on room alone".** Two ways to act on a late answer after a step need no eight bytes on AUTH. (a) Address it to the APPROVAL slot, and let the step decide from the account's credit. That costs a mark on the approval (a bit of byte `42`, which is free and in the mask of `card.limit`) and no code in the log, because `APPROVAL.response` is a whole byte. It gives up the reservation within the window. (b) Let the window close keep entries that still wait. The draft should name (a) as an option and say why not. The recommendation can stand: with hourly steps, an answer ten seconds late crosses a step about once in 360 times.
2. **The proof gain of the late answer is overstated.** In a well-formed stream every CHECKPOINT directly follows a step, so none lies between a request and its late answer. A program that loses the entry at a restart passes a year of kills. Version 6 names this blind spot for its counters; the draft must name it for D3. Add a floor: a compared barrier with a changed entry in the open log, and a kill there.
3. **The generator needs new settings, and the draft does not say so.** Version 6's silences last at most a day (`outage_max_s`, 86,400). Days 3 and 4 of a block need longer ones. Late answers need a share and a delay, and refusals need advices.
4. **The source on causes says the opposite of what is claimed.** The table says "Failures of an issuer are counted by cause". Rule 2.4.2 for Europe *adds* the three response codes into one rate. The global text adds unavailability, malfunction and timeout in the same way, for Maestro purchases and cash machines only. This supports C2 better than the draft does. Question 5 needs the same correction.
5. **For a credit card the manual says "daily".** The global text defines accumulative limits as "daily … limits". Only the debit tables run over days 1 to 4. Question 1 should say so, because it is the best argument against its own recommendation.
6. **The debit tables are floors.** They are the lowest limits an issuer may set, there to protect the cardholder's purchases, and say nothing about how high a sensible limit is. For US credit the limit must be at or above a default that is not printed. $500 may be below it.
7. **Question 4 leaves out half of the shape.** "One step up, then level" fits the least *numbers*. The least *amounts* of two of the three rows, and their recommended numbers, rise every day.
8. **A single slow answer starts the block.** Monday: two late requests of $200, then the issuer is back. Tuesday to Thursday: a real outage, three requests of $200 a day. A2 allows $200 in three days, version 6 $1,200, A4 $600. The draft shows A4's fault (L4) and not this one. A middle option is missing: an answer in time ends the block at the *next midnight*. It repairs L4 and this case.
9. **"G3 therefore needs the successor manifest" is too strong.** It needs a run that knows `E`. One manifest that names `E` (H2) would do, with the time of the last step before `E` in place of the tag.
10. **The request limit is approximate in both directions.** A request refused as overtaken by the limit gets a late *yes* when the count is below the limit. The draft names only the opposite error.
11. **Choice I and the entry-limits draft disagree on the code.** I2 uses the code of the front of the path. `entry-limits.md` answers a late refused request with code 7. One form should hold for both.
12. **A fifth condition for choice F.** A field that both versions have must keep its layout. Byte `38` changes its layout from version 15 to 16.
13. **The first barrier.** A CHECKPOINT before the first TICK has tag 0 and is refused today. "The first barrier" as a place for `E` should read "the first barrier after a TICK".

## 3. Cases worked by hand

$500 left unless stated; a hold lasts 7 days; limits are the draft's.

| # | Case | Result under the draft | Judgement |
|---|---|---|---|
| 1 | Network no, late yes, $250. The merchant charges $250 before the advice | posted $250; the hold of $250 released or not is not said. If not: 500 − 250 − 250 = $0 left in place of $250 | **no answer** (finding 1) |
| 2 | As 1, the charge after the advice | `NO_APPROVAL` by the draft, `AFTER_END` by version 7 | **two answers** (finding 1) |
| 3 | As 1, advice lost, the charge on day 9 | `NO_APPROVAL` by the draft, `AFTER_END` by version 4 | **two answers** (finding 1) |
| 4 | Advice, then late yes, in one window | no hold; state `DECLINED` or `REVERSED` | **no answer** (finding 1) |
| 5 | $50 left; request $200; late answer names $1 | hold $200, −$150 left | hostile stream blocks the cardholder's credit (finding 3) |
| 6 | Network no, late yes $250. The cardholder tries again: $250 in time, then $20 | the second is approved (250 ≤ 250), $0 left; $20 **refused** until the advice, or 7 days | the likeliest harm in practice; the draft has only a `Q` of $400 (finding 2) |
| 7 | `P` $200 at 23:59:58, network yes. Late yes at 00:00:03. `Q` $400 | late yes has no effect; `Q` approved; after the advice 500 − 400 − 200 = −$100 | defined, as R7. The issuer lends too much, bounded by the stand-in limit |
| 8 | Requests 38, 40; `E`; 39 late | approved; a throughout run declines it | finding 4 |
| 9 | After `E` an ignored TICK, then a step | tag gone at the ignored TICK. Levelled there: right. Tied to the step: never | finding 4 |
| 10 | Day 1 approval beyond the log, day 2 $700 | right run, violated invariant | finding 7 |
| 11 | Limits $500, $300; $500 on day 1 | sum 500 > 300 on day 2 | finding 7 |
| 12 | Slow Monday, outage Tuesday to Thursday | $200 in three days | other finding 8 |
| 13 | Request limit 3; request 3 late, network yes; late answer | the account stands at 3: late no. No reservation, but no in-time purchase can pass before the cycle closes | harmless |
| 14 | Network no, late yes in the last window of the year | after the last step no record is well formed; the hold stays `OPEN` at the end | defined, no loss |
| 15 | Account in credit by $100, limit $500, late yes on $550 | 550 ≤ 600: yes, $50 left | right |
| 16 | Both yes $200; cleared the next day for $230 | posted 230, `OVER_CLEARED`, $270 left | right |

No case marks an account past due by itself: a hold is on no statement. A purchase wrongly refused (6) or approved (7) reaches a statement only through what is then charged.

**The draft's own cases.** L1 to L8, the B1/B2 table, the two bounds ($1,250 less a cent on two days, below $1,500 in any four) and N1 to N4 are right; I recomputed all of them by script except the bounds and N cases, which I checked by reasoning. R1 to R8 are right by hand, given the draft's premise.

## 4. Sources

Manual: text copy of the edition of 9 June 2026, read by me.

| Statement in the draft | Text |
|---|---|
| Stand-in answers only when the issuer is unavailable, the request undeliverable, or the time exceeded | says it (definition) |
| A late answer sends the request to stand-in or to another provider | says it (2.3) |
| The issuer answers for everything the service approves | says it (2.2.2, "liable for all Transactions authorized") |
| US credit: at or above the defaults, no figure printed | says it |
| US debit tables, all three rows | figures right. They are floors, not recommendations for a cap |
| "Limits over days. The rules call them accumulative" | says it for debit. For credit the word is "daily" |
| Failures counted by cause (2.4.2) | **says otherwise**: added into one rate |
| Checks of card code, dynamic code, authentication value, cryptogram | says that they must be used. **Silent on what follows a failed check**, so "refused" in question 10 is an inference |
| Reversal frees a hold quickly (2.11.2) | says it: 60 minutes from matching |
| No answer at the terminal (2.11.4) | says it, for single-message purchases. **2.11.1 has the general duty**: the acquirer must support a reversal when it cannot deliver the answer. The draft should cite that |
| How days are counted, how an issuer learns, what happens to a late answer, which of two answers holds | silent, as the draft says |

The grades are honest. No value rests on a source that does not carry it. Regulation Z has no part in this area; I did not look for one beyond that.

## 5. The questions

| # | One yes or no? | My view | A specialist would say | Cost of reversing as stated? |
|---|---|---|---|---|
| 1 | yes | agree; add "daily" for credit | credit limits may simply be daily | true |
| 2 | **no**, two: when it begins, and whether it runs on | agree with the first; the second only after option 8 of section 2 is weighed | a day with one slow answer is no outage | true |
| 3 | yes | agree | many would keep the last limit until the issuer is back | true |
| 4 | **no**, two sets of figures | agree as settings | probably too low for credit | true, if limits may not fall |
| 5 | yes | agree; correct the source | fine | true |
| 6 | yes | agree | uncontroversial | true |
| 7 | yes | **agree only where the network approved** | the issuer is told that it was late | "costly in results" is right |
| 8 | **no**, two: until the message, and seven days without it | **disagree until the premise is confirmed** | no issuer would block credit for a refused purchase for a week | true |
| 9 | yes | agree if E3 stays; not needed under E4 | probably usual: an issuer wants to see refusals too | true |
| 10 | yes | agree; say that "refused" is our inference | fine | true |
| 11 | yes | agree | not a payments question | true |
| 12 | yes | agree; correct "room alone" | fine | overstated, see section 2 |
| 13 | yes | agree, with N5 added | not a payments question | true |
| 14 | **no**, two: two manifests, and the exception | agree, with finding 5 | — | true |
| 15 | yes | agree | — | true |

**Missing questions.** Is the issuer told that it was late (finding 2)? What does the statement or the dispute area make of a charge the network had refused and the issuer approved? May a late answer name another amount (finding 3)? Must a comparison of 4 to 5 have a witness in every stream (finding 6)?

## 6. Room, engine and fit

**Engine.** Checked in `crates/**` at `e5780c61`:

- An operator may emit the record it is reading, and its verdict decides (`pipeline/mod.rs`, `exec.rs`). D4's cell is right.
- The tick handler may read and write any slot byte, as a function of the TICK and the table (`TickHandler`). The levelling fits, and the whole table is marked for commit after each TICK.
- Restore compares slot count, profile and the barrier record, and knows no run tag (`restore.rs`). The tag check is the card year's (`gym/card-year/src/run/images.rs`), so the exception is no engine change.
- Each operator reads its own bytes only. `card.issuer` owns the decision log, so one log suffices for D3. `card.limit` can pass "at its limit" in its scratch byte.

**The ruling S2.** The draft is right that a separate late answer needs one record kind, two codes and no second log, because it gives up answers that cross a step. Its statement that the full race *needs* a second log is plausible but not shown: a window close that keeps waiting entries is not considered.

**Room, against `out/vfinal/INVENTORY.md` and `ALLOCATION.md`.** Both postdate the draft and agree with it: record kind 17; codes 12 and 13, with 11 for entry limits and 14 the last free one; the split of byte `38`; byte `39` for entry limits. Under E4 one code comes back. Allocation gives `legs` 6 and 7 and `APPROVAL 36..40` to kinds of authorization, so the draft's list of free places is out of date but harmless.

**Which changes the levelling rule serves.** Only 5 to 6. Every other pair needs its own judgement by the conditions of choice F, as the draft says. I confirmed its claim on version 7: a purchase cleared before `E` has no bit in `parts`, so a repeated clearing is taken as part 0 and posted a second time. From refunds on, each area adds slots and can never be entered in mid-year. The machinery will therefore serve 4 to 5, 5 to 6, and at most 7 to 8 and 15 to 16. That is enough reason to build it once and not to generalise it further.

## 7. Worth

| Part | New for the proof? | View |
|---|---|---|
| Block of days | Yes. Version 6's counters are 0 in every image of a well-formed run; here they stand above 0 at ordinary midnights | build it |
| Change of version with a successor manifest | Yes. It turns "attested" into "shown by the bytes" for 5 to 6 without any planted record | build it, first |
| Late answer | Partly. Two answers on one request is new. In well-formed runs no kill can fall between them. What survives to a barrier is the hold, much as in version 6 | worth it only while a late yes reserves credit. If E1 were chosen, drop the record too, with a stated omission |
| Card check in stand-in | No, but rule 2.2.2 asks for it. The front of the path already plans it in its first slice | one sentence, no separate work |

**The race inside one step.** It is still worth having, because the disagreement between two answers does not depend on it. The page must not suggest that a kill tests it unless a stream has a barrier inside a window.

The triage of the backlog (`TRIAGE-DESIGN.md`, "Version 16") wants five items taken in that the draft leaves out: 116, 117, 119, 129, 130. I did not review them. Number 119 (the merchant gets no answer and takes its request back) has its message in version 7.

## 8. Form

The page reads cold, claims no number or byte as taken, and says what it leaves out. One sentence needs repair: "It belongs into whichever text comes later" (choice I) leaves the owner open. Questions 2, 4, 8 and 14 bundle two choices each.

## 9. Not verified

- That networks tell an issuer at once that its answer was late. It is general knowledge; no source was opened.
- Form 041f and the message timers. Both appear to be for members only.
- Whether a generator can reach each floor the draft names.
- Changes 3 to 4, 7 to 8 and 15 to 16 beyond the conditions of choice F.
- The drafts of disputes, tokens and interest, beyond the inventory's account of them.
- No model was written. The cases of section 3 are by hand; 8, 10 and the L and B tables also by script.
