# Sentences on rules version 3 taken out of the port

Source: `b7313a4e` and `1fcc25b0` on `origin/claude/rules-cite-fixes`, in the form they have after the second. Each block was copied out of `git show 1fcc25b0:<file>` by program, so it is verbatim. The line they were left out of is `cc/rules-cite-port`.

What is here is only what these two commits **changed or added** about version 3. All other version 3 text is unchanged on `origin/cc/m-a6` (`cea9fd6`) and lands with it. Many blocks replace a line that `cc/m-a6` has in an older wording: taking `cc/m-a6` alone would bring the older wording back. `git diff cea9fd6 1fcc25b0 -- docs/intent/gym/card-year gym/card-year` shows old and new side by side.

Section 4 lists what the port says about versions 1 and 2 that stops being true when version 3 lands.

## 1. `docs/intent/gym/card-year/rules/rules-design.md`, whole lines

### §1, the paragraph before "In a version 1 run a `PAYMENT` record"

````text
In version 3, a statement whose minimum payment is missed costs the account a late fee. The fee keeps to two rules of 12 CFR 1026.52(b)(2): it is never more than the minimum payment that was missed, and there is one for each missed minimum. Its two amounts are the card year's own, by default $30 and $41. The amounts printed today in 1026.52(b)(1)(ii) belong to a rule that a court has vacated, and no official text published since says which amounts are in force (§13). The fee is added to the posted balance by the settlement step that closes the due day, and stands on the statement of the cycle in which it is charged. The first or the repeat amount applies, depending on the six cycles before (§6.6).
````

### §6.6, bullet of "What follows from it"

Its last sentence assumed that an overtaken payment is never credited. With the five bits this holds only for one overtaken by more than five numbers.

````text
- **A late payment does not undo the fee.** A payment credited after the failed test lowers the balance and leaves `cycle_late_fee` alone. There is no waiver and no reversal. 12 CFR 1026.10(c) asks for a reversal where an issuer credits a payment too late to avoid a charge. By the day of receipt of §6.5 that happens to no payment that is credited at all, so only the overtaken payment of §5.6 leaves the clause unmet.
````

### §11, HR-33

````text
| HR-33 | Late fee amounts | run parameters; by default 3,000 cents for a first and 4,100 for a repeat late payment; chosen for the card year, not presented as the regulation's current figures (§13). No rule here holds them to a limit of 12 CFR 1026.52(b)(1) |
````

### §11, HR-34

````text
| HR-34 | When the late fee is charged | at the settlement step that closes the due day, with no days of courtesy, on every failed due test, without waiver or reversal. Days of courtesy and waivers are the issuer's to give; for the reversal of 12 CFR 1026.10(c) see §6.6 |
````

### §11, HR-35

````text
| HR-35 | Rounding of the late fee | none; a capped fee is the missed minimum to the cent. Comment 52(b)-2 allows rounding to the nearest dollar and does not ask for it |
````

### §11, HR-36

````text
| HR-36 | Calendar year of a fee | that of the closing day of the statement on which it stands; one of the forms comment 7(b)(6)-3.i allows |
````

### §13, table row

````text
| The higher limit applies until six consecutive complete billing cycles have passed without that type of violation. The issue of 2026-12-22 says so of penalty fees other than late fees, and by way of (b)(1)(ii)(E) of the late fees of smaller issuers; that of 2024-05-01 says it of every penalty fee. The card year applies it to its late fee | comments 52(b)(1)(ii)-1.i and -4 | opened and verified |
````

### §13, table row

With decision 3 the text form names the higher amount, so "does not" is to be changed.

````text
| The statement names the late fee that may be imposed. The card year's does not (§6.4) | 12 CFR 1026.7(b)(11)(i)(B) | opened and verified |
````

### §13, after the table, up to "No element path"

````text
**The late fee amounts.** 1026.52(b)(1) allows a late fee on either of two grounds. Under (b)(1)(i) the issuer determines that the fee is a reasonable proportion of its costs from late payments; no amount is named. Under (b)(1)(ii), the safe harbors, the fee stays within a printed amount and no determination is needed. The printed amounts are therefore limits of the safe harbor and not of every late fee. Either way the two rules of (b)(2) hold.

| Text | Safe harbor for a late fee |
|---|---|
| eCFR, issue of 2026-12-22 | $8, with no higher amount for a repeat. For a smaller issuer $32, and $43 for a repeat within the same billing cycle or the next six ((b)(1)(ii)(E)). An issuer is smaller when it and its affiliates had fewer than one million open credit card accounts for the entire preceding calendar year ((b)(3)) |
| eCFR, 2024-05-01 | $30, and $41 for a repeat within the same billing cycle or the next six, for every issuer |

