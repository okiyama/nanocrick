# Rules version 13, estimates and extending requests: inspection of the text

Inspected: branch `cc/v13-text`, commits `8836746e..c73777bb`, on 30 December 2026. Paths are relative to `docs/intent/gym/card-year/`. "The page" is `out/v13/text/FOR-INSPECTOR.md`. Line ids are given without `NC-GYM-CARD-`.

## Verdict: DO NOT MERGE

The rules themselves are sound. My model, written from the text, gives every value of the 69 examples, and it agrees with both of the author's models on every random stream and every vector. All eight changes to the source draft are improvements.

What stops the merge is four places in the requirement lines. Three lines of earlier versions have no upper version bound and forbid what version 13 does, and one line is missing. Each is closed by a few words. A builder who follows all the lines as they stand cannot build version 13: its own worked examples break them.

## Blocking findings

**1. `RULES-SETTLE-049` forbids the join.**

- What is wrong: the line is `[x]` and names no version. It says that an effective TICK leaves bytes 0 to 47 of every APPROVAL slot unchanged. Version 13 changes `legs` bit 6, `request_amount` and `first_day` there (`RULES-LIFE-152`, `-154`, `-155`, `-160`, `-161`, `-164`, `-165`, `-172`, and `ENGINE-TICK-045`). `RULES-LIFE-176` states the form for version 13, so both lines now hold at once.
- How known: `model/old_lines_v13.py` replays the examples and holds the old line against the right tables. It is broken in 62 examples, E1 among them (step of 20 January 10:00, slot 9, `request_amount` 30,000 to 40,000).
- Smallest change: begin the line with "Where the run parameter `R` is 12 or lower". It is cited by built tests (`tests/settle.rs:1616`, `oracle/src/settle/tests.rs:1713`), which stay right.

**2. `RULES-SETTLE-039` demands a flag that version 13 must not set.**

- What is wrong: the line is `[x]` and names no version. An open approval with nothing posted and a claim above its `request_amount` after the confirm rule gets `flags` 2. In version 13 a join in the same step, or another number of the purchase, can cover that claim, and then no flag is right.
- How known: the same script. Example W24: slot 9 on 22 January 13:00, claim 38,000, `request_amount` 30,000 after the confirm rule, and the example states `flags` 0.
- Smallest change: the same bound. The flag at 13 is stated by `RULES-LIFE-091` and `-169`. `RULES-SETTLE-056` ("as the confirm rule left it") needs the same bound or a half sentence, because at 13 the post rule works on what the join and convert rules left. That is said only in the *Words* of `approval-kinds-specs.md`.

**3. `ENGINE-SETTLE-076` makes every debug build panic on an ordinary extension.**

- What is wrong: the line is `[x]` and names no version. A debug build has to panic before it writes when an approval is due that lies outside its account's window and was not noted. `ENGINE-SETTLE-096` counts an approval as due when *Join*, *Settle* or *Release* would change it. In an ordinary extension the first approval was confirmed weeks ago and no leg has touched it since, so it is due, outside the window and not noted. `ENGINE-SETTLE-095` has the step visit it, which is right; `-076` stops the program first. `ENGINE-SETTLE-098` replaces only the second half of `-076`.
- How known: the same script finds such an approval in 49 of the examples, E1 among them. By reading, `cargo test` builds with debug assertions, so the first test of an extension would hit it.
- Smallest change: bound `-076` to `R` 12 or lower, and add its first half for 13: panic when an approval is due and `ENGINE-SETTLE-095` does not name it. `ENGINE-SETTLE-087` (`R` 4 or higher, an approval that was not noted is not confirmed, posted or expired) needs the same bound; `-097` is its form for 13.

**4. No line says when the term of an approval starts.**

