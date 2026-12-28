# The seven Regulation Z questions: the case for each

Read against `origin/claude/card-year-next` (`f37b083b`), `origin/claude/rules-cite-fixes` (`1fcc25b0`) and the five `origin/claude/sk-*` rules texts. Reading and git only. Nothing was built or run.

"The regulation" below means the text as quoted or paraphrased in the rules documents and the audit reports (`out/cite-regz/`, `out/rules-cite-fixes/`). I did not open any official source.

## Read this first

1. **Rules version 3 (the late fee) is not built and is not in the card-year line.** `card-year-next` has versions 1 and 2; its generator refuses 3. Version 3 is design and requirement lines on `cc/m-a6`, with unfinished oracle and pipeline work on side branches. The gaps document describes version 3 as if it ran. Q3, Q5 and Q6 matter only if version 3 lands, and Q1's example brings "past due" today, not a 3,000 fee.
2. **All five provisional rules texts are built on the version 3 design** (`cea9fd6` is an ancestor of each). Landing version 3 comes before any of them. This is a ruling Julian has not been asked for.
3. **Q1's option B cannot be built as written.** It moves LEDGER bytes `28..32` to `card.network`. A slot mask holds for every slot kind (`engine-design.md` §3), and bytes `28..32` of the AUTH slot are `holds_window`, which `card.issuer` writes at intake. Masks must be disjoint. A variant that works is given under Q1.
4. **None of the recommended answers moves a pinned digest.** A changed outcome takes a new rules version. January (`fd486ba3…`, version 1) and `payments` (`9d2750f6…`, version 2) are pinned by `tests/proof-matrix.rs`; the golden and hostile fixtures are version 1. The year digest (`4f32e07e…`, version 2) is recorded in `RESULTS.md`; I found no test that pins it. Digests move only if a named set is switched to a new version. The version 3 world design keeps `year` at version 2.

## The seven questions

| # | Question | Recommendation |
|---|---|---|
| 1 | Credit an overtaken payment? | Yes, using 5 spare bits in the payment's own bytes (not the 32-number map) |
| 2 | Refund a long-standing credit balance? | Not now; state it; reconsider after interest |
| 3 | Name the possible late fee on the statement text? | Yes, as part of landing version 3 |
| 4 | Say where payments are received? | Yes: a place that keeps UTC |
| 5 | Keep stream position as the moment of receipt? | Yes |
| 6 | Keep $30 and $41 as defaults? | Yes |
| 7 | Leave the missing statement contents off? | Yes |

"State the simplification and leave behaviour" is honest and cheap for 2, 4, 5 and 7, and already done for 6. It is not enough for 1, where money disappears. For 3 the repair costs about as much as the statement. It is honest only once the corrected text lands: `card-year-next` still says "Statement dates and contents follow Regulation Z" and does not mention the departures from 1026.10 or 1026.11(a)(2)-(3).

---

## 1. An overtaken payment

**Question.** Should a payment that arrives after a higher-numbered one still be credited? Options: **A** leave it; **B** remember the last 32 numbers; **B'** remember the last 5 in spare bits; **C** a slot for each payment.

**Today.** `rules-design.md` §5.6: a number below `payment_next` writes nothing and is dropped, with no egress and no dead letter. The money is gone, and the account can be marked past due for not paying it. Only hostile streams do this; the generator's mutation `payment_numbers_exchanged` makes one. **Regulation** (quoted in the audit, 1026.10(a)): credit as of the date of receipt; the exception covers a delay that causes no charge, not never crediting.

**Costs.**

