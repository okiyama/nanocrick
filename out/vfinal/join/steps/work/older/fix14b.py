import sys; sys.path.insert(0,'..')
from ed import *
F='rules/credit-balance-design.md'
def t(*a): txt(F,*a)
t("Stands on: `refunds-design.md` (rules version 9, merchant refunds) and what that stands on","Stands on: `refunds-design.md` (rules version 9, merchant refunds), `disputes-design.md` (rules version 11), `approval-kinds-design.md` (rules version 13) and what those stand on")
t("Version 14 adds two things to version 9:","Version 14 adds two things to version 13:")
t("**Beside version 9.** The table is longer.","**Beside version 13.** The table is longer.")
t("no record is addressed to a slot behind the refunds, every slot of version 9 has","no record is addressed to a slot behind the disputes, every slot of version 13 has")
t("bytes on the REFUND slot and twelve invariants.","bytes on the REFUND slot, a use of DISPUTE `36..40` (§14.1) and twelve invariants.")
t("Each account has `Y = 1 + Y_asked + Y_aged` PAYOUT slots behind all REFUND slots:","Each account has `Y = 1 + Y_asked + Y_aged` PAYOUT slots behind all DISPUTE slots:")
t("`slot_count = 1 + A × (2 + C + N + F + Y)`.","`slot_count = 1 + A × (2 + C + N + F + D + Y)`.")
t("Beside 1,024 approvals and 66 refunds the table grows by about 6%.","Beside 1,024 approvals, 66 refunds and 8 disputes the table grows by about 6%.")
t("Bytes 2 to 3 and 28 to 47 stay free.","Bytes 28 to 31 are the `debit` of version 11, 2 to 3 and 32 to 47 stay free.")
t("For each account: window close, approvals, payments, a request that becomes `WAITING`, waiting refunds in ascending number, **waiting take-backs in ascending number**. Then for each closed day: the due test, **the asked payout**, the cycle close with **the aged payout before the statement is written**. Then open-to-buy.",
  "For each account: window close, approvals, payments, a request that becomes `WAITING`, waiting refunds in ascending number, **waiting take-backs in ascending number**, claims and verdicts of disputes. Then for each closed day: the day's addition of interest, the due tests, the disputes that lapse, **the asked payout**, and the cycle close with the interest of the cycle and **the aged payout before the statement is written**. Then open-to-buy.")
