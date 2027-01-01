import sys; sys.path.insert(0,'.')
import numbers_check as c, numbers_examples as ex
secs={s.split('.')[0]:s for s in ex.sections()}
for what,*pairs in c.W:
    try:
        mod=c.planted_module(pairs)
        by=[n for n,s in secs.items() if ex.wrong(s,lambda d: c.new_b(d,mod))] if hasattr(ex,'wrong') else [n for n,s in secs.items() if ex.example(s,lambda d: c.new_b(d,mod))[1]]
    except Exception as z: by=['EXC',repr(z)[:200]]
    if not by or by[0]=='EXC': print(what,by)
