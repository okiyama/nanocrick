from story import *
A = '1 Jan'
rows = [(A, 'purchase 0 of 100,000'), (A, 'purchase 1 of 50,000'),
 ('5 Jan', 'claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0'), ('5 Feb', 'verdict 0: denied 100,000'),
 ('10 Feb', 'claim 1: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0'), ('15 Feb', 'verdict 1: upheld 100,000')]
show(run(7300, 46, rows), 'claimed with grace, denied, claimed again for the other error, upheld')
show(run(7300, 46, rows[:2] + [('10 Feb', 'claim 0: purchase 0, 100,000, unauthorized, posted 1 Jan, statement 0'), ('15 Feb', 'verdict 0: upheld 100,000')]), 'only the second claim')
show(run(7300, 46, rows, R=8, drop=('purchase 0 of 100,000',)), 'the year without the purchase')
w = [r if 'denied' not in r[1] else (r[0], 'verdict 0: withdrawn 100,000') for r in rows]
show(run(7300, 46, w), 'the first withdrawn on 5 Feb')
