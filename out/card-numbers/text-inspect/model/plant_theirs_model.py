"""Defects of my own in the author's model A: which of their nets notices (examples, vectors, a stream of theirs against B, my own streams)."""
import sys, types
K = '/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/tree/gym/card-year/third-model/card-numbers/'; sys.path[:0] = [K, '.']
import numbers_check as c, numbers_a, numbers_streams as st, json
import compare21 as mine
from gen21 import *
SRC = open(K + 'numbers_a.py').read()
P = [('issuer of a number read modulo 100', "int(s[2:7]) == issuer", "int(s[2:7]) % 100 == issuer % 100"), ('only the first unbound creation leaves an entry', "        place = (len(", "        if not binds and self.disk.count(b'') < 0: return\n        place = (len("),
 ('index counts data records only', "        self.index += 1\n", "        self.index += rec[22] == 1\n"), ('entries written at a CHECKPOINT with a good CRC only', "if rec[22] == 0xFF:  ", "if rec[22] == 0xFF and u(rec, 40, 4) == tokens.front.crc(rec) if hasattr(tokens, 'front') else rec[22] == 0xFF:  "),
 ('the list is asked with 32 bits of the number', "self.bound.get(u(r, 32, 8)), u(r, 68, 4)", "next((s for w, s in self.bound.items() if w & 0xFFFFFFFF == u(r, 32, 4)), None), u(r, 68, 4)"),
 ('request number compared with N + 1', "n >= self.N:", "n > self.N:"), ('account_slot is not looked at', "or u(r, 16, 4) or u(r, 64, 4) or", "or u(r, 16, 4) or"),
 ('an end binds', "u(r, 20, 2) == 1 or r[64] == ISSUE", "True"), ('a settled place is asked by class alone', "if (account, cls) in self.settled:", "if any(k == cls and s % 7 == account % 7 for s, k in self.settled):"),
 ('the record leg keeps the account slot', "domain = account if u(r, 20, 2) == 2 else app", "domain = account"), ('domain_id left when no account is found', "return seal(r[:16] + bytes(4) + r[20:]) if u(r, 16, 4) else r", "return r"),
 ('resolution goes on after the END', "if self.R < 21 or self.ended:", "if self.R < 21:"), ('an opening may bring class 1', "(OWN,), self.issuer(r)", "(OWN, 1), self.issuer(r)"), ('the opening binds one account further', "return u(r, 16, 4), self.cls(r)", "return u(r, 16, 4) % self.A + 1 if u(r, 20, 2) == 1 and self.A > 9 else u(r, 16, 4), self.cls(r)"),
 ('timestamp out of range settles', "not (self.application(r) if", "not (self.application(seal(r[:8] + struct.pack('<Q', self.OPEN_NS) + r[16:])) if")]
VEC = json.load(open(K + 'vectors.json'))['vectors']
streams_ = [st.make(s) for s in range(0, 9)]; own = []
for s in range(8):
    p, src, _ = make(300 + s); y = Year(p); marks = {}
    for i, b in enumerate(src):
        if y.push(b) == 'checkpoint': marks[i] = (y.file, bytes(y.m.table))
    own.append((p, src, marks, y))
for what, a, b in P:
    if SRC.count(a) != 1: print(what, '- pattern', SRC.count(a)); continue
    m = types.ModuleType('pa'); m.__file__ = K + 'numbers_a.py'; exec(compile(SRC.replace(a, b), 'pa', 'exec'), m.__dict__); mk = lambda d: m.Model(**d); net = {}
    def tries(f):
        try: return bool(f())
        except Exception as e: return True
    net['examples'] = sum(tries(lambda: c.ex.wrong(s, mk)) for s in c.ex.sections())
    net['vectors'] = sum(tries(lambda: c.packed(v['name'], v['params'], [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], mk) != v) for v in VEC[:24])
    net['their streams'] = sum(tries(lambda: d['R'] == 21 and c.run(mk, d, r) != c.run(c.new_b, d, r)) for d, r in streams_)
    net['my streams'] = sum(tries(lambda: mine.go(mk, *o)) for o in own); print(what, net, '' if any(net.values()) else 'NOTHING', flush=True)
