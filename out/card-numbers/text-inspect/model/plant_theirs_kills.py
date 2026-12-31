import sys, types
K = '/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/tree/gym/card-year/third-model/card-numbers/'; sys.path[:0] = [K]
SRC = open(K + 'numbers_kills.py').read()
P = {
 '1 record index starts at 0 in every life': [("binds, self.at)", "binds, self.at - self.base)"), ("res.at = image['offset']", "res.at = res.base = image['offset']"), ("self.at, self.held,", "self.base = 0; self.at, self.held,")],
 '2 sync before the write': [("            f.write_at(off, b)\n            self.fresh = b''", "            f.sync()\n            f.write_at(off, b)\n            self.fresh = b''"), ("                f.sync()\n                yield 'entries synced'", "                yield 'entries synced'")],
 '3 places without a number forgotten at a restart': [("if self.defect != 'places':", "if self.defect != 'places' and binds:")],
 '4 cut to the length of the older image': [("yield from res.restore(image['length'] if image else 0)", "yield from res.restore(min(i['length'] for i in disk.images if i) if image else 0)")],
 '5 the cut is not synced': [("            yield 'cut'\n            f.sync()\n", "            yield 'cut'\n")],
 '6 place in the checksum counts from the restart': [("entry(m.RUN_TAG, self.count, v,", "entry(m.RUN_TAG, self.count - self.first, v,"), ("        self.count = length // ENTRY\n", "        self.count = self.first = length // ENTRY\n"), ("self.at, self.held,", "self.first = 0; self.at, self.held,")],
 '7 creations of a batch count for the whole batch': [("        while self.held and len(out) < size:\n", "        for q in self.held:\n            g = None if isinstance(q, tuple) else self.m.settles(q)\n            if g and g[3] and g[:2] not in self.settled: self.bound.setdefault(g[2], g[0])\n        while self.held and len(out) < size:\n")],
 '8 the entries behind an END count': [("            if m.ended:\n                return m\n", "")],
 '9 a file that is too short is taken as it is': [("        if len(f.now) < length:\n            raise Damaged('short')\n", "")],
 '10 a short file and no sync': [("        if len(f.now) < length:\n            raise Damaged('short')\n", ""), ("                f.sync()\n                yield 'entries synced'", "                yield 'entries synced'")],
 '11 two writes, the last entry by itself and first': [("            f.write_at(off, b[:17])\n            yield 'half an entry'\n            f.write_at(off, b)\n", "            f.write_at(off + len(b) - 32, b[-32:])\n            yield 'half an entry'\n            f.write_at(off, b)\n")],
 '12 checksums are not checked': [],
 '13 the held records are lost when a CHECKPOINT ends the pull': [("                    yield from self.write()\n                break\n", "                    yield from self.write()\n                self.at += len(self.held); self.held = []\n                break\n")],
 '14 a request that names its account is resolved': [("        r = A.Model.resolve(m, r)\n", "        r = A.Model.resolve(m, A.seal(r[:16] + bytes(4) + r[20:]) if r[22] == 1 and u(r, 20, 2) in (2, 3) and not m.host(r) and r[44] & 1 else r)\n")],
}
for what, pairs in P.items():
    s = SRC; ok = True
    for a, b in pairs:
        if s.count(a) != 1: ok = False; print(what, 'PATTERN', s.count(a), repr(a[:50]))
        s = s.replace(a, b)
    if not ok or not pairs: print(what, '- not in their model at all' if not pairs else 'skipped'); continue
    m = types.ModuleType('planted'); m.__file__ = K + 'numbers_kills.py'; exec(compile(s, 'planted', 'exec'), m.__dict__)
    try: runs, wrong = m.attack([m.aimed(), m.opened_late()], 'mine'); print(what, '-', sum(wrong.values()), 'of', runs, 'wrong', dict(wrong) if wrong else 'NOTHING SHOWS IT', flush=True)
    except Exception as e: print(what, 'stops:', type(e).__name__, e, flush=True)
