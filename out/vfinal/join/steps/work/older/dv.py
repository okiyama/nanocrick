import sys; sys.path.insert(0,'.')
import disputes_check as C, disputes_a as A
D=A.DAY_NS
def go(which, more=()):
    d=dict(C.ex.BASE); d.update(R=11,DAYS=5)
    if 'F' in d or more: pass
    m=C.new_a(d); S=m.START_NS; h12=D//2
    op=lambda t:A.OPENRATE(1,99_999_999,1,0,t); T=lambda n:A.TICK(S+n*D); K=lambda n,t:A.CHECKPOINT(n,t)
    day=m.START_DAY
    if which=='7': r=[T(1),K(1,S+D),A.CLAIMED(1,m.Q0,m.P0,1000,day,S+D+h12,3,0,0),T(2),op(S+2*D+5),K(2,S+2*D+6)]
    if which=='7late': r=[T(1),K(1,S+D),op(S+D+5),A.CLAIMED(1,m.Q0,m.P0,1000,day,S+D+h12,3,0,0),T(2),K(2,S+2*D+6)]
    if which=='8': r=[op(S),A.DECIDE(1,m.P0,3000,S+h12,issuer=1),A.RECORD(1,m.P0,3000,S+h12,issuer=1),A.PART(1,m.P0,1000,S+h12,0,1),T(1),K(1,S+D),
        A.CLAIMED(1,m.Q0,m.P0,2000,day+1,S+D+h12,3,1,1),T(2),A.PART(1,m.P0,2000,S+2*D+5,1,0),K(2,S+2*D+6)]
    for name,onto in (('a',None),('b',C.new_b)):
        g=C.new_a(d); 
        if onto: g=C.new_b(d)
        did=[g.push(x) for x in r]
        t=C.table(g); q=t[64*m.Q0:64*m.Q0+64]
        print(which,name,did,'state',q[48],'judged',C.judged(d,r,onto))
for w in ('7','8','7late'): go(w)
