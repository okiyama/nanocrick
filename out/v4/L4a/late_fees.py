#!/usr/bin/env python3
"""late_fees.py DIR... : the late fees of a finished run, one line for each, read from export.bin by the byte offsets of rules-design.md §4."""
import struct,sys
for d in sys.argv[1:]:
    m=dict(l.split(' = ',1) for l in open(d+'/ingress.manifest').read().splitlines())
    A,C=int(m['accounts']),int(m['statements_per_account']); b=open(d+'/export.bin','rb').read()[4096:]
    slot=lambda i:b[64*i:64*i+64]; fee=lambda s,at:struct.unpack('<H',s[at:at+2])[0]
    rows=[(f'statement account {a} cycle {c}',fee(slot(1+2*A+a*C+c),42)) for a in range(A) for c in range(C) if slot(1+2*A+a*C+c)[40]==1]
    rows+=[(f'ledger account {a}, not on a statement',fee(slot(1+A+a),58)) for a in range(A)]
    fees=[r for r in rows if r[1]]
    print(d.rsplit('/',1)[-1]); [print('  ',*r) for r in fees]; print('  late fees',len(fees),'cents',sum(r[1] for r in fees))
