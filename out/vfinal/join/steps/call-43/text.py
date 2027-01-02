"""Call 43, the document part but for the new examples: python3 text.py DIR, DIR a tree at 495191fe (step 19).
Each text that is replaced must stand there exactly once. examples.py DIR comes after it."""
import sys
DIR = sys.argv[1].rstrip('/') + '/'
RULES = 'docs/intent/gym/card-year/rules/'
ENGINE = 'docs/intent/gym/card-year/engine/'
done = {}


def rep(path, old, new):
    p = DIR + path
    s = done[p] if p in done else open(p, encoding='utf-8').read()
    assert s.count(old) == 1, (path, s.count(old), old[:90])
    done[p] = s.replace(old, new)


# ---- finding 2: the order of the refunds of one day (PAYOUT-146)
rep(RULES + 'credit-balance-specs.md',
    'and of these the refunds by ascending `posted_then` and then by slot id and the disputes by slot id.',
    'and of these the refunds by ascending `posted_then`, then by ascending `REFUND.refund_s` (`u32` at byte 12) and then by slot id, and the disputes by slot id.')
rep(RULES + 'credit-balance-design.md',
    '*A claim of the day on which a refund came* is later than the refund when its stamp is, and then the refund returned nothing of it (CD22).\n',
    '*A claim of the day on which a refund came* is later than the refund when its stamp is, and then the refund returned nothing of it (CD22).\n\n'
    '*Refunds of one day* are played in the order of what was posted when each came, then of their stamps, and only then of their numbers. The sender chooses '
    'the number of a refund, and the claim between two refunds is placed by its stamp. Two refunds of 100,000 come on one day, the one with the higher number '
    'first, and 100,000 are claimed between them: the later refund returns all of the claim. When a third refund of that day goes, `refunded` stays 100,000 and '
    'the claim credits nothing (CD24). Played by their numbers, the refund that came later would be played first, before the claim, and the take-back of a refund '
    'that had nothing to do with it would give the claim 100,000 that another refund has returned. With the numbers in the order of the stamps both ways give '
    'the same (CD25). Within one step the refunds are credited by number (`DISP-042`); a claim that the same step takes in comes after all of them, so among '
    'them it is cut by both and returned by neither, in either order.\n')
rep(RULES + 'credit-balance-design.md',
    '| Day received | Of a request, a refund or a take-back: the day in which its window ends, `(S − 1) / DAY_NS`. The stamp of the record is kept and decides nothing |',
    '| Day received | Of a request, a refund or a take-back: the day in which its window ends, `(S − 1) / DAY_NS`. The stamp of the record is kept. That of a '
    'refund decides its place among the claims and the other refunds of its day when the purchase is played again (§14.1), and no stamp decides anything else |')

# ---- finding 5: DV8 and VR1
rep(RULES + 'disputes-specs.md',
    'the card year shall change none of its bytes from 27 on afterwards, whatever records arrive, except that `DISP-093` may raise `fee_credited` and `interest_credited`. [13(c)(2)-2, 13(h)]',
    'the card year shall change none of its bytes from 27 on afterwards, whatever records arrive, except that `DISP-093` may raise `fee_credited` and `interest_credited`, that, '
    'where `R` is 14 or higher, a step that accepts a take-back of a refund that names its approval sets the `refunded` (`u32` at byte 36) of an ended dispute as `PAYOUT-147` says, '
    'and that, where `R` is 15 or higher, a step that takes payments back sets `SET_ASIDE` of an ended dispute as `PAY-201` says. [13(c)(2)-2, 13(h)]')
rep(RULES + 'disputes-specs.md',
    'no dispute that had ended or was refused shall differ in its bytes from 27 on, except that, while the `closed_cycle` of the dispute was still running at the earlier one, '
    '`fee_credited` and `interest_credited` may have risen; no dispute that was open differ in `marks`, `disputed`, `turn`, `beside`, `opened_on` or `resolve_on`; and no claim or '
    'verdict that a slot held have changed or gone (DV8).',
    'no dispute that had ended or was refused shall differ in its bytes from 27 on, except that, while the `closed_cycle` of the dispute was still running at the earlier one, '
    '`fee_credited` and `interest_credited` may have risen, and that, where `R` is 14 or higher, the `refunded` (`u32` at byte 36) of an ended dispute may differ when a refund that names '
    'its approval is taken back at the later barrier and was not at the earlier one (`PAYOUT-147`); no dispute that was open differ in `marks`, `disputed`, `turn`, `beside`, `opened_on` '
    'or `resolve_on`; where `R` is 15 or higher, `SET_ASIDE` of a dispute that is in one of the states 1 to 6 at the later barrier be free to differ in both when a payment of the account '
    'is returned at the later barrier and was not at the earlier one (`PAY-201`); and no claim or verdict that a slot held have changed or gone (DV8).')
