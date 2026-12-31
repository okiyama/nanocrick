# Rules version 13, estimates and extending requests: inspection of the text

Inspected: branch `cc/v13-text`, commits `8836746e..c73777bb`, on 30 December 2026. Paths are relative to `docs/intent/gym/card-year/`. "The page" is `out/v13/text/FOR-INSPECTOR.md`. Line ids are given without `NC-GYM-CARD-`.

**The verdict in force is that of the section "Third look" at the end, on `e26ff640`: MERGE. "Second look" judges `fa07907b`. What follows judges the first text.**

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

**Rust.** `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` in my clone at `c73777bb`, under the machine lock on 31 December from 11:37:52 to 11:41:48, after the suspend that ended at 11:15:08. Library: 826 passed, 0 failed, 2 ignored. `proof-core`: 234 passed, 0 failed. `proof-errors`: 74 passed, 0 failed, 2 ignored. The two tests that read changed documents are among them.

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

## Second look (31 December, `cc/v13-text` at `fa07907b`)

**Verdict: DO NOT MERGE YET, for one line.** The four blocking findings of the first look are closed and the changed rule is right in both halves. But `ENGINE-SETTLE-098` makes a debug build panic on a valid stream. The line stood there at the first look and I missed it. The remedy is one word in the line and in the design, and one example. With that I have no objection to the merge. Points S2 to S5 below should be settled in the same edit; none of them blocks.

| | Finding | Weight |
|---|---|---|
| S1 | `ENGINE-SETTLE-098` exempts only *Join*. *Convert* can also be left due by a right step | blocking |
| S2 | A late reversal still takes from a later request when no approval of the purchase is `EXPIRED`; fork 12 and the ruling are worded wider than the rule | to decide |
| S3 | `WORLD-556`: two faithful builds count differently | a word |
| S4 | `PROOF-1410`: a checker with an earlier image and no ingress is left open | a word |
| S5 | `moved.py` prints two wrong exceptions and does not print the pairs | for the joining agent |

### S1. `ENGINE-SETTLE-098` panics on a right table

The line: in a debug build, an approval that is due by another rule than *Join* at the end of a step without a full scan is a panic. The convert rule (`LIFE-160`) looks at the first approval before *Post* and *Release*. When the first approval ends in the same step in which an extending request begins to stand, the convert rule finds it open, and it is due for conversion only in the next step.

Smallest case, `R = 13`, `HOLD_DAYS = 7`, a step every six hours:

1. 1 January 09:00: final request number 0, 30,000.
2. 8 January 22:00: `CLEARING` of number 0, 30,000, `more` 1.
3. 8 January 23:00: request number 1, 5,000, extending number 0.
4. Step of 9 January 00:00. The term of number 0 is over, so it bears no join and number 1 stands by itself with 5,000. *Convert* passes over number 0, which is still `OPEN`. *Post* and *Release* make it `CLEARED`. No approval is `EXPIRED`, and the purchase is not closed.
5. Now number 1 is `OPEN` and number 0 is `CLEARED` with bit 6 clear. `LIFE-160` applies to it, so it is due by *Convert*. The step made no full scan: panic.

A release build is right: `ENGINE-SETTLE-075` makes the next step a full scan, and that step sets bit 6. I ran the lines about visiting on my model (`visit_v13.py`, `due_v13.py`): 73 examples and 400 of my streams, 265,268 steps of an account, 8,422 with something due. In 4 steps an approval was still due by another rule than *Join*, each time by *Convert* alone. No example has the case, and none of the author's 160 vectors, so nothing in the lane could show it.

**Remedy:** "by another rule than *Join* and *Convert*" in `-098` and in engine design §12.3 ("except when only *Join* would change it"), and the case above as an example. With this exemption no step of the same runs panics. `ENGINE-SETTLE-101`, the check before the step, never fired: `ENGINE-SETTLE-095` names every approval that was due.

### 1. The rule that changed

