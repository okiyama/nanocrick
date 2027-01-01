import sys; sys.path.insert(0,'.')
import disputes_check as C
ex=C.ex
for n in (95,96):
    s=ex.named(n)
    print(n,ex.example(s,C.new_a), ex.example(s,C.new_b)[1])
    d,r,_=ex.records(s); print('now',C.judged(d,r),C.judged(d,r,C.new_b))
src=open('disputes_invariants.py').read().replace('need(gone or want','need(want'); g={'__file__':C.inv.__file__,'__name__':'old'}
exec(compile(src,'old','exec'),g)
for k in('check','snap','finding'): setattr(C.inv,k,g[k])
for n in (95,96):
    d,r,_=ex.records(ex.named(n)); print('before',C.judged(d,r),C.judged(d,r,C.new_b))