rep(RULES + 'disputes-design.md',
    '- **An ending is final.** Only two fields of an ended dispute can still change, the two credited charges, when a payment of the same cycle meets a smaller minimum (`DISP-069`).',
    '- **An ending is final.** Only two fields of an ended dispute can still change, the two credited charges, when a payment of the same cycle meets a smaller minimum (`DISP-069`). '
    'Two later versions each add one: from version 14 on the take-back of a refund of the purchase sets `refunded` anew (`../rules/credit-balance-design.md` §14.1), and from version 15 on '
    'a payment that comes back can turn `SET_ASIDE` (`payments-design.md` §8.6).')
rep(RULES + 'disputes-design.md',
    '| DV8 | two tables | every pair of barriers | an ended dispute does not change, but for §9, and no claim or verdict disappears |',
    '| DV8 | two tables | every pair of barriers | an ended dispute does not change, but for §9, with what versions 14 and 15 add there, and no claim or verdict disappears |')
rep(RULES + 'credit-balance-specs.md',
    'in one that is received and not credited, bit 3 of byte 49 as well; and the `refunded` of an ended dispute free to be above 0 when a refund that was taken back names its approval (VR1).',
    'in one that is received and not credited, bit 3 of byte 49 as well; in one that was taken back and names an approval, the `debit` (`u32` at byte 28) free to be what it was when the '
    'refund was credited, with `new_part + debit` at most its `refund_amount` as the bytes of the slot have them, not as the two refunds of `PAYOUT-144`; and the `refunded` of an ended '
    'dispute free to be above 0 when a refund that was taken back names its approval (VR1).')
rep(RULES + 'credit-balance-design.md',
    '| VR1, VR7, VR8 | allow for the fields and marks of a take-back |',
    '| VR1, VR7, VR8 | allow for the fields and marks of a take-back: a refund that was taken back keeps its `debit`, and a credited one its `posted_then` |\n'
    '| DV8 | lets the take-back of a refund set the `refunded` of an ended dispute about its purchase |')

# ---- finding 6: `stays` is signed
rep(RULES + 'credit-balance-specs.md',
    'the `REFUND.stays` (`u32` at byte 36) of those that were taken back, and the `credited`, `fee_credited` and `interest_credited` of its ended disputes (VC12).',
    'the `REFUND.stays` (`i32` at byte 36), also below 0, of those that were taken back, and the `credited`, `fee_credited` and `interest_credited` of its ended disputes (VC12).')

# ---- finding 7: the stamp of a refund
rep(RULES + 'disputes-specs.md',
    'when the record is no `DISPUTE_CLAIM` and no `DISPUTE_VERDICT`, and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks,',
    'when the record is no `DISPUTE_CLAIM` and no `DISPUTE_VERDICT`, and where `R` is 14 or higher no `REFUND` that names an approval, whose `REFUND.refund_s` `PAYOUT-146` and '
    '`PAYOUT-151` read when the approval is played again, and where `R` is 15 or higher no `PAYMENT`, for which `PAY-109` speaks,')

# ---- finding 9: VR7 looks at `posted_then`
rep(RULES + 'credit-balance-specs.md',
    'bytes 4 to 19 and, of one that was credited there, 28 to 31 of a REFUND slot that was received at the earlier one shall be what they were,',
    'bytes 4 to 19 and, of one that was credited there, 28 to 35 of a REFUND slot that was received at the earlier one shall be what they were,')

# ---- finding 11
rep(ENGINE + 'engine-specs.md',
    '- [ ] **NC-GYM-CARD-ENGINE-OPS-305** — Where `R` is 15, the operators shall write',
    '- [ ] **NC-GYM-CARD-ENGINE-OPS-305** — Where `R` is 15, and where `R` is 16 and `OFFERS` is 0, the operators shall write')