- What is wrong: this is the finding of version 7's inspection, and it is still open on this branch. `RULES-SETTLE-047` ends at `R` 6, and no line for 7 or higher says that the confirm rule sets `settled_s`. Version 13 leans on that second more than version 7 does: the term, the longest life, the join (`RULES-LIFE-155`, `-156`) and the invariants V26, V29 and V30 all count from it.
- The fix landed on `cc/v7-text` during this inspection (`de7851bc`), and **its new line is `RULES-LIFE-117`, an id that version 13 has already given to another line** (`ESTIMATE_DAYS` outside its range). The two stand in two files, so git merges them without a conflict and the id is then double.
- Smallest change: merge `de7851bc`; give one of the two lines another number (201 is free on this branch); add the fix line to the definition of the *confirm rule* in the *Words* of `approval-kinds-specs.md`, which now lists `SETTLE-023` to `-030`, `LIFE-074` and `LIFE-151`; and correct "a LIFE line from `LIFE-117` on" in `LIFE-176` if the range moves. In my trial merge three files conflict: `rules/approval-parts-specs.md`, `rules/rules-design.md` and `world/world-design.md`. Both sides changed `LIFE-095`.

## Findings that do not block

**5. One case is missing from the open cases and from the need of the chargebacks area.** An estimate of 30,000 has expired. The merchant sends its full reversal late, and then asks for the full 30,000 anew. The late reversal counts as an excess under the ended number and takes the whole new hold in the step that confirms it. The merchant was told "approved", nothing is held, the request is marked `UNMATCHED`, and its claim gets `OVER_CLEARED` and `AFTER_END` (my cases H1, H1b, H1f). If the reversal comes before the end, or if the first request was a final one, the 30,000 are held and the claim has no flag. `rules/approval-kinds-design.md` §7.7, row 3, says only "lower than the merchant expects" and "can carry `OVER_CLEARED`". Smallest change: say in that row that the hold can be 0 and the claim marked late, and add it to the list in §13, which then has four kinds of claim. The better rule, if Julian wants one: a reversal under an `EXPIRED` number while no request of the purchase is open is no excess. It costs one condition.

**6. `rules/approval-kinds-design.md` §9 is wrong about two of the 26 examples.** "In 26 nothing else changes either" is not true of P17 and B13. A declined request keeps `request_amount` 60,000 as a final request and gets 0 as an estimate (`RULES-LIFE-151`). The page's script compares state, flags, posted cents and the end of the hold, not this field. Smallest change: "In 24 nothing else changes; in P17 and B13 a declined request shows 0 and not what was asked."

**7. The new form of VP2 is weaker than it has to be, also for requests without a mark.** VP2 used to ask that a `REVERSED` approval was reversed for its whole amount. It now asks that reversal and posting together reach it. I made 6,682 approvals wrong on right tables of unmarked streams. The old form named 1,391 of them that the new form does not, and 573 of these are named by no invariant of version 13. Example: a final request of 218.87, 0.01 reversed, 437.74 posted, `REVERSED`. Smallest change: check C2 below.

**8. Three pairs of older lines disagree at 13 where no worked case is hurt.**
- `ENGINE-TICK-033` (`R` 4 or higher: an open approval whose `settled_s` lies after the TICK is not expired) against the end of the longest life, which reads `first_day`. Only a damaged table can show it.
- `PROOF-1194` (`R` 4 or higher: `EXPIRED` is the last entry of `states`) against `PROOF-1322` and `PROOF-1378`. This is version 7's to close.
- `engine/engine-design.md` §12.3 has an account whose hold ends by the look "visited whole"; `ENGINE-SETTLE-095` names the visited approvals with "exactly" and does not contain that case.

**9. Small errors of wording.**
- `rules/approval-kinds-design.md` §14 says that day zero stands in one worked date, in the additions for the United States. The same worked date stands also in the additions for Latin America (Brazil).
- `card-year-design.md`: "one term for all … up to version 13, in which" has to be "up to version 12".
- `rules/approval-parts-design.md` §13 still calls a bit of `legs` free. Bits 6 and 7 are the last two and are taken here.
- `rules/rules-design.md` §6.3: the list of versions lacks a comma and an "and", and "`flags` is written once" does not hold at 7 and 13.

