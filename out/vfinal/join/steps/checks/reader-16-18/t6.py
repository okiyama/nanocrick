from h import *
def q(t,rows,**p): print('#####',t); go(rows,**p)
o=lambda *a,**k:opened(*a,**k)
q('a payment before the opening comes back',[part('1 Jan 10:10',0,10_000),pay('3 Jan 10:10',0,10_000),o(day=15,at='5 Jan 14:00'),('8 Jan 09:00',),bounce('8 Jan 10:10',0,10_000,'3 Jan 10:10'),('8 Jan 12:00',),('10 Feb 12:00',),('20 Feb 12:00',)],R=18)
q('opens mid-cycle on 20 Jan, day 15; unpaid: fee and interest',[o(day=15,at='20 Jan 14:00'),buy('21 Jan 10:10',0,50_000),('16 Feb 12:00',),('11 Mar 12:00',),('17 Mar 12:00',)],R=18,DAYS=100,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100)
S=[o(1_000_000),offer('1 Jan 10:10',1,730,10_000,1,6),buy('10 Jan 10:10',0,9_000),buy('12 Jan 10:10',1,60_000),pay('5 Feb 10:10',0,5_000)]
q('offer: standard purchase refunded after a payment',S+[('5 Feb 12:00',),refund('10 Feb 10:10',0,0,9_000),('10 Feb 12:00',),('25 Feb 12:00',),('2 Mar 12:00',)],R=16,OFFERS=1,DAYS=80)
q('offer: and taken back next day',S+[refund('10 Feb 10:10',0,0,9_000),back('11 Feb 10:10',0,9_000),('11 Feb 12:00',),('25 Feb 12:00',),('2 Mar 12:00',)],R=16,OFFERS=1,DAYS=80)
q('offer on an account that opens in mid-cycle, silent issuer',[o(1_000_000,day=15,at='20 Jan 14:00'),offer('20 Jan 15:00',1,730,10_000,1,6),buy('21 Jan 10:10',0,50_000),buy('20 Feb 10:10',1,50_000),('16 Feb 12:00',),('20 Feb 12:00',),('10 Mar 12:00',),('17 Mar 12:00',)],R=18,OFFERS=1,DAYS=100)
