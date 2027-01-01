import re
D='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/rules/'
P=D+'second-rate-design.md'
s=open(P,encoding='utf-8').read()
def sub(old,new,n=1):
    global s
    assert s.count(old)==n,(s.count(old),old[:110]); s=s.replace(old,new)
def cut(a,b,new):
    global s
    assert s.count(a)==1,a
    i=s.index(a); j=s.index(b,i); s=s[:i]+new+s[j:]
sub("Stands on: `interest-design.md` (rules version 8, interest at one rate), `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `mid-year-rule-design.md` (rules version 5), `approval-life-design.md` (rules version 4)",
    "Stands on: `payments-design.md` (rules version 15, whose table it extends), `interest-design.md` (version 8, interest at one rate), `refunds-design.md` (version 9), `credit-balance-design.md` (version 14, take-backs and payouts), `approval-kinds-design.md` (version 13, estimates), `approval-parts-design.md` (version 7)")
sub("Up to version 8 an account has one balance","Up to version 15 an account has one balance")
sub("""**Beside version 8.** With `OFFERS = 0` a run at version 16 has no slot of the new kinds, dead-letters every offer, and gives for *every* stream the table, the egress and the dead letters of version 8, byte for byte. With `OFFERS = 1` it gives them for every stream without a record of kind 16 and without one whose `domain_id` lies at or above version 8's `slot_count`: the slots of version 8 are the same and those behind them are zero (T29).""",
"""**Beside version 15.** With `OFFERS = 0` a run at version 16 has no slot of the new kinds, dead-letters every offer, and gives for *every* stream the table, the egress and the dead letters of version 15, byte for byte. With `OFFERS = 1` it gives them for every stream without a record of kind 16 and without one whose `domain_id` lies at or above version 15's `slot_count`: the slots of version 15 are the same and those behind them are zero (T29).""")
sub("""| Offer balance | `OFFER.offer_balance`""","""| Running offer | An offer in state 1, `RUNNING`: from the step that takes it in to the close of its last day. Only then an account has two balances; before and after, the rules of version 15 hold for it as they stand |
| Offer balance | `OFFER.offer_balance`""")
sub("| `S`, `O`, `m` | Of the last statement:","| `S`, `O`, `m` | Of the last statement, before a refund lowers them (§6.10):")
sub("`P` is the `slot_count` of version 8, `1 + A × (2 + C + N)`. The new slots","`P` is the `slot_count` of version 15, `1 + A × (2 + C + N + F + D + Y) + A × (PLACES + 25)` (`payments-design.md` §4.2). The new slots")
sub("An APPROVAL slot is one of `1 + 2A + A × C ..= P − 1`.","Every slot below `P` keeps its number and its kind.")
sub("| 16 | i64 | `offer_paid` | what payments and credit took off the offer balance in the cycle |","| 16 | i64 | `offer_paid` | what payments, credit and refunds took off the offer balance in the cycle, less what take-backs put back on it; it can be below 0 |")
sub("""1. the window close and the rules for each approval, as in version 8; what is posted is a debit of the offer or of the standard balance (§6.2);
2. the new debits use a credit, if there is one (§6.4);
3. the payments of the step's window are credited and divided (§6.3, §6.4);
4. an offer in state `RECEIVED` is **taken in**.
""","""1. the window close and the rules for its approvals, as in version 15; what is posted is a debit of the offer or of the standard balance (§6.2);
2. the new debits use a credit, if there is one (§6.4);
3. payments, refunds and take-backs in the order of version 15; each payment is credited and divided (§6.3, §6.4), each refund and take-back finds its balance (§6.10);
4. an offer in state `RECEIVED` is **taken in**.
""")
sub("- With a confirmed approval (bit 0 of `legs`, `response` 1) the **request** decides:","- With a confirmed approval the **request** decides. Confirmed is one whose request record came and that was approved: by the issuer, by the network once its report is there, and from version 17 on by the issuer's late answer:")
sub("| Anything posted after the offer has ended,","""| A purchase with an estimate | by the day and the amount that its first approval has in the step that first posts, with every extension that joined it before |
| The network approved and its report is missing | by the clearing, and it stays so when the report comes |
| Anything posted after the offer has ended,""")
sub("So `x + y` is what version 8 would add for the whole balance (T25).","So `x + y` is what version 15 would add for the whole balance (T25).")
sub("otherwise the standard purchases of the cycle less `u`.","otherwise the standard purchases of the cycle less the new parts of their refunds and less `u`.")
sub("and otherwise `offer_purchases − v`.","and otherwise `offer_purchases` less the new parts of its refunds and less `v`.")
sub("gets `y`, whether anything has grace or not.\n","gets `y`, whether anything has grace or not.\n\nThe figures of the day in the HISTORY slots stay those of the whole account (`payments-design.md` §4.5).\n")
sub("4. The statement is written as in version 8 with","4. The statement is written as in version 15 with")
sub("## 7. The Amount That Keeps","""### 6.10 Refunds and take-backs

A refund belongs to the balance of the purchase it names: to the offer where `IN_OFFER` is set and something had been posted when it came, otherwise, and where it names none, to the standard balance. Its old part speaks of the last statement and its new part of the running cycle, as in `refunds-design.md`.

- **The old part lowers its part of the statement.** `S'` and `O'` are `S` and `O` less the old parts of the cycle's refunds, each of its own; what one lacks comes off the other, and `m' = min(m, S' + O')`. Payments are divided anew by these. So a refund moves money between the balances that were paid: with 10,000 standard and 60,000 of the offer on the statement and the minimum of 2,500 paid, which went to the offer, a refund of 60,000 for the purchase of the offer lets these 2,500 pay for the standard part, and 7,500 are left.
- **The new part** comes off the cycle's purchases of its balance, then off the other balance; the rest is a credit.
- **The days of a free cycle** count the purchases of each balance less its new parts.
- **The full-balance tests** read the parts as the refunds of §6.6 left them: one credited after the due day does not help.
- **A take-back** undoes this in the cycle of the refund: what the refund had taken from the statement comes back on its parts, the rest is a new debit of the refund's balance. In a later cycle all of it is a new debit of that balance. A credit covers a new debit first. Days that the step closes late count as if it had not come, and a statement that is tested while the refund is gone costs nothing for the days on which it stood.
- **The accrued sum stays.** The days on which the goods were owed for have been counted, and no refund and no take-back changes the sum (§17).
- **After the offer has ended** every refund is one of the standard balance, as every purchase is.

An account has a credit only while it owes nothing on its offer. So a payout (`credit-balance-design.md` §7) never meets an offer balance above 0.

## 7. The Amount That Keeps""")
sub("V1 to V30, VL1 to VL5, VP1 to VP8 and VI1 to VI6 hold with `OFFERS = 1`, some in another form:","The invariants of version 15 hold with `OFFERS = 1`, some in another form:")
sub("| VI2 | its first two sentences. What it says of the full-balance test, and VI3, are in VA4: an account","| V8, VP2, VP8 | with bit 4 of `flags` taken as 0 |\n| VI2 | of the bits of both marks alone. VI3 is not asked: what it says is in VA4, for an account")
sub("| VI5 | VA5 takes its place |","| VI5, VY9 | VA5 takes their place for an account whose offer runs or has ended |\n| VY7 | with the interest of both balances |")
sub("When `P` is more, both parts are covered,","**With refunds** the parts are `S'`, `O'` and `m'`, and `q` is read without what the refunds took off the offer part. One table decides it where no refund of the cycle has a new part, none was taken back, and payments and refunds together do not exceed the statement. For every other cycle with a refund VA5 decides.\n\n**With a dispute or a payment that came back** no line says what the two balances are (§12), and a checker names the invariants of such an account as skipped.\n\nWhen `P` is more, both parts are covered,")
sub("It needs no well-formed stream. There is no tolerance.","It takes refunds and take-backs by §6.10. It needs no well-formed stream. There is no tolerance.")
sub("A stream at version 16 with `OFFERS = 1` is well formed when it has the properties of `interest-design.md` §10, and each account has at most one offer, sent in range, after its opening, at a rate below its own.",
    "A stream at version 16 with `OFFERS = 1` is well formed when it has the properties that `payments-design.md` asks for, and each account has at most one offer, sent in range, after its opening, at a rate below its own. An account with an offer has in it no dispute and no payment that comes back (§12).")
