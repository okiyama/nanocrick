import sys,collections
W='/tmp/claude-1000/s/932045526554/scratchpad/v7insp.j1NE'
sys.argv=['x','none','x']
src=open(W+'/model/second_look.py').read(); src=src[:src.rindex('{\'cases\'')]
sys.path[:0]=[W+'/model',W+'/fix/gym/card-year/third-model/approval-parts',W+'/fix/gym/card-year/third-model/mid-year-rule']
exec(src)
import parts_check as pc
for what in list(WRONG)[:2]:
    M=variant(*WRONG[what]); bad=collections.Counter(); k=diff=bars=0
    for name,d,recs in pc.pool(60,31000):
        if d.get('R')!=7: continue
        p=Params(*(d[x] for x in ('A','START_DAY','DAYS','N','I','RUN_TAG','LATE_FEE_FIRST','LATE_FEE_REPEAT','HOLD_DAYS')))
        m,g=M(7,p),cm.Model(7,p); ck=Checker(); k+=1; dif=False
        for r in recs:
            r=bytes(r)
            if m.apply(r)=='checkpoint': bad.update({x[0] for x in ck.check(m)}); bars+=1
            g.apply(r); dif|=m.table!=g.table
        diff+=dif
    print(what,k,'streams',bars,'barriers; differ from the right table in',diff,'; invariants',dict(bad) or 'none')
