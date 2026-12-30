"""Which of my planted errors of model A pass every invariant of the author's checker AND which examples show them (judged at every barrier, bookkeeping from the right model)."""
import re,sys,types,collections
src=open('/tmp/claude-1000/s/932045526554/scratchpad/v7insp.j1NE/tools/plant.py').read()
exec(src[:src.index('vs=json.load')])
cases=[c for c in pc.pool(120,7000)]
for what,*pairs in M:
    s=src_a=open(parts_a.__file__).read()
    for o,n in pairs: s=s.replace(o,n,1)
    mod=types.ModuleType('pa_'); mod.__file__=parts_a.__file__; exec(compile(s,'pa_','exec'),mod.__dict__)
    mk=lambda d,mod=mod: pc.new_a(d,mod)
    f=collections.Counter(); k=0
    for name,d,recs in cases:
        if pc.life.differ(mk(d),pc.new_b(d),recs) is None: continue
        k+=1
        try: b=pc.judged(d,recs,onto=mk)
        except Exception as e: b=['crash '+type(e).__name__]
        f.update(b)
        if k>=20: break
    print(f"{what}: {k} streams; {dict(f) or 'SILENT'}",flush=True)