**First half, `LIFE-164`.** It is the rule my finding asked for, stated once. I found no second reading: `k` comes from `clearing_amount` alone, and an ended number takes in at most `k + reversed_amount` of its excess. By hand first, then with my model (`second_v13.py`), equal in all:

| Case | End |
|---|---|
| H1 | 30,000 held under number 1; the claim makes number 0 stand at 60,000 − 30,000, no flag |
| A1: estimate 30,000, 10,000 claimed in time, 25,000 taken back after the end, 40,000 asked anew, 30,000 claimed | 30,000 held, then number 0 at 65,000 with 40,000 posted, no flag |
| A2: two ended numbers, 5,000 and 20,000 taken back late, 30,000 asked anew, then the total under number 0 raised to 12,000 | 30,000 held; the later reversal takes 7,000, so 23,000 |

**S2, the limit of this half.** The rule needs an approval in state `EXPIRED`. A number can also end as `REVERSED` or `CLEARED`, and then the old behaviour stands. Case G4: estimate of 30,000, a part of 10,000 claimed, 20,000 taken back (now `CLEARED`). On day 6 the merchant raises the reversed total to 30,000, that is, it cancels the claimed part too. On day 7 it asks for 25,000 more and is told "approved". Held: 15,000. The reversal under the ended number took 10,000 from a later approval. G3 is the same with a total above the approval after a full reversal. The ruling reads "a late reversal takes nothing from a later approval", and fork 12 says "a number that has ended". Either let the second operand of `LIFE-164` apply without the condition `EXPIRED`, or say in design §7.4 and in fork 12 "a number that has expired". The claim is posted in full either way.

**Second half, `LIFE-201`.** It is what was asked for: on an estimate that has expired, `OVER_CLEARED` only in a step that posts to it. One reading, but the sentence states the exception twice ("only in a step that posts" and "also, but for that case"); two lines would be easier to build.

| Case | End |
|---|---|
| B1: estimate, 10,000 in time, all 30,000 taken back late, then 1 claimed late | no flag after the reversal; both flags after the claim |
| B2: the same with a final request, 25,000 taken back late | `OVER_CLEARED` in a step that posts nothing, as before |
| B3, B4: B2 with a request for the full amount in the window of the reversal, or one window later | no flag in B3, `OVER_CLEARED` for good in B4 |

B3 and B4 differ by the window alone. That follows from "no flag is ever cleared" and is no fault, but the design's list of such effects (§7.7) does not have it.

### 2. The blocking findings

| Finding | State |
|---|---|
| `RULES-SETTLE-049`, `-039` (and `-056`) | Closed: "`R` is 12 or lower", and version 13 has its own lines |
| `ENGINE-SETTLE-076` (and `-087`) | Closed: they end at 12. Of the new forms `-095`, `-097` and `-101` are right, `-098` is not (S1) |
| Start of the term | Closed by the join only. *Words* names version 7's line by what it says. That line stands on `cc/line` (its `LIFE-117`, "`R` is 7 or higher"). On this branch alone no line says when a term starts at 13 |
| VP2 | Closed. Of 3,739 approvals of unmarked streams made wrong by me, the new form names every one that version 7's form names; in the run of the first look the form of that time missed 1,391. The case I gave (21,887 asked, 1 taken back, 43,774 posted, `REVERSED`) is named. With bit 6 set a wrong `REVERSED` with a posting can still pass, as I said then |

VK5 is stricter as described. No right table of the runs under 6 breaks either.

### 3. The checks that were refused

- **C4, C7, C8, C9, C10:** I accept the reason. The comparison and a named example find each error, and the conditions are long.
- **C3:** I accept the refusal, not all of the reason. C3 is one sentence (at most one request of a purchase is `OPEN` when the amounts in its records add up to at most 99,999,999), no longer than what it guards. What it would add: `card-year check` on a directory without a comparison passes a table in which an estimate of 30,000 and its extension of 10,000 hold side by side. That is a choice, not a fault.
- **"The last of two extensions" is not planted:** accepted. I found no stream that reaches it either.

### 4. Older lines

