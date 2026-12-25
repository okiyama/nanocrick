from model import M, DAY
start=21184*DAY
def T(d,h,mi=0): return start+(d-1)*DAY+h*3600+mi*60
def go(R,recs,show,hd=7,days=31,cyc=28):
    m=M(R,21184,days,4,hd); m.account_open(50000,cyc); ri=0; S=start; out=[]
    recs=sorted(recs,key=lambda r:r[0])
    while S<=start+days*DAY:
        m.tick(S)
        if S in show:
            a=m.ap[0]; out.append((show[S],dict(state=a.state,hold=a.hold,posted=a.posted,flags=a.flags,settled_s=a.settled,legs=a.legs,ca=a.ca,parts=hex(a.parts),rev=a.rev,pb=m.pb,ch=m.ch,cnt=m.cpc,otb=m.otb)))
        while ri<len(recs) and recs[ri][0]<S+3600:
            r=recs[ri]; ri+=1
            if r[1]=='DA': m.decide(r[2],r[3]); m.record(r[2],r[3],r[0])
            elif r[1]=='C': m.clearing(r[2],r[3],r[0],r[4],r[5])
            elif r[1]=='V': m.reversal(r[2],r[3],r[0])
        S+=3600
    for o in out: print('  ',o)
print('E1 R5: part 12,000 (more 1) posted, then REVERSAL total 10,000 while open, then REVERSAL total 25,000')
go(5,[(T(1,9,30),'DA',0,30000),(T(2,12,30),'C',0,12000,0,1),(T(3,12,30),'V',0,10000),(T(4,12,30),'V',0,25000)],{T(2,13):'2 Jan 13:00',T(3,13):'3 Jan 13:00',T(4,13):'4 Jan 13:00'})
print('E2 R5: clearing 35,000 (part 0, final) in the first window after the expiry')
go(5,[(T(1,9,30),'DA',0,30000),(T(9,0,30),'C',0,35000,0,0)],{T(9,0):'9 Jan 00:00',T(9,1):'9 Jan 01:00'})
print('E3 R5: declined request (60,000), part 0 more 1 5,000, then part 1 more 0 5,000')
go(5,[(T(1,9,30),'DA',0,60000),(T(2,12,30),'C',0,5000,0,1),(T(3,12,30),'C',0,5000,1,0)],{T(2,13):'2 Jan 13:00',T(3,13):'3 Jan 13:00'})
print('E4 R4: hold confirmed 24 Jan 10:00, the TICK at END_NS (1 Feb 00:00) is the one that expires it')
go(4,[(T(24,9,30),'DA',0,30000)],{T(31,0):'31 Jan 00:00',T(32,0):'1 Feb 00:00 = END_NS'})
print('E5 R5: same clearing (part 0 final 30,000) on both sides of the expiry, and a third time')
go(5,[(T(1,9,30),'DA',0,30000),(T(8,23,30),'C',0,30000,0,0),(T(9,0,30),'C',0,30000,0,0),(T(9,5,30),'C',0,30000,0,0)],{T(9,0):'9 Jan 00:00',T(9,6):'9 Jan 06:00'})