cut("| A change of version inside a run |","## 13. House Rules","""| Estimates and extending requests | The first approval of a purchase decides for all its parts, by what it has asked for when something is first posted |
| An issuer that is silent | An approval by the network decides like the issuer's once its report is there |
| Merchant refunds, and their take-backs | §6.10 |
| A payout of a credit balance | Nothing: a credit exists only while the offer balance is 0 |
| Payments with a place of their own | `held` and the figures of HISTORY speak of the whole account. The division needs the sum of the cycle's payments alone |
| A change of version inside a run | None, in either direction. `--apply-rules` with any version on a stream at version 16, and `--apply-rules 16` on a stream of another version, refuse the start (`SWITCH-037`). A manifest names the version in `rules_version` and `OFFERS` in `offers_per_account` |

**A dispute beside an offer, and a payment that comes back beside one.** The principles are there: a credit for a billing error gives back the interest that was charged on it, at the rate at which it was charged, and the division can go around a disputed amount (comment 53-3); a payment that came back has repaid nothing (`payments-design.md` §6). The lines are not. Both need the balances of days that are past, and the HISTORY slots keep those of the whole account. No line of version 16 says what such an account owes on which balance, the two models stop there, and a checker names what it cannot judge (`OFFER-134`). What the lines will need:

- **Disputes.** The disputed amount for each balance, so that the division can go around it and each full-balance test can leave it out; and the days of each balance, so that what is given back is given back at its own rate.
- **Payments that come back.** What a return puts back on each balance is the difference between the division with it and without it, in the cycle of its credit. *Not to be assumed:* that an account has one balance to which the amount is added; that it has one mark of grace; that a payment which completed an offer by its last day is beyond recall. `payments-design.md` §14 has the reading for an accrued interest that the return makes due; the last OFFER_STATEMENT keeps `accrued_sum` for it.

**What areas that are not built will need.** Nothing of it is written here.

- **A complete statement.** The deferred-interest balance and its accrued interest under names of their own, the last day on the front page, and the figures of §8 in the layout of 1026.7(b)(13).
- **An account that changes.** No rate change by notice exists, so no protected balance does. An account whose rate changes for new purchases needs a second balance without a window and without an end. The two slot kinds can hold it, and then an offer and an old balance exclude each other. The division counts on the offer's rate being the lower one, and the accrued interest on one standard rate for its whole time.

""")
sub("| HR-A14 | Rounding | each balance truncated by itself |","| HR-A14 | Rounding | each balance truncated by itself |\n| HR-A15 | A refund | goes to the balance of its purchase, its old part on the statement and its new part on the cycle; one that names no purchase to the standard balance |\n| HR-A16 | Interest accrued on goods that went back | stays |")
sub("| **Files** |","""| **A refund beside an offer** | The parts of the statement are lowered and the cycle's payments divided anew | The refund is divided like a payment | The goods of one balance went back. Divided like a payment, 60,000 for the purchase of the offer would pay the dearer debts first and leave the offer standing |
| **A take-back in the same cycle** | The statement's parts come back, the rest is a new debit | All of it a new debit | The take-back restores what the refund changed; a statement whose refund is undone in time is owed as it was cut |
| **Files** |""")
sub("| §4.4 | 027 to 033 |","| §4.4 | 027 to 031, 033 |")
sub("| §6.5 | 054 to 060 |","| §6.5 | 054 to 060, 125, 130 |")
sub("| §6.6 | 061 to 065 |","| §6.6 | 061 to 065, 126, 129 |")
sub("| §6.9 | 082 |","| §6.9 | 082 |\n| §6.10 | 122 to 129, 131, 133 |")
sub("| §9 | 093 to 120 |\n| §9.1 | 100 to 116 |","| §9 | 093 to 120, 132, 134 to 136 |\n| §9.1 | 100 to 116, 132 |")
cut("Lines of the other files that are bounded","\n## 17. Open Questions","""Lines of the other files that are bounded to runs without offers, or to an account without a running one, because of this version: `INTEREST-029` to `INTEREST-031`, `INTEREST-041` to `INTEREST-043`, `INTEREST-052`, `INTEREST-060` to `INTEREST-062`, `INTEREST-078`, `LIFE-099`, `LIFE-197`, `DISP-097`, `DISP-098`, `DISP-121`, `PAY-008`, `PAY-055`, `PAY-056`, `PAY-081`, `PAY-082`, `PAY-086`, `PAY-087`, `PAY-090`, `PAY-100`, `PAY-180`, `STANDIN-164`, `STANDIN-169` and `STANDIN-179`. `PAY-098` and `PAY-177` name the recount with an offer. `WIRE-013` and `WIRE-124` name the version, and `WIRE-072`, `WIRE-078` and `LIFE-048` give the last APPROVAL slot by its number. `SETTLE-042`, `SETTLE-044`, `LIFE-079`, `LIFE-152` and `STANDIN-116` leave bit 4 of `APPROVAL.flags` aside. `LIFE-162`, `STANDIN-138`, `ENTRY-039` and `PAY-047` name the new bytes.
""")
s=s.rstrip('\n')+"""
5. What a dispute, and a payment that comes back, do to an account with an offer (§12).
6. Whether the interest that a deferred purchase has accrued is given back when its goods are (§6.10). Regulation Z is silent. 60,000 for 151 days at 24.00% have accrued 5,957 when they are refunded in full; the lines leave the sum, and one cent of another purchase left on the last day charges it. The other reading takes the refunded amount times the days from posting to refund off `accrued_sum`, never below 0.
7. Whether the amount that an estimate has when it is asked for, or the one that it has come to, is held against the least amount. The lines read the field of the approval when something is first posted: an estimate of 5,000 that 8,000 extend belongs to an offer from 10,000 on, and one of 30,000 that expired with nothing held, whose field is 0, does not.
8. Whether a surplus that a refund leaves goes back where it came from when the refund is taken back. Slots do not say where it went. An unnamed refund of 100 whose surplus paid 100 of a new purchase of the offer is put back on the standard balance.
9. Whether a refund above what its purchase posted belongs to that purchase's balance in full. The lines say so.
"""
open(P,'w',encoding='utf-8').write(s)
