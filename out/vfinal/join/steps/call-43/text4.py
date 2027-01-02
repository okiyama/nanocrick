"""Call 43, fourth pass: three sentences that the plays of scale43.py, lines_rows.py and trace.py (seed 703099) asked for.
python3 text4.py <worktree>; each edit exactly once, after text.py, examples.py, text2.py and text3.py."""
import sys
R = sys.argv[1] + '/docs/intent/gym/card-year/rules/'
n = 0


def edit(path, *pairs):
    global n
    s = open(path, encoding='utf-8').read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, s.count(old), old[:80])
        s = s.replace(old, new)
    open(path, 'w', encoding='utf-8').write(s)
    n += 1


edit(R + 'payments-design.md',
     # item 6: what the 15,500 cents are compared with
     ("With 500,000 bought on 2 March, the first day of that cycle, it is `500,000 × 31 = 15,500,000` cent-days, **15,500 cents**, where the other reading has none.",
      "With 500,000 bought on 2 March, the first day of that cycle, it is `500,000 × 31 = 15,500,000` cent-days, **15,500 cents**, also when the statement of 1 March is paid in full and in time; in the other reading the cycle is then free and they bear none."),
     # item 5: the other direction, which seed 703099 of the drawn runs shows
     ("Of 6,000 drawn runs with disputes and returns nine are of this kind, with 761 cents in the worst; that is a figure of those runs and no bound.",
      "Of 6,000 drawn runs with disputes and returns nine are of this kind, with 761 cents in the worst; that is a figure of those runs and no bound. "
      "The two sums can differ the other way as well, where a refund was credited in the cycle before the credit of the dispute and that credit gives the cycle before it its grace back. The cycle then no longer begins charged. "
      "`DISP-092` takes `amount × days` off a sum that was added up day by day while it did, so the refund stays in it for the days that were closed before it was credited. "
      "Formed from the days, the sum has what is missing on the statement, which the refund has lowered, from the cut on. With 20,000 refunded after 13 closed days that is `20,000 × 13 = 260,000` cent-days, 171 cents at 24%, "
      "which the account owes less after the return than the account to which the payment never came."))
edit(R + 'credit-balance-specs.md',
     ("with `new_part + debit` at most its `refund_amount` as the bytes of the slot have them, not as the two refunds of `PAYOUT-144`; and the `refunded` of an ended dispute",
      "with `new_part + debit` at most its `refund_amount` as the bytes of the slot have them, not as the two refunds of `PAYOUT-144`; the sum of `debit` over the credited refunds of an approval taken with those two refunds, "
      "so that what stays of a refund that was taken back lowers it; and the `refunded` of an ended dispute"))
print(n, 'files')
