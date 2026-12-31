#!/usr/bin/env python3
"""Can the test of PROOF-1462 see an operator that forgot OPS-136?  Two operators without the slot-kind guard (they write AUTH fields into whatever slot
they are handed, as `decide` of src/ops/issuer.rs does today) get the records of the line over a non-AUTH slot with no zero byte."""
import random, struct, collections
from cardrules import *
from cardrules.records import *
from cardrules import cred
from cardrules.model import Slot
from random_v12 import credential, front, U
from stated_v12 import leg, Params, v6
p = Params(**v6.BASE); T = v6.when('31 Dec 23:10'); D = v6.when('1 Jan 10:00')
def fresh(slot64):
    m = Model(12, p); m.table[64:128] = slot64; return m              # the operator sees these 64 bytes under the name AUTH slot 1
def issuer(slot64, r, guard=False):
    """What card.issuer leaves of the slot: bytes 0..32 and 56..64 as the rules for AUTH give them, no look at which slot it is."""
    m = fresh(slot64)
    if U(r, 20, 2) == 12:
        if cred.class_of(U(r, 32, 8), 0, p.I) == 3: m._credential(0, r)
    else:
        try: m._decide12(0, U(r, 68, 4) - p.approval(0, 0), U(r, 24, 8), U(r, 78, 2), r, U(r, 80, 4), False)
        except Exception: pass
    a = bytes(m.table[64:128]); return a[:32] + slot64[32:56] + a[56:]
def network(slot64, r):
    m = fresh(slot64)
    if U(r, 20, 2) == 12 and cred.class_of(U(r, 32, 8), 0, p.I) < 3: m._credential(0, r)
    a = bytes(m.table[64:128]); return slot64[:48] + a[48:56] + slot64[56:]
recs = {'issue of token 1': credential(p, 0, 1, 1, T, 1, 3), 'issue of token 2': credential(p, 0, 2, 1, T, 3, 3), 'issue of a virtual card': credential(p, 0, 3, 1, T, 4, 3, 0, 10000),
        'end of token 1': credential(p, 0, 1, 2, T), 'end of a virtual card': credential(p, 0, 3, 2, T),
        'a purchase of 100 by a virtual card (AUTH_DECIDE)': leg(p, auth_decide, 0, 0, D, 100, 'online', 3)}
z = random.Random(12)
def rnd(): return bytes(z.randrange(1, 256) for _ in range(64))
pats = {'one byte value, 255 of them': [bytes([v]) * 64 for v in range(1, 256)], '20,000 random without a zero byte': [rnd() for _ in range(20000)]}
if __name__ == '__main__':
    print('N =', p.N)
    for t, l in pats.items():
        print(t)
        for k, r in recs.items():
            op = network if 'token' in k else issuer; f = [s for s in l if op(s, r) != s]; g = [s for s in l if op(s, r)[48:] != s[48:]]
            print(f'  {k:52} missing guard seen in {len(f):6} of {len(l)}; bytes 48..64 changed in {len(g)}')
    s = bytearray(64); s[0] = 1; s[8:16] = struct.pack('<q', 10 ** 6); s[56:60] = struct.pack('<I', 10000); s[60:64] = struct.pack('<I', 4 | 8 | 3 << 5); s = bytes(s)
    print('the same purchase over a slot whose bytes look like an open account with a good card: seen', issuer(s, recs['a purchase of 100 by a virtual card (AUTH_DECIDE)'])[48:] != s[48:])
