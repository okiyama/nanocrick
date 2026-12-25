from model import *
n=0
def eq(x,y,label=""):
    global n; n+=1
    assert x==y, (label,x,y)
# vectors STMT-104
for (q,r),want in zip([(0,10000),(930000,0),(999,3650),(1000,3650),(364,10000),(365,10000),(3649999,1),(3650000,1),(310000,2499),(4600000000000000000,10000)],
                      [0,0,0,1,0,1,0,1,212,12602739726027397]): eq(interest_of(q,r),want,q)
for (b,f,i),want in zip([(-1,0,0),(0,0,0),(1,0,1),(2500,0,930),(30930,0,930),(163200,0,868),(163200,0,869),(200000,0,3945),(615245,3000,12245),(9000,2500,6500),(5000000000,65535,49999999)],
                        [0,0,1,2500,2500,2500,2501,5945,21397,9000,99999999]): eq(minimum_due(4,b,f,i),want,b)
J=lambda d,H=9,M=0: ns(2028,1,d,H,M)
F=lambda d,H=9: ns(2028,2,d,H)
def base(pays=(), end=ns(2028,4,2), rate=3650, amt=100000, **kw):
    ev=[OPEN(ns(2027,12,31,23),0,500000,1,rate),DECIDE(J(10),0,0,amt),RECORD(J(10),0,0,amt),CLEAR(J(10,10),0,0,amt)]
    ev+=[PAY(t,0,k,a) for k,(t,a) in enumerate(pays)]
    return Card(DAYS=200,**kw).run(stream(ev,end))
# 1 nothing paid: statement 0 is the empty one closed 1 Jan, statement 1 closes 1 Feb
m=base(end=ns(2028,4,2)); s0,s1,s2,s3=m.stmt[0][:4]; L=m.ledger[0]
eq(s0["new_balance"],0); eq(date_of(s0["closing_day"]),datetime.date(2028,1,1))
eq(s1["new_balance"],100000); eq(s1["interest_sum"],0); eq(s1["flags"],0); eq(s1["minimum_due"],2500)
eq(date_of(s1["due_day"]),datetime.date(2028,2,24)); eq(s1["cut_day"],day_of(2028,2,2))
eq(s2["late_fee"],2500); eq(s2["interest_sum"],100000*23+102500*6); eq(s2["new_balance"],105415)
eq(s2["flags"],3); eq(s2["minimum_due"],1054+2500+2915)
eq(s3["interest_sum"],105415*23+109515*8); eq(s3["new_balance"],112815); eq(s3["late_fee"],4100)
eq(L["grace"],1)
# 2 paid in full on the due day: no interest ever
m=base(pays=[(F(24),100000)]); eq(m.ledger[0]["posted_balance"],0); eq([s["interest_sum"] for s in m.stmt[0][:4]],[0]*4); eq(m.ledger[0]["grace"],0)
# 3 one cent short: full test fails, minimum met
m=base(pays=[(F(24),99999)]); s2=m.stmt[0][2]; eq(s2["late_fee"],0); eq(s2["flags"],2)
eq(s2["interest_sum"],1*23+1*6); eq(s2["new_balance"],1); eq(s2["minimum_due"],1)
# 4 paid day after due: retro counts, later days on reduced balance
m=base(pays=[(F(25),102500)]); s2=m.stmt[0][2]; eq(s2["interest_sum"],2300000); eq(s2["new_balance"],2300)
# 5 next cycle after a full payment (bit 0 set, bit 1 clear) then grace returns
m=base(pays=[(F(25),102500),(ns(2028,3,10),2300)]); eq(m.stmt[0][3]["interest_sum"],2300*8); eq(m.stmt[0][3]["new_balance"],18); eq(m.ledger[0]["grace"],0)
# 6 purchases of a grace-lost-later cycle are summed from their posting day
extra=[DECIDE(F(10),0,1,5000),RECORD(F(10),0,1,5000),CLEAR(F(10,10),0,1,5000)]
ev=[OPEN(ns(2027,12,31,23),0,500000,1,3650),DECIDE(J(10),0,0,1000),RECORD(J(10),0,0,1000),CLEAR(J(10),0,0,1000)]+extra
m=Card(DAYS=200).run(stream(ev,ns(2028,3,2))); s2=m.stmt[0][2]
eq(s2["late_fee"],1000); eq(s2["interest_sum"], 5000*15 + 1000*23 + 7000*6)   # 10..24 Feb = 15 days
# 7 rate zero: balance unchanged by interest
m=base(rate=0); eq(m.stmt[0][2]["new_balance"],102500); assert m.stmt[0][2]["interest_sum"]>0; n+=1
# 8 R3 has no interest, R2 no fee, R1 no tests
for R,nb,fl in ((3,102500,1),(2,100000,1),(1,100000,0)):
    m=base(R=R,rate=0); s2=m.stmt[0][2]; eq((s2["new_balance"],s2["flags"],s2["interest_sum"],m.ledger[0]["grace"]),(nb,fl,0,0))
# 9 opening: rate fixed, second open ignored, bad rate dead-lettered
t=ns(2028,1,2)
c=Card().run([OPEN(t,0,10,1,10000),OPEN(t,0,99,2,5),OPEN(t,1,10,1,10001),OPEN(t,1,10,1,0,reserved=1)])
eq(c.auth[0]["rate"],10000); eq(c.auth[0]["credit_limit"],10); eq(len(c.dlq),2); eq(c.auth[1]["status"],0)
# 10 ignored tick
c=Card(); c.push(TICK(ns(2027,1,1))); eq(c.world["ticks_ignored"],1); eq(c.world["run_tag"],1)
# 11 K1: a non-midnight tick leaves the step's clearing out of the closed day
def k1(tick):
    ev=[OPEN(ns(2027,12,31,23),0,500000,1,3650),DECIDE(J(10),0,0,1000),RECORD(J(10),0,0,1000),CLEAR(J(10),0,0,1000),
        DECIDE(F(25),0,1,500),RECORD(F(25),0,1,500),CLEAR(F(25,10),0,1,500)]
    m=Card(DAYS=200).run(stream(ev,ns(2028,2,25))); m.push(TICK(tick)); return m.ledger[0]["interest_sum"]
eq(k1(ns(2028,2,26)) - k1(ns(2028,2,26,1)), 500)
# 12 a step over two days: statement cut late, retro from cut_day
ev=[OPEN(ns(2027,12,31,23),0,500000,1,3650),DECIDE(J(10),0,0,1000),RECORD(J(10),0,0,1000),CLEAR(J(10),0,0,1000)]
m=Card(DAYS=200).run(stream(ev,ns(2028,2,1))); m.push(TICK(ns(2028,2,3))); s1=m.stmt[0][1]
eq(s1["cut_day"],day_of(2028,2,3)); eq(m.ledger[0]["interest_sum"],0)
m.run([TICK(ns(2028,2,d)) for d in range(4,30)]); eq(m.ledger[0]["grace"],2)
due=s1["due_day"]; eq(m.ledger[0]["interest_sum"], 1000*(due+1-s1["cut_day"]) + 2000*(day_of(2028,2,28)-due))
print("passed",n)
