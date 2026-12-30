from story import *
B = '1 Jan'; P100, P50 = (B, 'purchase 0 of 100,000'), (B, 'purchase 1 of 50,000')
cl = lambda d, r='not as agreed': (d, f'claim 0: purchase 0, 100,000, {r}, posted 1 Jan, statement 0')
v = lambda d, w: (d, f'verdict 0: {w} 100,000')
def go(name, rate, days, rows, **k): show(run(rate, days, rows, **k), name)
print('=== 1 late payment restores grace: only 100,000 bought + 50,000; 50,000 paid on 30 Jan (after the due day), claim 26 Jan upheld 10 Feb, rate 24.99')
r = [P100, P50, ('30 Jan', 'payment of 50,000'), cl('26 Jan'), v('10 Feb', 'upheld')]
go('v11', 2499, 60, r); go('without the purchase', 2499, 60, r, R=8, drop=('purchase 0 of 100,000',)); go('nobody complains', 2499, 60, r, R=8)
print('=== 2 a denied dispute: claimed with grace 5 Jan, denied on the last day 1 Apr, paid on the due day after')
r = [P100, cl('5 Jan'), v('31 Mar', 'denied'), ('24 Apr', 'payment of 100,000')]
go('v11, grace at the notice', 2499, 125, r)
go('nobody complains, paid 24 Apr', 2499, 125, r, R=8)
r = [P100, cl('26 Jan'), v('31 Mar', 'denied'), ('24 Apr', 'payment of 100,000')]
go('v11, no grace at the notice (after the due day)', 2499, 125, r)
print('=== 3 past-due mark'); r = [P100, cl('26 Jan'), v('28 Jan', 'upheld')]; go('v11', 0, 45, r)
print('=== 5 other: partial credit 60,000 of 100,000'); r = [P100, P50, cl('26 Jan'), ('10 Feb', 'verdict 0: upheld 60,000')]; go('v11', 7300, 60, r)