- *Established.* The figures of $8, $32 and $43 and the exemption of smaller issuers were written into the section by the rule published at 89 FR 19128, with an effective date of 14 May 2024. A federal court stayed that rule on 10 May 2024, refused on 6 December 2024 to lift the stay, and vacated the rule, without excepting any part, on 15 April 2025. The three orders say so, and for the vacatur the CFPB's page on the rule as well (`card-year-design.md` §8). By these orders the rule's amounts never applied. The eCFR still prints the rule's amendments.
- *Not established.* Which amounts are in force since the vacatur. The order that vacated the rule and the CFPB's page name none, and the notices of yearly threshold adjustments published since (90 FR 57890, 91 FR 80837) do not mention the section. That $30 and $41 apply is an inference, though a strong one: they are the text that the rule would have replaced, and the opinion of 6 December 2024 calls them "the current safe harbor". That was said in passing, while the rule was stayed and before it was vacated. Comment 52(b)(1)(ii)-2.i.J, which gives $30 and $41 as the limits through 13 May 2024, does not settle it: it speaks of the time before, and the vacated rule itself added it.
- *What the card year does.* Its defaults equal the older pair, and its two amounts and six cycles follow the structure of the older text, which the issue of 2026-12-22 keeps for smaller issuers. They are above the printed $8 and below the printed $32 and $43. How many accounts its issuers hold beyond the simulated ones is not said, so neither printed limit is claimed as theirs. With both parameters at 800 a run charges at most what the printed safe harbor allows any issuer; 3,200 and 4,300 are its amounts for a smaller one.
````

### §15, table row

````text
| **Late fee amounts** | Two run parameters with defaults of the card year's own, 3,000 and 4,100 | The $8, or $32 and $43 for a smaller issuer, printed in the current eCFR; constants in the rules; amounts based on an issuer's costs | The printed figures belong to a vacated rule, and no official text published since the vacatur states the amounts in force. As parameters either reading can be run. The card year has no costs to base an amount on. |
````

### §15, table row

````text
| **What makes a fee a repeat** | A `late_fee` that is not 0 on one of the six statements before the current cycle | `PAST_DUE` marks; a counter or a cycle index on LEDGER | The higher amount needs an earlier fee that was imposed (comment 52(b)(1)(ii)-1.i), and a mark without a fee is none. The same comment ends the span after six cycles without a late payment, not without a fee; the two differ only when the repeat amount is 0, and there the first amount returns while the comment would still permit the higher one. It permits that amount and never requires it. The statements already hold the fees and never change; a counter would be a second record of the same fact and take bytes that interest needs. |
````

### §15, table row

````text
| **Fee apart from purchases** | A field of its own on LEDGER and STATEMENT | Adding it to `cycle_purchases` | The statement shows fees apart from transactions (12 CFR 1026.7(b)(6), comment 7(b)(2)-1), and `purchases` stays the sum of the posted approvals. |
````

### §16, question 4

````text
4. Whether the default fee amounts should change once an official text states the ones in force (§13).
````

## 2. `rules/rules-design.md`, sentences and parts of sentences inside lines that were ported

### §6.4 "Content", on the dates of credits

The port says "Nothing is ever charged here, so the dates may be left out."

````text
With `R = 2` nothing is ever charged, so the dates may be left out. With `R = 3` a payment credited one step later, across the end of the due day, can cost a late fee, so the clause asks for the dates and the statement lacks them.
````

### §6.4 "Content", after "the card year has neither."

With decision 3 "and on no statement" is to be changed.

````text
In version 3 it carries the late fee of the cycle, which is also the total of fees for the statement period because there is no other fee; the total for the calendar year to date follows from the account's statements (§6.6) ((b)(6)(iii)). The amounts a late payment may cost ((b)(11)(i)(B)) are the two run parameters; they are in no slot and on no statement.
````

### §6.4 "Content", on the repayment warnings

The port says "at both versions".

````text
The repayment warnings and estimates ((b)(12)) are missing at every version.
````

### §6.5, last paragraph

The port says "it is never credited, so the account keeps owing the amount and can be marked past due for it."

````text
it is never credited, and in version 3 its absence can cost a late fee.
````

### §11, HR-27, after "truncated"

````text
, plus in version 3 the late fee on the statement
````

### §13, table row on 12 CFR 1026.10(c)

The port has the row with "Nothing is ever charged here, so there is nothing to credit back" for the second sentence.

````text
| A charge caused by crediting a payment too late is credited back in the next billing cycle. Not modelled (§6.6) | 12 CFR 1026.10(c) | opened and verified |
````

### §13, paragraph after the table, last sentence

````text
Comment 52(b)(2)(ii)-1.i takes both cases as lawful, a next minimum that includes the missed one and the fee, and one that includes neither.
````

### §16, question 8, one of its items

