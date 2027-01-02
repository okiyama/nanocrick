"""Hand cases of the reader about take-backs: each on both models, with and without the refund that is taken back."""
from rh import *
def both(name,rows,drop,**par):
    print('=====',name); P=dict(R=14,F=4,D=3,DAYS=31,**par)
    for what,rs in (('with',rows),('without the refund that goes',[x for x in rows if len(x)<3 or x[2]!=drop])):
        print('--',what); go([x[:2] for x in rs]+[('20 Jan 00:00',)],end='stop',**P)
t=lambda row,n:(*row,n)
# H1: two refunds of one day, the one with the higher number came first, and a claim between them
both('H1',[opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,200000,0,1),refund('5 Jan 02:10',1,0,100000),claim('5 Jan 05:10',0,0,100000,1,0),
  refund('5 Jan 07:10',0,0,100000),t(refund('5 Jan 09:10',2,0,10000),2),('5 Jan 12:00',),t(back('6 Jan 10:10',2,10000),2),('6 Jan 12:00',),part('7 Jan 10:10',0,100000,1,0),verdict('8 Jan 10:10',0,100000)],2)
# H1b the same with the numbers in the order of arrival
both('H1b',[opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,200000,0,1),refund('5 Jan 02:10',0,0,100000),claim('5 Jan 05:10',0,0,100000,1,0),
  refund('5 Jan 07:10',1,0,100000),t(refund('5 Jan 09:10',2,0,10000),2),t(back('6 Jan 10:10',2,10000),2),part('7 Jan 10:10',0,100000,1,0),verdict('8 Jan 10:10',0,100000)],2)
# H2: CD23 without its third refund: two verdicts, a later part, and no refund between them
both('H2',[opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,200000,0,1),claim('2 Jan 10:10',0,0,150000,1,0),claim('2 Jan 10:20',1,0,50000,1,0,reason=1),
  refund('3 Jan 10:10',0,0,100000),t(refund('5 Jan 10:10',1,0,200000),1),verdict('5 Jan 12:10',0,150000),verdict('5 Jan 12:20',1,50000),('5 Jan 14:00',),part('6 Jan 09:10',0,100000,1,0),t(back('6 Jan 10:10',1,200000),1)],1)
# H3: one late step credits two refunds and lets a dispute lapse on an earlier day; cycle day 15, claim of 3 January lapses on 15 March
P3=dict(DAYS=100)
print('===== H3'); rows=[opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,200000,0,1),claim('3 Jan 10:10',0,0,50000,1,0),claim('1 Feb 10:10',1,0,150000,1,0,reason=1),
  t(refund('15 Mar 14:10',0,0,100000),0),refund('15 Mar 15:10',1,0,50000),('18 Mar 13:05',),t(back('18 Mar 13:10',0,100000),0),('18 Mar 15:00',),part('19 Mar 10:10',0,100000,1,0),verdict('20 Mar 10:10',1,150000),('21 Mar 00:00',)]
for what,rs in (('with',rows),('without the refund that goes',[x for x in rows if len(x)<3])):
    print('--',what); go([x[:2] for x in rs],quiet=('15 Mar 12:30','18 Mar 11:30'),end='stop',R=14,F=4,D=3,**P3)
# H4: the stamp of the refund alone decides (DISP-148): CD22 with the first refund stamped one hour after the claim but in the window before it is not possible; both in one window
for s1,s2,n in (('5 Jan 05:20','5 Jan 05:10','claim before refund by stamp, one step'),('5 Jan 05:10','5 Jan 05:20','refund before claim by stamp, one step')):
    print('===== H4',n); go([opened(9_000_000,15,0),ask('1 Jan 10:10',0,300000),part('5 Jan 01:10',0,200000,0,1),refund(s1,0,0,150000),claim(s2,0,0,200000,5,0),refund('5 Jan 07:10',1,0,200000),('5 Jan 09:00',),back('6 Jan 07:10',1,200000),('6 Jan 09:00',)],end='stop',R=14,F=2,D=1,DAYS=31)
