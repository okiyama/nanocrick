"""The new examples of payments that come back, day by day on both models, with their statements: what the hand values are checked against."""
from rh import *
B=dict(DAYS=130,F=1,D=2,N=4)
base17=[opened(200000),buy('1 Jan 10:10',0,30000),buy('1 Jan 11:10',1,30000),claim('13 Jan 10:10',0,1,30000,1,0,reason=1),verdict('19 Jan 10:10',0,15000),refund('21 Jan 10:10',0,0,30000),('2 Feb 12:00',),buy('3 Feb 10:10',2,30000)]
print('PB17 with'); go(base17+[pay('22 Feb 10:10',0,40000),('2 Mar 12:00',),claim('12 Mar 10:10',1,2,30000,34,2),pay('14 Mar 10:10',1,40000),bounce('2 Apr 10:10',0,40000,'22 Feb 10:10'),('2 Apr 11:00',)],R=15,end='stop',**B)
print('PB17 without'); go(base17+[('2 Mar 12:00',),claim('12 Mar 10:10',1,2,30000,34,2),pay('14 Mar 10:10',1,40000),('2 Apr 11:00',)],R=15,end='stop',**B)
b16=[opened(200000),buy('1 Jan 10:10',0,1000),claim('3 Jan 10:10',0,0,1000,1,0),verdict('4 Jan 10:10',0,1000,2),('2 Feb 12:00',),buy('9 Feb 10:10',1,100000)]
for w,x in (('with',[pay('10 Mar 10:10',0,1000),bounce('3 Apr 10:10',0,1000,'10 Mar 10:10')]),('without',[])):
    print('PB16',w); go(b16+x+[('4 Mar 13:00',),('3 Apr 12:00',),('2 May 12:00',)],R=15,end='stop',quiet=('1 Mar 12:30','4 Mar 11:30'),**B)
# item 6 of section 19: a fee charged again on a cut statement; the returned fee and everything bought in the cycle that loses its grace
base=[opened(1_000_000),buy('1 Jan 10:10',0,30000),buy('10 Jan 10:10',1,10000),pay('25 Jan 10:10',0,2000),claim('26 Jan 10:10',0,0,28000,1,0),verdict('27 Jan 10:10',0,28000),bounce('5 Feb 10:10',0,2000,'25 Jan 10:10')]
for big in (0,500000):
    print('item 6, bought on 2 March',big); go(base+[('5 Feb 12:00',),pay('20 Feb 10:10',1,12292)]+([buy('2 Mar 10:10',2,big)] if big else [])+[('3 Mar 12:00',),('2 Apr 12:00',)],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,end='stop',**B)