**10. Nothing checks the sentences of the requirement lines.** See "Planted errors": wrong numbers, states and directions in `approval-kinds-specs.md` pass every script of the author. The lines were read by me and by the author only.

## What I ran

All numbers are mine. My model is version 7's inspection model (`out/v7/text-inspect/model/`), extended from the text of version 13 before I opened the author's page, notes or models. So for the rules up to version 7 it is not a new witness.

| What | Result |
|---|---|
| The 69 worked examples in my model, `stated_v13.py` | 69 right, 4,118 values, 0 differences; the same again with a restart at every barrier; no invariant reports anything; both records with a stated CRC are right |
| 1,000 random streams of my own generator (24 stories aimed at the hard places) against both of the author's models | 147,388 records, 85,851 tables compared whole, 7,354 purchases of two or more requests: 0 differences in tables, egress or dead letters |
| The author's 160 vectors in my model | 160 equal, 69,235 records |
| 520 streams of version 7's kind, without a mark, at `R` 7 and 13 | 53,465 tables, egress and dead letters: 0 differences |
| The six changed rules of the step, the draft's rule put back | each failing case of the page appears under the draft's rule and is right under the text (`eight_v13.py`) |
| 32 cases of my own (`attacks_v13.py`) | no money lost, no hold beside its posting outside the cases that §7.7 states; one new open case (finding 5) |
| The 54 planted misreadings on 83 cases of mine (70 streams, 13 examples) | every one shows; 21 are named by no invariant |
| Column "Breaks" of world §16.5, judged by my own script for W3 to W6, W9, W10, W12 on 60 targets of each kind | each named property is broken on every target |
| Line script | 3,351 lines before, 3,565 now; 214 new, all `[ ]`; 147 changed, no marker changed; no id lost or double on this branch |

**The author's commands, run again in a copy.** Every result came out the same. Two counts on the page are not those of the final scripts.

| Command | Mine | Page |
|---|---|---|
| `kinds_check.py examples` | 69 of 69 in both models, 6,583 values each | same |
| `vectors` | 160 vectors, 0 differences | same |
| `seven` | 18 of 44 end otherwise | same |
| `planted` | 19 images, each named by its invariant alone | same |
| `kinds_prose.py` | all right; 462 numbers raised, 0 not noticed | same |
| `raised`, in four parts | 3,285 numbers, 0 not noticed | 6,570: each half prints the count of all numbers, and the page added the two |
| `compare 60 5000` | 90 streams, 0 differences | same |
| `compare 700 1000` | 1,050 streams, 195,708 records, 47,193 barriers, 3,920 restarts: 0 differences, 0 violations | 875 streams, 175,117 records: the page's run is older than the streams at the greatest amount, which the same command now adds |
| `kinds_world.py` | 8,983 records, SHA-256 `f50c0a78…`, no wrong record, no flag | same |
| `attacks 12` | 71, 72, 73 and 75 always break W23, 78 always W21; dead letters 2, 2, 2 and 1 for 72, 76, 77 and 74 | same |
| `year` | 859 requests | same |

**Planted errors of my own,** 43 of them, none in the author's list.
- *16 in the author's model B,* each held against the 69 examples and 24 streams of mine. 13 are shown by an example. Three are shown by none:
  - "`OVER_CLEARED` does not look at what was taken back": shown by 9 of my 24 streams and 25 of the author's 148 vectors at 13, and named by VP6;
  - "the full amount is read so also while another request is open" (`RULES-LIFE-164`): shown by one stream and one vector (`mixed 2`), and named by no invariant. It deserves an example: an old approval has expired, one request of the purchase is open and nearly at 99,999,999, and a further one has to stand beside it;
  - "the full amount is taken from the last of two extensions, not the lowest" (`RULES-LIFE-164`): shown by nothing. I believe it cannot be reached: two new extensions stay apart only when their sum is above 99,999,999, and no credit limit lets both be approved in one window (an overpaid account aside).
