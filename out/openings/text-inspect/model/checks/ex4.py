import sys; from mine4 import *
for k in (0, 7, 8, 10, 11, 15, 16, 17, 18):
    mod = oc.plant(W[k][1:]); make = lambda d: oc.new_b(d, mod)
    print(W[k][0], '|', [s.split(':')[0] for s in ex.sections() if ex.example(s, make)[1]] or 'NO EXAMPLE', flush=True)
