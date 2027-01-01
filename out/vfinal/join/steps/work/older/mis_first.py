import sys; sys.path.insert(0,'.')
import parts_check as c, parts_examples as ex
secs=ex.alone(); none=[]; n=0
for w in c.W[int(sys.argv[1]):]:
    mod=c.plant(w[1:]); hit=None
    for s in secs:
        try: bad=ex.example(s, lambda d: c.new_b(d, mod))[1]
        except Exception as e: bad=[repr(e)]
        if bad: hit=s.split(':')[0]; break
    n+=1; print(hit, w[0], flush=True)
    if not hit: none.append(w[0])
print(n,'tried; without an example:',none)