- *27 in the documents,* held against the author's scripts (`kinds_prose.py`, and both models for the example touched). 8 are noticed: four of the five in the tables of the examples, an equation, an example name, a figure of design §9 and a planted image. **19 are noticed by nothing:**
  - one outcome in a record table ("dropped" to "approved, emitted" for a clearing in R5; my reader does check that column);
  - all six changed sentences and titles of examples that hold no number with a comma ("slot 10 is finished", "No flag is set", "until 4 Mar", "two days later");
  - six of eight changes in the design, among them "lowest-numbered" to "highest-numbered" bearer and `ESTIMATE_DAYS` to `HOLD_DAYS` in §7.5;
  - **all six in the requirement lines**: the default 90 to 60 (`LIFE-120`), 99,999,999 to 9,999,999 (`LIFE-152`), state 6 to 5 (`LIFE-154`), the greater to the lesser (`LIFE-156`), bit 2 to bit 1 (`LIFE-162`), a digit of the stated CRC (`LIFE-132`).

**Rust.** The run was still waiting for the machine lock when this copy was stored.

**How independent are the author's two models?** They share the author, the examples reader, the stream generator, and version 7's base (`parts_a`, `parts_b`, which differ from each other). What is new in version 13 is written in two different ways: model A goes rule by rule over the purchase, model B lays the excesses and the holds side by side as two rows of amounts. "Two ways" is true. "Two witnesses" is not, and the page says so itself.

## The eleven hard places

**1. The eight rules that the author changed.** All eight are better than the draft's. I rebuilt each failing case and tried three more of my own on each.
- *Join to the lowest open approval.* The draft lets the first number's amount pass the most that one reversal can name. The text leaves the second amount on its own number, where it can be reversed. **Two stays at one hotel are told apart by the number that the extension names, and by nothing else.** With two numbers they stay apart (case 2a). If the hotel names the first stay's number for the second stay, the two become one purchase: the final claim of the first stay frees the 120.00 held for the second, and the second claim is posted, late and over (case 2b). No claim is lost.
- *Late only when nothing of the purchase is open.* Right by the network's count from the latest approval. Its price: an extension of one cent after the end makes a claim of 300.00 "not late". It still carries `OVER_CLEARED` (case 5a).
- *The join limit compares the two `request_amount`.* Right. An extension that fits a second open request but not the lowest one stands by itself (case 1b).
- *The two invariants* are point 2.

**2. V11 and VP2.** On 109,681 approvals of 520 unmarked streams the old and the new forms give the same answer, and it is "right" each time. By argument: without bits 6 and 7 V11 differs only in admitting `SERVED`, which no unmarked approval reaches. VP2 differs also for unmarked approvals: it accepts a reversal and a posting that together reach the amount. Finding 7 shows what is lost.

**3. No hold beside its posting.** My streams contain each case the task names: an extension after the end, before its first approval, repeated, for zero, declined for credit, after a final part, after a reversal to zero, and a claim under the extension's number before its record. Held, posted and free credit agree with both of the author's models at every step. The one gap is the stated one: a claim that overtakes its extension's record (300.00 held, 350.00 posted, free credit 150.00 below zero, until the record comes or the term ends). *Zero without a credit test* lets one thing through: an account over its limit keeps an old hold for up to 90 days and has smaller purchases declined meanwhile (case H8). It never lets new credit through.

**4. The 90 days.** Confirmed on 1 January, the longest life ends at 00:00 on 1 April 2028. A claim in the last window before is in time, one window later it is late and over. An approval confirmed exactly at 00:00 counts that day. The end is counted from the end of the day of the first confirmation, extended or not, so an extension can no longer shorten a hold (the eighth changed rule; in my case with a short life, the draft ended an extended hold on day 5 and the same hold without an extension on day 11, and the text ends both on day 5). A life shorter than the term is honoured: the life wins.