The author's list of words is not exact, so I rebuilt it: 594 of the 1,135 proof lines in force at 13 contain none of them (the page says 607). I drew 60 with a fixed seed (`unread.py`, seed 20261231) and read each to its end against version 13. **No fault.** They are about locks, exit codes, kill plans, files and measurements. I also read the opening of the lines among the 594 that name a fixture, a list of streams or a version, where a closed list could go stale: no fault. So the sample gives no reason to read the rest before the join. It cannot exclude a rare one: with 60 clean draws, up to about 5 in 100 could still be wrong. `kinds_lines.py` gives here what the page says: 2,460 in force, none broken.

### 5. The misreadings that no invariant sees

I ranked the 21 by the difference in `confirmed_holds`, summed over all steps of 16 of my streams. None of them changes a posted cent. The examples are those in which a *stated* value comes out wrong.

| Misreading | Sum | Greatest | Caught by |
|---|---|---|---|
| an extension joins but does not renew the term | 2,102,210 | 255,000 | E1 and 26 more |
| an extension that adds an amount renews nothing | 1,322,107 | 70,002 | E1 and 17 more |
| an extension in the last window of the term finds it over | 446,096 | 45,369 | **E3 alone** |
| an extension for 0 renews nothing | 425,099 | 53,752 | E2 and 11 more |
| the full amount comes on top of what is posted | 120,004 | 30,000 | W18, W32, W34, W35, R6 |

None of the 21 is caught by nothing. Eight rest on a single example: E3, E8, E11 (a final request, extension for 0), E13, Q1, R6, W24, X1. Those eight must not be dropped or shortened.

### 6. My model at the new head

I changed my model from the text of the lines (`LIFE-164`, `-201`, `-183`, `-184`, `-189`) before running anything against the author's models.

| Run | Result |
|---|---|
| examples | 76 of 76, 4,687 values, 0 differences; again with a restart at every barrier |
| vectors | 160 of 160, 72,394 records, no invariant violated |
| my streams, seeds 7001 to 7200 | 200, 0 differences against both author models |
| unmarked streams at 7 and 13 | 260, 28,158 tables, equal |

**Rust.** Not run again, because it was not needed: the table of "The suite must be able to fail" and the ids of the two world lines with "scale `release`" are the same at `c73777bb` and `fa07907b`. The laptop was not suspended during these runs.

### 7. Edge audit

Thirty of the 223 new lines, drawn with a fixed seed (31122026): `ENGINE-RUN-242`; `ENGINE-SETTLE-097`, `-100`; `PROOF-1379`, `-1381`, `-1385`, `-1394`, `-1403`, `-1410`; `RULES-LIFE-119`, `-123`, `-130`, `-137`, `-143`, `-156`, `-164`, `-168`, `-187`, `-189`, `-195`, `-198`; `WORLD-551`, `-556`, `-557`, `-558`, `-567`, `-570`, `-591`, `-602`, `-604`.

**Forks (2):**

- **S3, `WORLD-556`.** It counts the extending requests that `WORLD-561` to `-563` "plan for" an estimate, and those lines plan for an *approved* estimate. Build A asks the model and counts approved estimates only. Build B counts for every estimate, because the count is made from the parameters alone. They differ in the smallest sufficient `approvals_per_account` of the error message (`WORLD-010`), and in whether a run is refused. The design's §4.4 and §16.1 point to B; the line should say "as if every request were approved".
- **S4, `PROOF-1410`.** "If the checker has no earlier image …, its output shall name VK8 as skipped, and VK9 and VK10 where it has no ingress." Build A names VK9 and VK10 as skipped whenever there is no ingress, build B only when there is no earlier image either. With an earlier image and no ingress the output differs. Two lines would close it.

**More than one behaviour in a line:** `PROOF-1410` (two conditions), `WORLD-567` (no further request; the last message moved; or none), `ENGINE-RUN-242` (four functions, two kinds of answer). Outside the draw, `RULES-LIFE-201`. `LIFE-164` lowers one amount and raises another, but that is one movement and should stay whole.

### 8. For the join