````text
the possible late fee
````

## 3. The other files

### `card-year-design.md`, the note under §8.2, last sentence

Left out because §13 of the rules has no such text without version 3. The port points to `decisions/regulation-z-gaps.md`.

````text
`rules/rules-design.md` §13 sets out what is printed, what is established and what is not.
````

`decisions/regulation-z-gaps.md` was rewritten as a decision. These sentences spoke of version 3 as running. The draft as a whole is `git show 1fcc25b0:docs/intent/gym/card-year/decisions/regulation-z-gaps.md`.

### §1, first sentence

````text
The card year takes its statement dates, the crediting of payments and the shape of its late fee from Regulation Z (12 CFR Part 1026).
````

### §1, table row

````text
| 3 | 1026.7(b)(11)(i)(B), the statement names the possible late fee | every version 3 statement | the amount is not shown |
````

### §1, table row

````text
| 5 | 1026.10(c), reversal of a charge caused by late crediting | hostile streams only | the fee stays |
````

### §1, table row

````text
| 6 | 1026.52(b)(1)(ii), amounts of a late fee | every version 3 run by default | $30 and $41, not printed today and in force only by inference |
````

### §2, K3

17 and 8 are the counts at version 3. Version 2 has 19 and 10.

````text
- **K3, room.** LEDGER has 17 free bytes and STATEMENT 8, and interest has claims on both (`../rules/rules-design.md` §12). A payment is handled at intake by an operator that owns only LEDGER `32..40`, and those bytes are full.
````

### Question 1, "Today", the example

````text
Example at version 3: payment 1 of 100 cents on 10 January and payment 0 of 600,000 cents on 12 January, due day 24 January. On 25 January the account owes 602,900 cents, is past due and has been charged 3,000.
````

### Question 3, "Today"

````text
**Today.** The two amounts are run parameters. No slot holds them and no line of output shows them. The totals of fees already appear when a program shows a statement as text (`STMT-063`, `STMT-064`).
````

### Question 5, "Today"

````text
**Today.** A payment is received when it stands in the stream, not when its stamp says. A payment stamped 24 January 23:59:59 that stands after the TICK of 25 January 00:00 is late, and the fee it brings stays. Whether the clause applies depends on what the stamp means. Read as the moment the payment reached the issuer, or as the moment the cardholder authorized it on the issuer's web site (comment 10(a)-2, 2.iv), it makes the fee one that must be reversed. A well-formed stream has no such payment.
````

### Question 6, "Today"

````text
**Today.** 3,000 and 4,100 cents.
````

### Question 5, option A

````text
| A. Position is receipt | As the rules say today; no payment that is credited is credited late | The stamp of a payment means nothing for its account |
````

### Question 6, option A

````text
| A. Keep 3,000 and 4,100 | The text before the vacated rule | Rests on the inference that the vacatur restored it |
````

### §4, items 3, 5 and 6

````text
3. **Show the highest possible late fee on the text of a version 3 statement?** Recommended: yes, before its golden files exist.
5. **Keep position in the stream as the moment of receipt, with no reversal of a fee?** Recommended: yes.
6. **Keep $30 and $41 as default late fees?** Recommended: yes, until an official text states the amounts in force.
````

## 4. What the port says that version 3 makes untrue

To be changed by the version 3 landing, on top of putting the text above back:

- `rules-design.md` §6.4 "What it leaves out": "Nothing is ever charged here, so the dates may be left out" holds for version 2 only. With the fee, (b)(3) asks for the date of each credit.
- `rules-design.md` §6.4 "Content": "Interest and fees have no counterpart".
- `rules-design.md` §6.5, last paragraph: "it is never credited" and "A later rules version is to credit it". The same for HR-30, for §13's row on 1026.10(a), for §15 "Telling payments apart" and "When a payment counts" (which speaks of the mark alone), and for §5.6, which the port did not touch.
- `rules-design.md` §12, first bytes column: the five highest bits of `payments_window` are then in use. `cc/m-a6` has its own form of this row.
- `rules-design.md` §13, row on 1026.10(c): "Nothing is ever charged here".
- `rules-design.md` §16: the port's question 3 is the refund of a credit balance. `cc/m-a6` has the overtaken payment there, which is decided. Its question 8 (from these commits) is decided too and must not come back; nor must the texts of HR-26 and of §15 "Cut-off" from these commits, which said that no place is named.
- `decisions/regulation-z-gaps.md`: "Rules versions 1 and 2 exist", "which is not built" and the last column of the Selection.
- `card-year-design.md` §8.2 note ("the default amounts of the late fee, which comes with area 6") and the §10 row "Where the card year does less than Regulation Z".
- `gym/card-year/README.md`, "Sources and house rules": "a payment that a higher payment number has overtaken is never credited".