**5. The planted misreadings that no invariant names.** I find 21, the author 23. The two of difference: a kind above 2 read as final is named by VK9, and "an ended final request never counts as an estimate" by V11 and VP2, each on a stream of mine. Every one of the 21 breaks at least one worked example. **Six cheap checks name 14 of the 21,** and two longer ones name two more. They gave no false alarm on the right tables of 200 random streams of mine, the author's 148 vectors at 13 and the 66 worked examples at 13.

| Check | Says | Names |
|---|---|---|
| C1, one table | an `EXPIRED` or `DECLINED` approval with bit 6 set has `request_amount <= clearing_amount + reversed_amount` | an ended, and a declined, estimate stands at what was asked |
| C2, one table | a `REVERSED` approval has `reversed_amount > 0` and, with bit 6 clear, `reversed_amount >= request_amount` | an approval used up under another number is `REVERSED`; closes finding 7 (1,381 of the 1,391) |
| C3, with the ingress | where the amounts of the records of a purchase add up to at most 99,999,999, at most one request of it is `OPEN` | a final request is not raised; joins only its first approval; one that waited does not join; the greatest amount does not fit |
| C4, with the ingress | under the condition of C3, no `SERVED` extension without `UNMATCHED` and without a posting has a later `settled_s` than an `OPEN` estimate of its purchase; none with `UNMATCHED` has the same or a later one | the three "renews nothing" errors; every extension for 0 is `UNMATCHED` |
| C7, with the ingress | an extension recorded for 0 that is `SERVED` without `UNMATCHED` has an approval with a `first_day` in its purchase | an extension that found nothing carries no mark; one for 0 of a final request counts as joined |
| C10, with the ingress | no approval whose `AUTH_DECIDE` was for 0 has `response` 2 | an extension for 0 is tested against the credit |

The two about the end of a hold (an extension joins an approval that ends in this step; one in the last window comes too late) need two barriers and a longer condition; `cheap_v13.py` has it as C8 and C9. No cheap check found: an extension for 0 passes the request limit (Q1); the full amount comes on top of what is posted (W18); a claim is late although another number is open (E12); a claim that another number covers is over (W1); the step posts before it joins (W24). For these the comparison with the oracle and the named examples are the only guard. I recommend C1 and C2 as part of VK6 and VP2. The rest is a choice.

**6. Version 7's examples as estimates.** All 44 are equal at 7 and 13 without a mark. Marked as estimates, the same 18 as the author's end otherwise, and two more, P17 and B13, differ in `request_amount` alone (finding 6). Posted cents differ in none.

**7. The bounds against the neighbouring texts.** See "Merges".

**8. "Breaks".** The columns that rested on reading are right (table above). Kind 69 always breaks W5 too, and kind 79 also W4, W5 and W10. The column promises only a part, so nothing is wrong.

**9. No change into version 13 in mid-year.** The reason is sound: a marked request that came before the change was refused, so one year would treat estimates in two ways. `mid-year-rule-design.md` offers 4 to 5 only, and `cc/year-change-text` refuses every version above 6 "until the text of that version says otherwise". They agree. That text's five conditions would allow the change; what is missing is a test, not a possibility. After the merge the sentence that cites `RULES-SWITCH-037` should name the successor manifest too.

**10. Needs stated on other areas.** *Stand-in* (an advice for 0; "sum 0 exactly when count 0" in one direction only) and *tokens* (an extension for 0 passes on a used single-use number, one with an amount does not) are precise enough to build on. *Chargebacks* lacks the case of finding 5, and gives no way to tell these claims from the slot: it should say that the area has to read the ingress, or treat every estimate with an extension as not contestable. The omission of the refund announcement is stated well and matches the source.

