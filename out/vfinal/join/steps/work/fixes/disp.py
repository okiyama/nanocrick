from ed import *
ed(D+'rules/disputes-refunds-examples.md',
('**The nine rules**','**The ten rules**'),
("| T9, a claim after the refund |","| T10, each refund from its day | a day or a statement counts as returned only what the refunds that had come off it have returned | `DISP-168` |\n| T9, a claim after the refund |"))
t=open(W+D+'rules/disputes-refunds-examples.md').read()
a=t.index("| T10, each"); l=t[a:t.index('\n',a)+1]; t=t.replace(l,''); b=t.index("| T9, a claim"); e=t.index('\n',b)+1; t=t[:e]+l+t[e:]
t=t.rstrip('\n')+"""

## RD17: two refunds ten days apart

Rate 73%, and nothing is paid, so interest runs. 100,000 and 500,000 are bought on 1 January, and the 100,000 are claimed on 28 January. The merchant returns 40,000 of them on 5 February and the other 60,000 on 15 February. The dispute is upheld on 20 February or on 5 March.

On the ten days from 5 to 14 February only the 40,000 had come off. What was in dispute of the rest, 60,000, was not owed on any of them, so a day keeps out `100,000 − 40,000 = 60,000` beside the refund (T10). A program that takes the 100,000 that both refunds together have returned keeps nothing out there and charges `60,000 × 10 = 600,000` cent-days, 1,200 cents, for money that was found wrong.

| Upheld on | | Interest given back | `interest_sum` after the day | Balance |
|---|---|---|---|---|
| 20 February | with T10 | 6,200 | 10,137,260 | 533,540 |
| 20 February | *without* | *6,200* | *10,737,260* | *533,540* |
| 5 March | with T10 | 8,359 | 2,272,108 | 568,027 |
| 5 March | *without* | *7,159* | *2,276,908* | *569,227* |

Upheld on 20 February, a refund of 40,000 alone or of 60,000 alone on 5 February, or one of 100,000 on 15 February, gives the same 10,137,260: once the money was found wrong, the day on which the merchant returned it makes no difference.
"""
open(W+D+'rules/disputes-refunds-examples.md','w').write(t)
ed(D+'rules/disputes-specs.md',
("the `disputed` of a dispute, and what was found wrong of it, as at most `disputed − refunded`, where a credited refund","the `disputed` of a dispute, and what was found wrong of it, as at most `disputed` less what was *returned by then*, which is its `refunded` less what those credited refunds take off that name its approval, have a `credited_day` not before its `opened_on` and have not come off there, and not below 0, where a credited refund"))
ed(D+'rules/disputes-design.md',("Nine rules join them, T1 to T9 in","Ten rules join them, T1 to T10 in"),("T8 stands in the fifth and T9 in the first.","T8 stands in the fifth, T9 in the first and T10 in the last."),
("The days before the refund, and the statements that it came too late for, keep the whole amount (T4).","The days before the refund, and the statements that it came too late for, keep the whole amount (T4). Of two refunds each counts from its own day: `refunded` is one figure, so a day takes off it what the refunds that had not come yet take off (T10, RD17)."))
ed(D+'proof/proof-specs.md',("fail if it ran other than 25 streams of a refund beside a dispute","fail if it ran other than 27 streams of a refund beside a dispute"))
ed(D+'proof/proof-design.md',("**25 streams of a refund beside a dispute**","**27 streams of a refund beside a dispute**"),("RD12 and RD13 with each of their two days of a verdict;","RD12, RD13 and RD17 with each of their two days of a verdict;"),
("| A new claim finds an older one in its way for what a refund has returned of it | RD16 |\n","| A new claim finds an older one in its way for what a refund has returned of it | RD16 |\n| A day before the second of two refunds counts both as returned | RD17 |\n"))
p=W+T+'disputes/disputes_refunds.py'; t=open(p).read()
for a,b in (("""              UPHELD(25, 60_000), (25, 'found', 1, 1, 50_000)], {}, {20: dict(open_second=50_000), 25: dict(credited=20_000, second=50_000, posted_balance=0)}),
""","""              UPHELD(25, 60_000), (25, 'found', 1, 1, 50_000)], {}, {20: dict(open_second=50_000), 25: dict(credited=20_000, second=50_000, posted_balance=0)}),
    *(('RD17', [(1, 'buy', 0, 100_000, 1), (1, 'buy', 1, 500_000), (28, 'claim', 0, 0, 100_000, 1, 0), *back, UPHELD(day, 100_000)], HIGH,
       {day: dict(credited=0, interest_credited=given, interest_sum=left, posted_balance=owed)})
      for back, day, given, left, owed in (([(36, 'refund', 0, 0, 40_000), (46, 'refund', 1, 0, 60_000)], 51, 6_200, 10_137_260, 533_540),
                                           ([(36, 'refund', 0, 0, 40_000), (46, 'refund', 1, 0, 60_000)], 65, 8_359, 2_272_108, 568_027))),
"""),("'T7', 'T8', 'T9'):","'T7', 'T8', 'T9', 'T10'):"),("DISP-155 to DISP-168.","DISP-155 to DISP-168.")):
    assert t.count(a)==1,a[:80]; t=t.replace(a,b)
open(p,'w').write(t)
