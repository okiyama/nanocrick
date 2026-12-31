import sys; sys.dont_write_bytecode=True; sys.argv=[sys.argv[0],*sys.argv[1:]]
import exact as X, disputes_check as C
N=int(sys.argv[1])
A=X.A; A.Model.open=X.old_open; A.takes_over=X.old_take; A.extent=X.old_extent
for calm in (True, False):
    bad=[]
    for s in range(N):
        par,recs=X.drawn(s,calm); recs=recs+[A.END()]
        import collections
        try: v=C.judged(par,recs)
        except Exception as e: v=[repr(e)]
        d=C.life.differ(C.new_a(par),C.new_b(par),recs)
        if v or d is not None: bad.append((s,v if not isinstance(v,collections.Counter) else dict(v),d))
    print(calm,N,len(bad),bad[:6])