I ran `moved.py` against `30b58cd5`: 34 of the changed lines moved and 87 of the 223 new ids are double, as the page says. Read on both sides:

| Here | On `cc/line` | |
|---|---|---|
| `ENGINE-SETTLE-092` | `-114` | same text; `-092` there is a stand-in line |
| `ENGINE-TICK-039` | `-061` | same text; `-039` there is version 6's |
| `PROOF-1342` | `-1475` | same line, extended by V13; `-1342` there is another |
| `ENGINE-OPS-080` | `-112` | same line, now "`R` is 7"; `-080` there is another |
| `WORLD-511` (cited by `WORLD-580`, not changed) | `-637` | same line, now "7 or 8"; `-511` there is version 6's |

That is four of the 34 and one id that the new lines cite. For all 174 changed lines I also searched the joined line for a better match by words: eight have one, each by at most 0.05 of likeness, and those are sibling lines for other versions. The map holds for all 34.

**`moved.py` is a safe map for the 34, not for the whole range.** It judges by likeness, and reports `PROOF-1327` and `WORLD-468` as not moved. Both moved, to `PROOF-1460` and `WORLD-594`; version 6's twin sentence stands at the old number. The table on the author's page is right there and the script is wrong. Version 13 neither changes nor cites these two. `ENGINE-RUN-231` has no counterpart, because the joined line accepts version 6. For the joining agent:

- Give the revision as an argument; the default is the older `19c16cfe`.
- The script prints ranges, not the 34 pairs; the pairs follow from the offsets.
- Five moved ids are cited in version 13's own lines (`WORLD-503`, `-504`, `-511`, `-519`, `-520`). The script does not list them.

### 9. The forks for the owner

- **6 (a final request can be raised, not extended):** fair; both readings have a case with dates and amounts, and the cost of the chosen one (50.00 held for one day) is stated.
- **11 (a part without a record closes the purchase):** fair; it states that 300.00 would stay held under the other reading and that no claim is lost.
- **12 (a late reversal takes nothing from a later request):** fair on what it costs (W34), but its first sentence says "ended" where the rule says "expired" (S2).

### Not verified in this look

No line of version 13 was held against a program. The 534 remaining unread proof lines and the lines the author's script cannot test were not read to their end. The ranking in 5 rests on 16 streams, so its order below the first two is weak.

## Third look (31 December, `cc/v13-text` at `e26ff640`)

**Verdict: MERGE.** The blocking line is closed, the two forks in the lines are closed, and keeping the condition `EXPIRED` is right. Two sentences could be more exact (T1, T2); neither blocks. What closes only at the join is unchanged: the start of the term, the moved ids and the double ids.

### 1. `ENGINE-SETTLE-098`

**Closed.** The line and engine §12.3 exempt *Join* and *Convert*. My case of the second look leaves *Convert* due and nothing else, and so does W36. The 50 `ending` streams all reach it (98 steps). None of these steps leaves another rule due. On those streams my model gives the tables of both author models and no invariant is violated. The design's sentence that no amount depends on the later step is right: a first approval that expires beside an open request is marked by *Expire*, a declined one is seen by *Convert* in time, and for the other states *Convert* sets a bit only.

### 2. The wider rule

**W37 and W38 are right**, by hand and by my model. W37: 10,000 claimed and 30,000 taken back under 30,000 is an excess of 10,000, so 15,000 of 25,000 stay. W38: 25,000 claimed and 10,000 taken back is an excess of 5,000, so the request for 5,000 is used up at once. I put the wider rule into my model (`wide_v13.py`):

| Case | Text: held / posted | Wider rule: held / posted | Approved less taken back |
|---|---|---|---|
| G3 (35,000 taken back in total, 25,000 asked) | 20,000 / 0 | 25,000 / 0 | 20,000 |
| G4 = W37 | 15,000 / 10,000 | 25,000 / 10,000 | 25,000 |
| W38 | 0 / 25,000 | 5,000 / 25,000 | 25,000 |
| R (all taken back, then 10,000 claimed late, 25,000 asked) | 15,000 / 10,000 | 25,000 / 10,000 | 25,000 |

