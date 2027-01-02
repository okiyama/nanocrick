#!/usr/bin/env python3
"""summary.py LOG... : for each log of run-plants.sh, the result, and for each failed test the first lines of its panic."""
import re, sys
for f in sys.argv[1:]:
    t = open(f, errors='replace').read()
    name = re.search(r'plant-(.*)\.log', f).group(1)
    res = re.search(r'^test result: (\S+) (\d+) passed; (\d+) failed.*finished in (\S+)', t, re.M)
    print(f"## {name}: {res.group(0)[13:] if res else 'NO RESULT'}")
    for m in re.finditer(r'^---- (\S+) stdout ----\n(.*?)(?=^---- |\nfailures:\n)', t, re.M | re.S):
        body = m.group(2)
        p = re.search(r"panicked at ([^\n]*):\n(.*)", body, re.S)
        msg = (p.group(2) if p else body).strip().replace('\n', ' ⏎ ')
        print(f"   {m.group(1)} @ {p.group(1).split('/')[-1] if p else '?'}: {msg[:int(sys.argv[0] and 420)]}")