**11. Rust.** See above.

## Places where the text is silent or double

- Double: findings 1, 2, 3 and 8.
- Silent: when the term starts (finding 4); a reversal under an ended estimate before the new request (finding 5, answered by the rules but not named).
- I had to guess nowhere else. Every rule of the step could be built from the design and the lines.

## Outside sources

- **Transaction Processing Rules, 9 June 2026.** Read by me: 2.5 to 2.13.2, 3.3.1, 3.14, 3.14.1, 3.15.1 and the regional additions to 2.9. Each row of the table in `approval-kinds-design.md` §14 is confirmed, but for the "one worked date only" (finding 9). Not mentioned: both regional additions say that after the end of a preauthorization a new *original* one is needed. They are about debit cards.
- **Confirmed as silence:** no greatest number of extensions, no longest total time, no answer for an extension that cannot be matched, nothing on declining one for zero.
- **Switch Rules, 16 December 2025, 5.4.6, not used by the text.** Every additional authorization carries the identifiers of the *initial approved* authorization, and so does the clearing. This supports the reading that the number decides and the merchant does not. Worth one row.
- **Mastercard Rules, 1 December 2026.** Confirmed: only passages on domestic transactions in China.
- **Regulation Z,** eCFR of 22 December 2026, Supplement I. Both comments are as the text says: 55(b)(3)-4.iii (hold 1,000, charge 1,100) and 56(b)(2)-1.ii (hold 1, charge 50).
- The 90 days are called the card year's own number everywhere. That is honest.

## The forks

1. **90 days in all.** Agree, and it is the first question for a specialist. The number is invented. An honest guest of 100 days gets a claim marked late that the network calls in time. With no limit, a request for zero each month holds credit for ever. The value is a parameter, so it is cheap to change.
2. **The merchant of an extension is not compared.** Agree. The network matches by the identifier of the first approval. The other reading leaves two holds when a sister company extends.
3. **An extension after the final claim holds nothing.** Agree. A specialist may object that the merchant is told "approved". The mark `UNMATCHED` is the only trace.
4. **Zero is not tested against the credit.** Agree. It grants nothing new. A specialist may say that some issuers decline it.
5. **An extension counts against the request limit.** Agree. Otherwise a mark in the message goes round the limit. The price: a cardholder with a low limit can lose a hold.
6. **A final request can be raised and keeps its term.** Acceptable as a tolerance. The network knows further requests for preauthorizations only. A specialist may prefer that such a request stands alone.
7. **An extension that finds nothing open stands by itself.** Agree. The merchant was told "approved" and has to be covered.
8. **The term starts at the confirming step.** Settled since version 4. For a request whose record comes in its own window it gives the network's calendar day; a late record lengthens the hold (example D2).
9. **A version for a whole run.** Agree (point 9).
10. **No refund announcement.** Agree. It moves no money. An issuer is in fact required to show a pending refund, so the omission is one of display, and the text says so.
11. **Not on the page: a part claimed without a record closes the purchase** (example W23, my cases H2 and H3). A first, not final, part of 100.00 arrives under a first number whose record was lost, while an extension holds 400.00. The whole hold is freed, and the next part is marked late. Other reading: only a final part closes, and 300.00 stay held. I would show this to the specialist. It errs in the cardholder's favour, no claim is lost, and one condition reverses it.
12. **Finding 5** is a fork too if Julian wants the better rule.

## Merges

Trial merges in my clone: every one of `cc/v8-text`, `cc/v9-text`, `cc/fop-text`, `cc/v11-text` and `cc/v12-text` conflicts in eleven files of the card year, all four leaves among them. What git will *not* show:

