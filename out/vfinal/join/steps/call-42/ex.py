from h import *
import contextlib,io
def w(ms,when):
    for n,m in ms.items():
        l=m.ledger(0) if n=='A' else None
        if n=='A':
            print(' ',when,'bal',l.posted_balance,'sum',l.interest_sum,'gr',l.grace,'pd',l.past_due,'fee',l.cycle_late_fee,'|',[(z.new_balance,z.minimum_due,z.interest_sum,z.payments) for z in (m.statement(0,i) for i in range(min(l.cycles_closed,m.C)))],'|',[(d.state,d.disputed,'c',d.credited,'r',d.refunded,d.fee_credited,d.interest_credited,d.marks) for d in m.disputes(0) if d.legs],'|',[(q.state,q.debit,q.posted_then,q.stays) for q in m.refunds(0) if q.legs],'|',[(y.state,y.sum0,y.interest_added,y.fee_charged,y.marks) for _,y in m.places(0) if y.legs] if l.cycles_closed<9 and m.R>14 else '')
import h
h.show=lambda g,ms,when: w(ms,when)
def ex(name,rows,**p):
    print(name); k=dict(F=p.pop('F',0),D=p.pop('D',0)); go(rows,end='stop',**k,**p)
P200=lambda x=200000,lim=400000:[opened(lim,15),ask('1 Jan 10:10',0,x),part('1 Jan 10:20',0,x)]
opened0=lambda limit,day=15,at='31 Dec 23:00':(at,lambda k:k.open(0,limit,day,0))
def base(x=200000,lim=400000): return [opened0(lim),ask('1 Jan 10:10',0,x),part('1 Jan 10:20',0,x)]
c0=lambda x,at='3 Jan 13:10':claim(at,0,0,x,1,0)
R1=lambda y=100000,at='5 Jan 10:10',j=0:refund(at,j,0,y)
ex('CD14',base()+[c0(50000),R1(),R1(at='5 Jan 11:10',j=1),('5 Jan 12:00',),back('6 Jan 10:10',0,100000),('6 Jan 11:00',),verdict('7 Jan 10:10',0,50000),('7 Jan 11:00',)],R=14,F=2,D=1)
ex('CD15',base()+[c0(50000),R1(),R1(at='5 Jan 11:10',j=1),verdict('5 Jan 12:10',0,50000),('5 Jan 13:00',),back('6 Jan 10:10',0,100000),('6 Jan 11:00',)],R=14,F=2,D=1)
ex('CD16',base()+[c0(50000),verdict('4 Jan 10:10',0,50000),('4 Jan 11:00',),R1(),R1(at='5 Jan 11:10',j=1),('5 Jan 12:00',),back('6 Jan 10:10',0,100000),('6 Jan 11:00',)],R=14,F=2,D=1)
ex('CD17',base(100000)+[c0(100000),verdict('4 Jan 10:10',0,100000),('4 Jan 11:00',),R1(),R1(at='5 Jan 11:10',j=1),('5 Jan 12:00',),back('6 Jan 10:10',0,100000),('6 Jan 11:00',)],R=14,F=2,D=1)
ex('CD18',base()+[c0(100000),claim('3 Jan 14:10',1,0,100000,1,0,reason=1),R1(150000),R1(200000,at='5 Jan 11:10',j=1),('5 Jan 12:00',),verdict('6 Jan 10:10',0,100000),verdict('6 Jan 10:20',1,100000),('6 Jan 11:00',),back('6 Jan 11:10',1,200000),('6 Jan 12:00',)],R=14,F=2,D=2)
ex('CD19',base(60000)+[c0(60000),R1(60000),verdict('6 Jan 10:10',0,60000),back('6 Jan 11:10',0,60000),('6 Jan 12:00',),R1(60000,'12 Jan 10:10',1),('12 Jan 11:00',)],R=14,F=2,D=1)
ex('CD20',[opened0(400000),ask('1 Jan 10:10',0,300000),part('1 Jan 10:20',0,200000,0,1),c0(50000),claim('3 Jan 14:10',1,0,150000,1,0,reason=1),R1(),verdict('5 Jan 11:10',0,50000),R1(50000,'5 Jan 12:10',1),('5 Jan 13:00',),back('6 Jan 10:10',0,100000),('6 Jan 11:00',),part('6 Jan 11:10',0,100000,1,0),verdict('7 Jan 10:10',1,150000),('7 Jan 11:00',)],R=14,F=2,D=2)
T10=[opened(100000),ask('1 Jan 10:10',0,30000),part('1 Jan 10:20',0,30000),pay('25 Jan 10:10',0,2000),claim('26 Jan 10:10',0,0,28000,1,0),verdict('27 Jan 10:10',0,28000)]
ex('PB10',T10+[('25 Jan 11:00',),('27 Jan 11:00',),bounce('28 Jan 10:10',0,2000,'25 Jan 10:10'),('28 Jan 11:00',),claim('29 Jan 10:10',1,0,2000,1,0,reason=1),verdict('30 Jan 10:10',1,2000),('30 Jan 11:00',)],R=15,D=2,DAYS=31,LATE_FEE_FIRST=3000)
ex('PB15',T10+[('5 Feb 00:00',),bounce('5 Feb 10:10',0,2000,'25 Jan 10:10'),('5 Feb 11:00',)],R=15,D=2,DAYS=60,LATE_FEE_FIRST=3000)
ex('PB16',[opened(200000),ask('1 Jan 10:10',0,1000),part('1 Jan 10:20',0,1000),claim('3 Jan 10:10',0,0,1000,1,0),verdict('4 Jan 10:10',0,1000,2),ask('9 Feb 10:10',1,100000),part('9 Feb 10:20',1,100000),('4 Mar 13:00',),pay('10 Mar 10:10',0,1000),('3 Apr 00:00',),bounce('3 Apr 10:10',0,1000,'10 Mar 10:10'),('3 Apr 11:00',),pay('21 Apr 10:10',1,106405),('21 Apr 11:00',),('2 May 00:00',)],quiet=('1 Mar 12:00','4 Mar 12:00'),R=15,D=1,DAYS=125)
A17=[opened(200000),ask('1 Jan 10:10',0,60000),part('1 Jan 10:20',0,30000,0,1),ask('1 Jan 11:10',1,30000),part('1 Jan 11:20',1,30000),claim('13 Jan 10:10',1,1,30000,1,0),verdict('19 Jan 10:10',1,15000),refund('21 Jan 10:10',0,0,30000),part('3 Feb 10:10',0,30000,1,0),claim('12 Mar 10:10',0,0,30000,34,2,1),pay('14 Mar 10:10',1,40000)]
for g_ in (1,0): ex('PB17',A17+[pay('22 Feb 10:10',0,40000),bounce('2 Apr 10:10',0,40000,'22 Feb 10:10')]*g_+[('13 Mar 00:00',),('2 Apr 11:00',),('2 Apr 00:00',)],R=15,F=1,D=2,DAYS=130)
A18=[opened(200000),ask('1 Jan 10:10',0,60000),part('1 Jan 10:20',0,30000,0,1),part('4 Jan 10:10',0,30000,1,0),ask('3 Feb 10:10',1,10000),part('3 Feb 10:20',1,10000),claim('7 Feb 10:10',0,0,30000,1,0),verdict('9 Feb 10:10',0,30000)]
for g_ in (1,0): ex('PB18',A18+[pay('29 Feb 10:10',0,1000),bounce('1 Mar 10:10',0,1000,'29 Feb 10:10')]*g_+[('7 Feb 00:00',),('9 Feb 00:00',),('9 Feb 11:00',),('10 Feb 00:00',),('25 Feb 00:00',),('1 Mar 11:00',),('2 Mar 00:00',)],R=15,D=1,DAYS=62)
ex('OA7',[(part('1 Jan 10:10',0,10000)),opened(50000,15,3650,'5 Jan 14:00'),ask('5 Jan 16:10',1,20000),part('5 Jan 16:20',1,20000),claim('6 Jan 10:10',0,0,10000,1,0),('9 Jan 00:00',),verdict('9 Jan 10:10',0,10000),('9 Jan 11:00',),('10 Jan 00:00',)],R=18,D=1)