- **A.** Text only: the departure sentence in §6.5 and HR-30 (on the fixes branch, not on `card-year-next`).
- **B.** As written it breaks mask disjointness (point 3 above). Making it work means a new home for `holds_window` or a map outside `28..32`.
- **B'.** `payments_window` is 48 bits and its sum stays below 2^43 (§2.3), so 5 bits are free inside bytes `32..38`, which `card.network` already owns. No mask, layout offset or slot count changes. Store the numbers **not** taken (bit k: number `payment_next − 2 − k` is still owed). A well-formed stream leaves all bits 0, so its table is byte for byte what it was.
  - Version: a new one (or version 3, while it is unbuilt).
  - Design: rules §2.3, §4.4, §5.6, §6.5 (the credit step must clear the sum and keep the bits), §7, §15, §16 question 3, HR-30; engine §3.
  - Requirement lines naming `payment_next` today: `WIRE-104`, `AUTH-049/050/051/053`, `SETTLE-063/067/068`, `INV-033` (V22), one engine line.
  - Code: `ops/network.rs`, settlement in the handler and the oracle, the oracle's intake, `check.rs`, `compare/payments.rs`, the mutant list, and their tests.
  - Fixtures and digests: none move. A new pinned hostile case is wanted.
- **C.** New slot kind, larger `slot_count`, so a new run. Every slot id plan and check changes.

**Provisional areas.** No byte conflict: none of the five changes the payment's intake. Interest keeps `28..32` free and would charge a late-credited payment from its crediting, which agrees with Q5. Stand-in and the mid-year rule refuse overtaken *requests*; that is a different matter (no money received) and this ruling does not bind them. Folding B' into version 3 changes the base the five pairs of Python models were written on; vectors containing an overtaken payment would need rerunning.

**Recommendation: B'.** This is the one place where the exhibit's own claim, that no cent is lost or altered, is false, so a sentence in the rules is not an answer. The repair the document proposes does not fit the ownership rule. Five bits do, cost no byte, and cover the only mutation that reorders payments (an overtake by one); an existing hostile fixture family can attack it. What is given up: a payment overtaken by more than five numbers is still lost, and the text must say so. Fork for Julian: fold it into version 3 (one version fewer to keep forever) or make it its own later version (the provisional texts and their models stay as they are). Cheaper to reverse: rule yes now and build nothing until version 3 is decided. The 5-bit encoding is my proposal and has not been built or inspected.

## 2. Refunding a credit balance

**Question.** Should settlement refund a credit balance that has stood about six months? Options: **A** no; **B** refund by settlement; **C** refund on request.

**Today.** Carried until purchases use it up. The gaps document reports that in `year`, 225 of 1,000 accounts are in credit by more than $1 at some time and account 75 for 186 days (not rechecked by me). **Regulation** (paraphrased in the document): 1026.11(a)(2), refund within seven business days of a written request; (a)(3), good faith effort after more than six months.

**Costs.**

