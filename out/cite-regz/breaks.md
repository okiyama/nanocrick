# Proposed entries

Both are faults of the rules against their source. The programs do what the rules say. Reproduce with `python3 /home/claude/nc/out/cite-regz/repro.py` (cases 1 and 2); run on Python model A at R = 3 only.

## B-NEW-cite-regz-1: a payment overtaken by a higher number is never credited

Payment number 1 (100 cents) on 10 January, number 0 (600,000 cents) on 12 January, due day 24 January. After the TICK of 25 January 00:00 the account owes 602,900, is past due and has been charged 3,000. AUTH-051 and HR-30 ask for this. 12 CFR 1026.10(a) requires a received payment to be credited. At R = 2 the money is lost in the same way, without the fee. Status: open; a ruling on `rules-design.md` §16 question 3 decides it.

## B-NEW-cite-regz-2: a fee caused by late crediting is never reversed

A payment of the whole balance stamped 24 January 23:59:59 stands after the TICK of 25 January 00:00. It is credited at 01:00, and the late fee of 3,000 stays. 12 CFR 1026.10(c) requires such a charge to be credited back in the next billing cycle. A well-formed stream cannot contain this order. Status: open; either a rule for the reversal, or a sentence that receipt is defined by position and the clause is not followed for such streams.
