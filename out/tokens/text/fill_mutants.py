"""Puts the rows of `tokens_check.py mutants` (argument 1) into parts/proof18.md section 18.6."""
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__)); p = os.path.join(here, 'parts/proof18.md')
rows = [l for l in open(sys.argv[1]).read().splitlines() if l.startswith('| ')]
s = open(p).read()
s = s.replace('@MUTANTS@', '\n'.join(rows)) if '@MUTANTS@' in s else sys.exit('no placeholder')
open(p, 'w').write(s); print(len(rows), sum('misses' in r for r in rows))