rep(ENGINE + 'engine-specs.md',
    '| `NC-GYM-CARD-ENGINE-OPS-335` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |',
    '| `NC-GYM-CARD-ENGINE-OPS-305`, `NC-GYM-CARD-ENGINE-OPS-335` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |')
rep(ENGINE + 'engine-design.md',
    'For every other record the four operators do what they do at `R = 15` (`NC-GYM-CARD-ENGINE-OPS-335`).',
    'For every other record the four operators do what they do at `R = 15` (`NC-GYM-CARD-ENGINE-OPS-335`), and with `OFFERS = 0` for every record (`NC-GYM-CARD-ENGINE-OPS-305`).')
rep(ENGINE + 'engine-design.md',
    'The masks of `card.network` (`32..40`) and `card.limit` (`40..48`) cover free bytes there.',
    'The masks of `card.network` (`32..40`) and `card.limit` (`40..48`) cover bytes there that are free in version 9; from version 14 on settlement writes `32..40` (§18).')

# ---- question 2: the condition of PAY-201
rep(RULES + 'payments-specs.md',
    'set `SET_ASIDE` of each dispute of the account with a `state` of 1 to 6 whose posting day, `opened_on`, lies in the cycle, or is `f`, to 0 when',
    'set `SET_ASIDE` of each dispute of the account with a `state` of 1 to 6 whose posting day, `opened_on`, lies in the cycle, or is `f`, and is not before the least '
    '`PAYMENT.credited_day` of the group, to 0 when')
rep(RULES + 'payments-design.md',
    'In every other cycle the claim keeps what it found (`PAY-201`, PB14).',
    'In every other cycle the claim keeps what it found (`PAY-201`, PB14). So does a claim of a day before the first of these payments was credited: no payment that came '
    'later can have changed what it found, though a credit that the dispute itself got since then can have made the cycle look free (PB21).')


# ---- questions 1 and 3, finding 10: the named limits, each with its case, its price and what it grows with
rep(RULES + 'credit-balance-design.md',
    '7. Whether a claim that was refused because a refund had returned everything is judged again when the refund is taken back. 60,000 refunded on 10 January, claimed on the 11th and '
    'taken back in the same window: the claim is refused (state 11), and 60,000 are owed and not in dispute. Judged again they would be in dispute.',
    '7. Whether a claim that a refund had refused or cut is judged again when the refund is taken back (for the owner). *Refused:* 60,000 refunded on 10 January, claimed on the 11th and '
    'taken back in the same window: the claim is refused (state 11), and 60,000 are owed and not in dispute. Judged again they would be in dispute. *Cut,* a **named limit**: 100,000 are '
    'bought, 60,000 of them refunded, and two hours later the whole 100,000 are claimed. 40,000 are left, so `disputed` is 40,000 (`DISP-053`). The refund is taken back and the claim '
    'won: it credits 40,000, and 60,000 are owed, where the account without the refund owes nothing. **60,000 cents against the cardholder** (CD28, which states what the rules give). '
    'A second claim about the purchase is refused as a duplicate (`DISP-049`). The loss is what the refund had cut from the claim, so it grows with the refund, up to all that was '
    'claimed. Nothing is given back here: `claim_amount` keeps what was asked for, but the `disputed` of an open dispute never changes (`DISP-131`), and to let a second claim come '
    'after a take-back would change what version 11 takes for a duplicate.')