t("So a purchase, a payment or a take-back that settles in the step that pays counts first (examples CB8, CB24).","So a purchase, a payment, a take-back or the credit of a dispute that settles in the step that pays counts first (examples CB8, CB24, CD1).")
t("6. the room is at 0 or above afterwards.\n\nThen the balance rises by the amount,","6. the room is at 0 or above afterwards.\n\nThen the balance rises by what the refund has taken off it, which is the amount less the `debit` of a dispute (§14.1),")
t("**A taken-back refund goes on counting in the required amount** (HR-C10).","**A taken-back refund goes on counting in the minimum that is required** (HR-C10), and not always in the balance that keeps grace (§14.1).")
t("An account that is charged a fee still owes more than 0 before it: the required amount is at most what the version 9 argument gives, and a take-back only adds to the debt.","An account that is charged a fee still owes more than 0 before it: the required amount is at most what the argument of `refunds-design.md` gives, and a take-back only adds to the debt.")
t("new_balance = previous_balance + purchases + late_fee + take-backs + payouts − payments − refunds","new_balance = previous_balance + purchases + late_fee + interest + take-backs + payouts\n                  − payments − refunds − credits of disputes")
t("The last-named sums are read from the slots: refunds by `credited_cycle`, take-backs by `taken_back_cycle`, payouts by `cycle`.","The sums of refunds, take-backs, payouts and disputes are read from the slots: refunds by `credited_cycle`, take-backs by `taken_back_cycle`, payouts by `cycle`, disputes by `closed_cycle`. A refund and its take-back count with what the refund took off.")
t("| 18 | C | the payment behind the credit comes back from the cardholder's bank | no payment can come back up to version 14; §14.2 says what the version that allows it has to do | — |","| 18 | C | the payment behind the credit comes back from the cardholder's bank | no payment can come back up to version 14; §14.2 says what the version that allows it has to do | — |\n| 22 | C | a dispute is credited and paid out, and then a refund of the same purchase comes | the refund takes off only what the dispute has not credited (`DISP-156`), so the balance does not rise (CD2) | 0 |")
t("V1 to V30, VL1 to VL5, VP1 to VP8 and VR1 to VR8 hold as in version 9, ten of them in this form:","Every invariant of version 13 holds as there, these in another form:")
t("| V2, V4 | refunds in state 1 are subtracted, payouts are added; V4 also names the take-backs of the cycle |","| V2, V4, VI5 | `X(c)` has the take-backs and payouts of the cycle in it |")
t("What an account owes and has on hold beyond its limit is at most what flagged approvals posted, plus late fees |","What an account owes and has on hold beyond its limit is at most what flagged and joined approvals posted, plus interest and late fees. An account for which the network has answered is left out |")
t("| V20, V24, V25 | the tested amount counts refunds that were taken back like credited ones |","| V20, V24, V25 | the minimum that is required counts refunds that were taken back like credited ones |")
t("An account was never paid more than came in for it |","An account was never paid more than came in for it, the credits of disputes included |")
t("| HR-C13 | What a take-back does to refunds credited before it | nothing: old and new part and the marks stay |","| HR-C13 | What a take-back does to refunds credited before it | nothing: old and new part and the marks stay |\n| HR-C14 | Interest on money that a refund had lent for a day | none for that day; afterwards the money is owed like any other (§14.1) |\n| HR-C15 | What a take-back does to an open dispute about the purchase | the credit it can get rises again by what the refund took off |")
t("**No source decides HR-C2, HR-C8, HR-C10 and HR-C13.**","**No source decides HR-C2, HR-C8, HR-C10 and HR-C13 to HR-C15.**")
t("For the last two no text was found at all.","For the others no text was found at all.")
t("| §1, beside version 9, and a version for a whole run | 005 to 007 |","| §1, beside version 13, and a version for a whole run | 005 to 007 |")
t("| §7.4, the due test | 044 |","| §7.4, the due test | 044 |\n| §14.1, interest and disputes | 135 to 138, 140 |")
t("VR1, VR7 and VR8 | 073 to 080, 129, 130 |","VI5, VR1, VR7 and VR8 | 073 to 080, 129, 130, 139, 141 |")
i=T[D+F].index("| Area | Meeting point |"); j=T[D+F].index("**The examples of version 9 that end in credit.**")
T[D+F]=T[D+F][:i]+"""| Area | Meeting point |
|---|---|
| Payments out of turn (version 3) | A payment that comes late is credited before the payouts of the step that finds it |
| Late fee (version 3) | A payout brings none (§7.7), a take-back neither (§7.4). A fee can lie between a credit and a payout only when a purchase does |
| Expiry (version 4) | A hold that expires in the step that pays no longer keeps anything back. A charge after the expiry is row 9 of §9 |
| Request limit, and a change in mid-year (version 5) | A payout request is no authorization request (CB51). No run changes into version 14 |
| Reversal and clearing in parts (version 7) | A reversal before the pay day frees the credit (CB53). A part charged after the payout moves an amount from the hold to the balance (CB52) |
| Interest (version 8) | below |
| Disputes (version 11) | below |
| Virtual card numbers (version 12) | A refund gives a virtual card nothing back, so a take-back takes nothing from it |
| Kinds of authorization (version 13) | What an estimate holds, with everything that has joined it, counts in the room like any hold, for its thirty days (CD5). A charge beyond the estimate is row 11 of §9 |
| A late issuer (versions 6 and 17) | An approval of the network that no record has reported yet has no hold, so the room does not know of it |

**Interest.** A balance below 0 counts as 0 on each day, so a payout changes no day's addition. At a close the interest is added first, then the aged payout is made, and the statement shows 0. The running interest of a cycle does not lower a credit before its close.

*The days of a take-back.* The balance is higher from the day received on. In a step that closes several days, only the last of them can be that day, as with a purchase (`PAYOUT-135`).

*Two sums of old parts.* The one for the minimum counts a refund that was taken back. The one for the balance that keeps grace leaves it out when it was taken back on a day before the due day: the money is owed and no payment has covered it. Taken back on the due day or later it counts in both, so that everybody has a whole day.

*No day is charged for money that was not owed* (HR-C14). When grace is lost, the unpaid part is charged for each day from the cut to the due day. A refund that stood for a day lowered the debt of that day, and that day is taken off again. Statement cut on 1 March and due on 24 March, 100,000 on it, refunded on 5 March and taken back on 6 March, nothing paid, 24% a year:

| | Cent-days | Cents |
|---|---|---|
| 24 days | 2,400,000 | 1,578 |
| without the day on which nothing was owed | 2,300,000 | 1,512 |

The second is what is charged.

**Disputes.** A credit that the issuer gives can put an account in credit and be paid out like any other money. No rule takes it back from the account: a refund that comes later takes off less instead (`DISP-156`). An open claim keeps nothing back from a payout.

*A refund beside a dispute is taken back with what it took off.* A purchase of 60,000, disputed and credited with 30,000; then the merchant returns all 60,000. The refund takes 30,000 off, its `debit` is 30,000. Taken back, it puts 30,000 on again, and the 30,000 of the dispute stay with the cardholder.

*The cap of an open dispute rises again* (HR-C15). A refund lowers what an open dispute can still credit (`DISP-167`). Taken back, it gives that room back. `refunded` falls by what the refund took off, and not below 0. A step cannot tell how much of `refunded` that refund had raised. Where a part was posted between two refunds, `refunded` can therefore end too low. The dispute can then credit what the first refund has already returned, at most up to what is left of the purchase. A dispute that was refused because nothing was left stays refused (§17).

"""+T[D+F][j:]
i=T[D+F].index("**Interest** needs:"); j=T[D+F].index("**Payments completed**, where")
T[D+F]=T[D+F][:i]+T[D+F][j:]
t("**Disputes.** A credit that the issuer grants can put an account in credit and be paid out. If the issuer later takes it back, there is no merchant to bear it. A refund that was taken back must no longer reduce a disputed amount.\n\n","")
t("REFUND `28..32` is free for the debit.","REFUND `28..32` is taken by version 11, `32..48` is free.")
t("\n\n**Stand-in, tokens and approval kinds** need nothing.","")
t("An honest one: a stay of 150,000 is paid in advance and charged on the fifteenth day.","An honest one: 150,000 are paid in advance for an order that is charged on the fifteenth day. (A hotel that sends an estimate has its hold for thirty days.)")
t("7. What becomes of a dispute that ended because its purchase was refunded, when the refund is taken back.","""7. What becomes of a claim that was refused because its purchase was refunded, when the refund is taken back. A purchase of 60,000, refunded on 10 January; the claim of 11 January finds nothing left (state 11); the refund is taken back on the 11th, in the next window. The claim stays refused and the cardholder owes 60,000. With a claim that is judged again the 60,000 would be in dispute.
8. Which comes first on a day on which a request ends and a dispute lapses. Here the dispute: its credit of 30,000 is paid out the same day (CD1). With the payout first nothing is paid, and the cardholder has to ask again.
9. A refund and its take-back in one window behind missing TICKs, whose days lie further apart than the day received shows. The step judges both by the day it knows (HR-C9) and accepts.""")
P='rules/credit-balance-specs.md'
txt(P,"## PAYOUT: run parameters and versions\n","""**The recount with take-backs.** `PAYOUT-141` compares the table with the count of `DISP-122`. Which take-backs were accepted and which payouts were made it takes from the slots; that they were right is for the comparison with the oracle.

- A refund that was taken back counts in the balance, the purchases and the old parts of a day `q` when its `credited_day` is at most `q` and its `taken_back_day` greater than `q`, and not at all on another day.
- A payout counts as owed from its `day` on.
- What is left of a statement is that of `PAYOUT-137`, and the days of `PAYOUT-136` are taken off the unpaid part when grace is lost.

## PAYOUT: run parameters and versions
""")
save()
