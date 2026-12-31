#!/usr/bin/env python3
"""Which worked examples each of the author's sixteen silent misreadings breaks."""
from cheap import *
for i in SILENT:
    what, *pairs = c.W[i]; mod = c.plant(pairs); print(i, what, '|', *[s.split('.')[0] for s in ex.sections() if c.broken(s, lambda d: c.new_b(d, mod))], flush=True)
print('done')
