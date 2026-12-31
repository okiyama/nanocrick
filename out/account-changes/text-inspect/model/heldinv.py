# Does a two-table invariant catch the two misreadings that pass everything?  held_before of a change newly applied between two images with windows_settled one apart, the later clean, equals confirmed_holds.
import sys, collections, random
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'
sys.dont_write_bytecode=True
sys.path.insert(0,T+'/author/gym/card-year/third-model/account-changes')
import changes_check as cc
from changes_a import u
def judge(d, recs, make):
    m=make(d); a=cc.new_a(d); prev=None; bad=0; applied=0; seen=0
    clean=True
    for r in recs:
        w0=None
        m.push(r); a.push(r)
        if r[22]==0xFF:
            t=cc.table(m)
            if prev is not None:
                step=u(t,16,4)-u(prev,16,4)
                for h in range(a.G0,a.slot_count):
                    if t[64*h+48]==1 and prev[64*h+48]!=1 and t[64*h+1]==1:
                        applied+=1
                        if step==1 and a.clean:
                            seen+=1
                            acc=(h-a.G0)//a.Q; led=1+a.A+acc
                            bad+= t[64*h+40:64*h+48]!=t[64*led+8:64*led+16]
            prev=t
    return bad,seen,applied
import changes_examples as ex
for name in ('right','the holds stored are those before the step','the holds are stored for a cut only'):
    mod=None if name=='right' else cc.plant(next(w[1:] for w in cc.W if w[0]==name))
    mk=cc.new_b if mod is None else (lambda d,mod=mod: cc.new_b(d,mod))
    tot=collections.Counter(); hit=[]
    for s in ex.sections():
        q=ex.records(s)
        if q is None: continue
        d,evs,_=q
        if d['R']<24: continue
        b,n,p=judge(d,[e[0] for e in evs],mk); tot.update(faults=b,judged=n,applied=p); hit+= [s.split(':')[0]] if b else []
    print(name,'| examples',dict(tot),hit)
    tot=collections.Counter()
    for nm,d,recs in cc.pool(60,7000):
        if d['R']<24: continue
        b,n,p=judge(d,recs,mk); tot.update(faults=b,judged=n,applied=p,streams=1,streams_hit=b>0)
    print(name,'| streams ',dict(tot),flush=True)