- **A.** Text only.
- **B.** New rules version; a settlement sub-step; a lookback over earlier statements (as the late fee's repeat test does); V2, V3 and V4 gain a term; new requirement lines; handler, oracle, checker, comparison and the generator's rules model (refunds change what cardholders later pay). The document says it needs room on LEDGER and STATEMENT. It may need only **one flag bit**: the refunded amount is the difference between the statement's other sums and its new balance. That is an unchecked design idea. It matters because after version 3 and interest STATEMENT has **no free byte**. No pinned digest moves unless `year` switches version.
- **C.** B plus a record kind and a business-day calendar.

**Provisional areas.** Interest takes STATEMENT `56..64`. Bit 1 of `STATEMENT.flags` is already claimed by **both** interest (`NO_GRACE`) and disputes (`IN_DISPUTE`), so a refund would take bit 2. That collision is not on the handover's list. A merchant-refund area (approval life, question 5) would make credit balances more common and raise the weight of this one.

**Recommendation: A for now** (the document recommends B with the rest of the account). Nothing is lost: the balance is on the ledger, on every statement, and conserved. Stating it is honest, provided the text says the ordinary year reaches the six-month case. A refund adds a money flow and a multi-month rule that test little the late fee's lookback does not already test, and putting it into "area 6" would reopen the provisional interest text. Reconsider once interest has landed; if the one-bit design holds, waiting costs nothing.

## 3. Naming the late fee on a version 3 statement

**Question.** Should the text form of a version 3 statement say what a late payment may cost? Options: **A** no; **B** a text line with the higher parameter; **C** two bytes on STATEMENT.

**Today.** Nothing: there is no version 3 statement. On the version 3 design the amounts are run parameters in the manifest and in no slot. `report statements` prints a line per cut statement; the fee totals of `STMT-063/064` are unbuilt requirement lines. **Regulation** (paraphrased): 1026.7(b)(11)(i)(B), each statement gives the amount of any late fee that may be imposed, or the highest with an indication it could be lower.

**Costs.** **A** nothing. **B** one requirement line, a few lines in `proof/report_cmd.rs` and its test; no version, slot or digest; the golden `statements.txt` is version 1 and does not change. **C** takes STATEMENT room that interest needs; there is none.

**Provisional areas.** Interest and disputes each add their own statement text; no conflict. Ruling B settles nothing for them.

**Recommendation: B**, inside the version 3 landing and before any version 3 golden text exists. It is nearly free, needs no byte, and removes a departure from a clause a reader of a statement would notice.

## 4. The place where payments are received

**Question.** Shall the rules say that the issuers receive payments at a place that keeps UTC? Options: **A** yes; **B** leave it unnamed; **C** move the cut-off to 01:00 UTC.

**Today.** The cut-off is the end of the UTC day; no place is named (HR-26). That is 19:00 Eastern and 16:00 Pacific standard time. **Regulation** (quoted, 1026.10(b)(2)(ii)): no earlier than 5 p.m. on the due date at the location the creditor specifies.

**Costs.** **A** three places in `rules-design.md` (HR-26, §13 row, §15 "Cut-off"); no version, requirement line, test or digest. **B** nothing. **C** the due test leaves the day boundary; new version, settlement and oracle change.

**Provisional areas.** None changes with it: all rest on the UTC day.

**Recommendation: A.** The issuers are fictional and every day is already UTC (HR-1), so one house rule makes the clause met. It is an invention, and labelled as one. This is a correction to versions 2 and up and can land now.

## 5. Receipt by position, and reversal of a fee

**Question.** Does a payment count as received where it stands in the stream, whatever its stamp says? Options: **A** yes; **B** reverse the late fee for a payment stamped in time but standing late.

**Today.** Position decides (§6.5: the timestamp decides nothing). No fee exists on `card-year-next`; in the version 3 design a fee stays. **Regulation** (paraphrased): 1026.10(c), a charge caused by crediting too late is credited back in the next cycle. Whether that reaches this case turns on whether the stamp means receipt.

**Costs.** **A** text only. **B** new version, and more than the document says: intake reads only its own slot and LEDGER holds no due day, so LEDGER would need the due day as well as a sum of late-stamped payments, plus mask room for both.

**Provisional areas.** Interest already assumes position: its V30 counts a payment stamped 23:30 as received that day although credited at midnight. Disputes re-judges fees on amounts, not on stamps.

**Recommendation: A.** Every leg of the card year goes by position, a well-formed stream never shows the case, and B would make money depend on a stamp nothing can check. With Q1 repaired, A leaves no case where the card year's own definition of receipt calls for a reversal. Note that the fixes branch already writes this answer into §6.5 and §6.6 as fact, so merging that text is ruling on it.

## 6. Default late-fee amounts

**Question.** Which amounts does a version 3 run charge by default? Options: **A** 3,000 and 4,100; **B** 800 and 800; **C** 3,200 and 4,300.

**Today.** No default exists in the built system. The version 3 design has 3,000 and 4,100. **Regulation** (as the audit reports, not verified by me): the eCFR prints safe harbors of $8, and $32/$43 for issuers under one million accounts; the 2024 rule that wrote them was stayed on 10 May 2024 and vacated on 15 April 2025; **no official text found since states the amounts in force**. $30/$41 is an inference. (b)(1)(i) also permits a cost-based fee.

**Costs.** **A** nothing. **B or C** the defaults in §2.1, HR-33, §13, `WIRE-143`, world design §2.5 and the `fees` set. The worked examples and the disputes examples state their parameters explicitly and stay. No pinned digest moves today.

**Provisional areas.** Interest and disputes use the fee but take its amounts as parameters. Nothing is settled or constrained.

**Recommendation: A.** It takes no figure from a vacated rule and keeps the first and repeat amounts different, so the six-cycle lookback stays under test (B would not). The amounts are parameters, so this is the cheapest of the seven to reverse. Keep §13's wording that the figures are chosen, not claimed as current law.

## 7. The rest of the statement contents

**Question.** Shall seller names, single payments, the billing-error address and the repayment warning stay off the statement? Options: **A** yes; **B** add single payments; **C** add everything.

**Today.** A statement has purchases as a sum and count, payments as one sum, no address and no warning. **Regulation** (paraphrased): 1026.7(b)(2) with 1026.8(a)(1)(ii), (b)(3), (b)(9), (b)(12).

**Costs.** **A** text only (on the fixes branch). **B** a slot per payment: `slot_count` and the id plan change, so a new run and every check over slot ids. **C** merchant names in the generator, Appendix M1 estimates, fixed text: an area of its own.

**Provisional areas.** The interest text **leaves out** the (b)(12) estimates and the (b)(5) explanation, although the gaps document says the estimates belong to that area; its recommended minimum (1% plus interest) makes the (b)(12)(ii) warning due on some statements. Disputes gives the amount of each dispute credit but no address. So A agrees with all five as written; wanting the warning means changing the interest text.

**Recommendation: A.** None of it moves money and most of it is presentation, which proves nothing about a stream engine. State each omission in the rules.

---

## Can `claude/rules-cite-fixes` merge now?

**No, not as it stands**, whatever the seven answers.

- **Conflicts.** `git merge-tree` against `card-year-next` conflicts in 6 files: `engine-design.md`, `engine-specs.md`, `proof-design.md`, `proof-specs.md`, `world-design.md`, `world-specs.md`.
- **It is not only corrections.** The branch sits on `cc/m-a6`, so merging it brings the whole unbuilt version 3 design: 9 design and requirement files, about 1,000 added lines, and 342 requirement lines that would stand `[ ]`. Its own two commits (`b7313a4`, `1fcc25b`) touch 5 files.
- **Porting those two commits** onto `card-year-next` conflicts in one file, `rules-design.md` (10 hunks). `card-year-design.md`, `decisions/intake-and-settlement.md` and the README paragraph merge cleanly; the gaps document is new. The port must still be edited by hand: sentences about version 3 and the late fee would describe what the line does not have, and the gaps document needs the facts in "Read this first" (its K3 byte counts, 17 and 8, are version 3's; version 2 has 19 and 10).
- **Tests.** No test reads `docs/intent/`. The one README check (`PROOF-757`) asks only that it shows the two digests, which the changed paragraph does not touch.
- **Not inspected.** `out/rules-cite-fixes/REPORT.md` says no zero-context inspector read the text.

**Recommendation:** port the two commits, edited for versions 1 and 2, as a documents-only lane with one inspection. Keep the version 3 sentences for the version 3 landing.

## Not verified

- No official source was opened: eCFR clauses, comments, the court orders and the amounts in force rest on the audit reports.
- Nothing was built or run. The 225 accounts and 186 days, and the overtaken-payment reproduction, were not rerun.
- The 5-bit encoding (Q1) and the one-bit refund (Q2) are design ideas from reading; neither has requirement lines, a model or an inspection.
- The provisional texts were searched for the points of contact, not read in full.
- Cost lists come from searching for field names and may miss places.
- "No test pins the year digest" rests on a search for the literal in `gym/card-year` and its design tree.