i, j = done[DIR + RULES + 'credit-balance-design.md'].index('11. A refund and the verdict of one dispute on the same day'), done[DIR + RULES + 'credit-balance-design.md'].index('12. A part that is posted on the day')
done[DIR + RULES + 'credit-balance-design.md'] = done[DIR + RULES + 'credit-balance-design.md'][:i] + (
    '11. What the slots do not keep of the end of a dispute: its step, and what was posted to the purchase then (for the owner). The play again has the day of each refund and each '
    'ending and, of a refund, what was posted when it came (`PAYOUT-146`, `PAYOUT-152`). On one day it takes the refunds first, and what was posted at an ending it takes from the '
    'refunds that came after it, or from what is posted now. Where two disputes are about one purchase and more is posted to it later, three cases come out wrong. Each is a **named '
    'limit**: its example states what these rules give, so that a program can be compared on it, and not what would be right.\n\n'
    '   | Example | Case | The rules give | Right, as without the refund | Price |\n'
    '   |---|---|---|---|---|\n'
    '   | CD20 | a refund and the verdict of one dispute on one day, in two steps, the verdict first | 50,000 owed | 100,000 | **50,000 cents against the issuer** |\n'
    '   | CD26 | two verdicts while two refunds stand, then a part is posted, then the second refund goes | 50,000 owed | 100,000 | **50,000 cents against the issuer** |\n'
    '   | CD27 | a step that comes three days late credits two refunds and lets a dispute lapse on a day before theirs | 100,000 owed | 50,000 | **50,000 cents against the cardholder** |\n\n'
    '   *CD20.* 200,000 posted, 50,000 and 150,000 in dispute; on one day a refund of 100,000, the 50,000 found wrong, a refund of 50,000; the first refund goes, 100,000 more are '
    'posted, and the 150,000 are found wrong. They are credited in full. The slots keep the day of the verdict and of the refund and not their step, and the refund is taken to have '
    'come first. Taken the other way round, the error is as frequent and goes against the cardholder. *CD26.* 200,000 posted, 150,000 and 50,000 in dispute, refunds of 100,000 and '
    '200,000. Both claims are won and credit nothing, 100,000 more are posted, and the second refund goes. No refund came after the verdicts, so nothing in a slot says that only '
    '200,000 were posted then, and the second claim is taken to have credited 50,000 of the part that came later. One step a day is enough for it. *CD27.* A lapse is credited on '
    'the closed day on which it lapsed (`DISP-066`), a refund on the last day of its step (`REFUND-036`). So the play again puts the lapse before two refunds that the same step had '
    'credited first, and the refund that stands is taken to have returned 50,000 of the open claim.\n\n'
    '   Each grows with the amounts, and nothing bounds it below the purchase: with every amount twenty times as large each of the three is 1,000,000. The cure for all of them is one '
    'field on the DISPUTE slot for what was posted to the purchase when the dispute ended, with the time of its step. Bytes `32..40` of that slot are taken, and a field anywhere '
    'else in it changes the layout of version 11 under every version that reads it. REFUND `40..48` are free, but the fact is the dispute\'s.\n'
) + done[DIR + RULES + 'credit-balance-design.md'][j:]
rep(RULES + 'second-rate-design.md',
    '**400 cents against the cardholder** (RO9 of `versions-together-examples.md`). The cure divides the payments of the cycle again for every day on which such a refund stood.',
    '**400 cents against the cardholder** (RO9 of `versions-together-examples.md`). It grows with the payment that had paid for the part which the refund emptied, at most the refund, '
    'for the one day on which a refund can stand before it is taken back. The cure divides the payments of the cycle again for every day on which such a refund stood.')
rep(RULES + 'payments-design.md',
    'Of 6,000 drawn runs with disputes and returns nine are of this kind, with 761 cents in the worst.',
    'It grows with the credit and with the closed days of its cycle before it, at most the credit on each of them. Of 6,000 drawn runs with disputes and returns nine are of this kind, '
    'with 761 cents in the worst; that is a figure of those runs and no bound.')
rep(RULES + 'payments-design.md',
    '   The first is against the cardholder and can cost the interest of a whole cycle on everything bought in it. The second is for the cardholder, and at most the fee times the days between the due day and the return.',
    '   The first is against the cardholder, and the 70 cents are the least of it: the cycle that follows begins charged, and everything bought in it bears interest from its day. It '
    'grows with what is bought there. With 500,000 bought on 2 March, the first day of that cycle, it is `500,000 × 31 = 15,500,000` cent-days, **15,500 cents**, where the other '
    'reading has none. The second is for the cardholder, and at most the fee times the days between the due day and the return.')
rep(RULES + 'payments-design.md',
    'Of 6,000 drawn runs with disputes and returns five are of these two kinds.',
    'Both grow with the amount in dispute and with the days for which it stays so: a cent a day for each 1,000 cents at 36.5%. Of 6,000 drawn runs with disputes and returns five '
    'are of these two kinds. A claim of a day before the first of the returned payments was credited is not judged again at all, since it found the same with them and without them (PB21).')

for p, s in done.items():
    open(p, 'w', encoding='utf-8').write(s)
print(len(done), 'files')
