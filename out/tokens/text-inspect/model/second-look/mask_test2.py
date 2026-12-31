#!/usr/bin/env python3
"""The single steps of proof-design.md 18.3 as worded at 91d6a398: which records over which contents show an operator that does not ask for the kind of
its slot, when that operator gets the record alone.  The issuer decides by the notes of the operators before it (OPS-131), so the purchase is tried with
the notes that they leave and with the notes at 0."""
from mask_test import *
buy = lambda ans=0: leg(p, auth_decide, 0, 0, D, 100, 'online confirmed', 3, ans=ans)
R = {f'{w} of class {c}': credential(p, 0, c, k, T, *((4, 3, 0, 10000) if c == 3 else (1, 3)) if k == 1 else ()) for c in (1, 2, 3) for w, k in (('issue', 1), ('end', 2))}
R['purchase in time'] = buy(); R['purchase late'] = buy(2 ** 32 - 1)
o = bytearray(64); o[0] = 1; o[1] = 15; o[8:16] = struct.pack('<q', 10 ** 6); o[24:28] = struct.pack('<I', 10 ** 6); n = bytes(o)
o[48:] = struct.pack('<4I', 1 | 8 | 3 << 5, 1 | 8 | 3 << 5, 10000, 4 | 8 | 3 << 5); w = bytes(o)
C = {'full': bytes(range(1, 65)), 'open with numbers': w, 'open without numbers': n}
for name, r in R.items():
    row = []
    for how, s in C.items():
        got = ['network' * (network(s, r)[48:56] != s[48:56]), 'issuer' * (issuer(s, r)[56:] != s[56:])]; row.append(f"{how}: {' '.join(filter(None, got)) or '-'}")
    print(f'{name:18}', '; '.join(row))
print('purchase with op_scratch[1] = 0: the issuer logs 4 (OPS-131) and leaves 56..64 alone, so nothing shows over any content')
