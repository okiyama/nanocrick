from h import *
S=[opened(2_000_000),offer('1 Jan 10:10',2,0,10_000,1,6),buy('10 Jan 10:10',0,500_000),buy('20 May 10:10',1,500_000),pay('5 Jun 10:10',0,400_000)]
print('### no refund'); go(S+[('11 Jun 12:00',),('25 Jun 12:00',)],R=16,OFFERS=1,DAYS=215,every=6*HOUR,end='stop')
print('### refund of the offer, back the next day'); go(S+[refund('10 Jun 10:10',0,0,500_000),('10 Jun 13:00',),back('11 Jun 10:10',0,500_000),('11 Jun 13:00',),('25 Jun 12:00',),('2 Jul 12:00',)],R=16,OFFERS=1,DAYS=215,every=6*HOUR,end='stop')