**Is the break of VK10 real?** Both. The equality as worded cannot hold under the wider rule, because that rule raises one number and lowers none. A faithful rewording exists: the sum of `request_amount` is at least the sum of the records, and at most that sum plus what was reversed under ended numbers. On 300 streams the wider rule breaks VK10 on 19 and the reworded form on none. So VK10 need not go, it would be weakened. The price is real: of 13,218 purchases judged, 2,233 (17 in 100) would have bounds in place of an equality. And what VK10 guards is broken in substance too, as the last column shows: under the text, held and posted together are what was approved less what was taken back; under the wider rule they are more in all four cases.

**The slot cannot decide.** This is right, and stronger than the text says (T1). The pair that design §7.4 and W38 compare can differ in `settled_s`. This pair cannot: 30,000 claimed in full and then 10,000 taken back in a later window, against 10,000 taken back and then 30,000 claimed. All 64 bytes are equal. In the first a wide reading would spare the new hold, in the second the new request is there to cover the claim.

**The fork** is fair to both readings, and the price of the text is stated (150.00 held where the merchant was told 250.00). Two words to correct (T2): VK10 "would have to be weakened to bounds", not "would have to go"; and on the narrow side add that the later claim of 250.00 is posted in full.

**For the owner: which reading I would put first.** The one in the text. After an expiry the first approval counts for nothing and the merchant asks for the full amount again, so an old reversal has nothing left to take from. A number that was used up is different: the purchase goes on, the new request is for more, and approvals less reversals is the merchant's own account of it. On that account 25,000 are left in W37, 10,000 of them claimed, and 15,000 is the right hold. The case that costs the merchant something begins with an unusual message, a reversal of money that is already claimed, where a refund would be expected. The case that the wider rule gets wrong begins with an ordinary one, a claim somewhat above what was left, followed by a request to cover it. No claim is lost under either reading. My objection S2 was that the wording was wider than the rule. It is met: §7.4, §7.7, decision question 15 and fork 12 now say "expired".

### 3. Edge audit

- **`WORLD-556`: closed.** "if every request were approved, whatever the reference model answers" leaves one count.
- **`PROOF-1410`: closed**, with the new `-1426`; each holds whatever else is given.
- **The splits:** `WORLD-567`, `-609` and `-610`, `PROOF-1410` and `-1426`, and `LIFE-201` and `-202` have one behaviour each. `ENGINE-RUN-242` to `-245` are one per answer; `-245` names four functions, but one behaviour ("as at version 7"). The half sentence on `settled_s` that `LIFE-201` lost stands in `LIFE-175`. No line is cited for what it no longer says.

### 4. The rest

- **B3 and B4 in design §7.7:** right. With the times given, my model has `flags` 0 for the request at 09:30 and 2 for the one at 10:30, and equal amounts.
- **E18, E19, Q3:** right, and real second examples for E3, E13 and Q1. Five misreadings still rest on one example each: E8, E11, R6, W24, X1. That is acceptable: the author's page names them as not to be dropped.
- **`moved.py`:** now safe. It prints the 34 pairs, the same that I found, and the five cited ids. `PROOF-1327` and `WORLD-468` go to the right places. Against `bfd00922` two outputs differ from those for `30b58cd5`: `ENGINE-TICK-031` is "4 or 5" there, so the earlier end wins, and 131 changed lines are changed there too, not 130. Its default is still `30b58cd5`; give the revision. `ENGINE-RUN-231` is mapped to `-274`, which is another sentence. Version 13 does not touch that line.

### 5. My model at `e26ff640`

No rule changed, so neither did my model.

| Run | Result |
|---|---|
| examples | 82 of 82, 5,126 values, 0 differences |
| vectors | 160 of 160, 74,940 records, no invariant violated |
| my streams, seeds 9001 to 9200 | 200, 0 differences against both author models |

No Rust run: the table of `proof-design.md` and the world ids that the two tests read are the same as at `fa07907b`.
