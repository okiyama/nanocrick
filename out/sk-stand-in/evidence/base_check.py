"""The model against numbers already fixed by rules-specs.md (versions 1 to 3) and WIRE-098..100, 135, 136."""
from model import *
p=struct.pack('<IIIHH',42,13504,77,5411,2); r=rec(2,42,12345,1830331800*SEC,1008,p)
assert crc(r)==0x981BC068; e=bytearray(r); e[22]=2; assert crc(bytes(e))==0x09C70499
assert crc(rec(5,3,10000,1832351400*SEC,9,struct.pack('<IH',1,0)))==0x97B2CDEF
def F(R,amt,days,first=3000,rep=4100,limit=1000000):
    m=Model(N=4,DAYS=days,R=R,LATE_FEE_FIRST=first,LATE_FEE_REPEAT=rep); m.push(rec(1,1,limit,m.START-3600*SEC,0,b'\1')); s=m.ap(0,0); y=struct.pack('<IIIHH',1,s,1,1,1)
    for h in range(days*24+1):
        m.push(rec(0,0,0,m.START+h*3600*SEC,h+1,status=0xFC))
        if h==9:
            t=m.START+34200*SEC; m.push(rec(2,1,amt,t,0,y)); m.push(rec(3,s,amt,t,0,y))
        if h==15: m.push(rec(4,s,amt,m.START+54900*SEC,0,y))
        yield h,m
for h,m in F(3,600000,91):
    if h==24*24: assert (m.g(3,'past_due'),m.g(3,'cycle_late_fee'),m.g(3,'posted_balance'),m.g(1,'open_to_buy'))==(1,3000,603000,397000)
    if h==55*24: assert (m.g(3,'cycle_late_fee'),m.g(3,'posted_balance'),m.g(1,'open_to_buy'))==(4100,607100,392900)
for h,m in F(3,30000,60):
    if h==24*24: assert (m.g(3,'cycle_late_fee'),m.g(3,'posted_balance'))==(2500,32500)
    if h==55*24: assert (m.g(3,'cycle_late_fee'),m.g(3,'posted_balance'),m.g(1,'open_to_buy'))==(2825,35325,964675)
for h,m in F(1,30000,31,limit=50000):
    if h==16: assert (m.g(m.ap(0,0),'settled_s'),m.g(3,'posted_balance'),m.g(1,'open_to_buy'))==(144000,30000,20000)
    if h==24: assert (m.g(5,'due_day'),m.g(5,'new_balance'),m.g(5,'minimum_due'))==(21207,30000,0)
print("base_check: all pass")