- **Ids used twice.** `WORLD-549` to `-604` and `PROOF-1374` to `-1424`: nearly all are taken by each neighbour as well (117 to 129 double ids with each of the five, 12 with `cc/v6-text`). Also `ENGINE-TICK-044` to `-047`, `ENGINE-SETTLE-095` to `-100`, `ENGINE-OPS-090` to `-095`, `ENGINE-RUN-236` to `-242`, and `RULES-LIFE-117` with the new `cc/v7-text`. World property W23 is taken by versions 8, 9, 11, 12 and 14; mutation kinds 69 to 79 by 8, 9, 10, 11, 12 and 14.
- **Lines of the neighbours without an upper bound that contradict version 13** once both stand in one tree. Each needs "to 12" or a form for 13:
  - version 8: `INTEREST-019` (the five rules of `LIFE-072` for each approval), `INTEREST-077` (list of invariants), `ENGINE-TICK-044`;
  - version 9: `REFUND-034` (order), **`REFUND-055` (bytes 0 to 31 and 36 to 47 of APPROVAL unchanged, the same fault as finding 1)**, `REFUND-054`, `REFUND-078`, `ENGINE-TICK-045`;
  - versions 6 and 10 (`cc/fop-text`): `FRONT-005` (record bytes 96 to 127 zero, against `kind` and `first` at 97 to 99), `FRONT-039` and `-045`, `STANDIN-058` to `-067` (confirm, post and expiry for an approval of the network), `STANDIN-072`, `STANDIN-079`, `STANDIN-084`, `ENGINE-TICK-039`, `-045`, `-046`;
  - version 11: `DISP-042` (order), `DISP-036` (layout), `ENGINE-TICK-057`;
  - version 12: `TOKEN-059` (bytes that a TICK may change), `TOKEN-061`.
- **Lines of version 13 that contradict the neighbours:** `LIFE-125` and `LIFE-129` (record bytes 80 to 96 must be zero, where version 10 has its timer, entry mode and evidence); `LIFE-138` (bits 4 to 7 of `flags` zero); `LIFE-148`, `LIFE-196`; and the rules of the step that say `response` 1 where stand-in adds 6.
- **"7 to 12" and "4 to 12".** 87 to 109 of the 147 lines that this lane changed are changed by each of the five neighbours too, most of them version lists of the world leaf. Versions 8 and 9 end some of the same lines earlier: `LIFE-072` at "is 7" (version 8) or "7 or 8" (version 9), `INV-013`, `LIMIT-042`, `ENGINE-OPS-080` and `-086`. There the earlier bound is right, and "to 12" of this lane has to give way. Version 9 bounds `SETTLE-049` at 8; that closes finding 1 only together with a bound on `REFUND-055`.
- `PROOF-1349` and the design of version 7 now speak of twelve wrong programs, not eight.

## Rust places that will change

The author's list is right: the version lists and refusals, the manifest, `card.limit` with its byte ownership, the settlement rules, the generator. I add: the debug check of `ENGINE-SETTLE-076` (`src/settle/settlement.rs:171` and `:194`, `src/settle/tests.rs:19` to `:41`, `tests/settle/index.rs:270`, `src/run/assemble/addressed.rs:138`), the noted-slot index that finds the approvals to visit, and the tests of `SETTLE-049` (`tests/settle.rs:1616`, `oracle/src/settle/tests.rs:1713`). Two tests read documents: `tests/proof-errors.rs:164` (`proof/proof-design.md`) and `tests/proof-core/versions.rs:606` (`world/world-specs.md`).

## Not verified

- No line of version 13 was held against a program: none exists. No model was compared with the Rust oracle at 13.
- Whether the Rust draws of the generator give the floors and the digest of the Python one.
- How issuers really answer an extension for zero, one they cannot match, or one for an account over its limit. No source here says.
- That the network counts the approval day as day zero for credit cards.
- The Chargeback Guide was not available, so whether a contested claim is judged as §13 assumes is open.
- The PDFs behind the text copies of the manuals were not opened.
- That one misreading of `RULES-LIFE-164` cannot be reached is an argument, not a proof.
