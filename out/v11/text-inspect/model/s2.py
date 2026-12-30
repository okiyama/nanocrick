"""Reader S2 of the first inspection and fork 4."""
from story import *
r=[('1 Jan','purchase 0 of 600,000'),('1 Jan','purchase 1 of 100'),('26 Jan','claim 0: purchase 0, 600,000, not as agreed, posted 1 Jan, statement 0'),('26 Jan 13:00','claim 1: purchase 1, 100, not as agreed, posted 1 Jan, statement 0'),('28 Jan','verdict 0: upheld 600,000'),('29 Jan','purchase 2 of 2,000')]
m=run(0,40,r); show(m,'S2 case'); b=Book(m,0); print('S1 asks', b.Q(1, 2))
r=[('1 Jan','purchase 0 of 60,000'),('1 Jan','purchase 1 of 1,500'),('5 Feb','claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0'),('10 Feb','payment of 1,500'),('1 Mar','verdict 0: upheld 60,000')]
show(run(0,75,r),'fork 4'); show(run(0,75,r,R=8,drop=('purchase 0 of 60,000',)),'fork 4 without the purchase')
