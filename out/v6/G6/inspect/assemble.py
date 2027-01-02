#!/usr/bin/env python3
"""assemble.py CLONE: writes ../INSPECT.md from page-head.md, the two generated tables (gen_tables.py), page-plants.md and
page-tail.md, with the tokens of tokens.tsv (name TAB text) filled in."""
import os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__))
read = lambda n: open(os.path.join(here, n)).read()
tables = subprocess.run([sys.executable, os.path.join(here, 'gen_tables.py'), sys.argv[1]], capture_output=True, text=True, check=True).stdout
lines, plants = tables.split('\n@@PLANTS@@\n')
page = read('page-head.md') + lines + '\n' + read('page-plants.md') + plants + read('page-tail.md')
for l in read('tokens.tsv').splitlines():
    k, v = l.split('\t', 1); page = page.replace('@@' + k + '@@', v.replace('\\n', '\n'))
left = sorted(set(w for w in page.split() if w.startswith('@@')))
open(os.path.join(here, '..', 'INSPECT.md'), 'w').write(page)
print(len(page.splitlines()), 'lines; tokens left:', left)
