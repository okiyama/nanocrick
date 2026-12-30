"""Compares standin_a and standin_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 standin_check.py compare [N [FIRST]]  N streams of standin_streams.py: the addressed slot after every data record, the
                                 table after every control record, egress and dead letters at the end; V1 to V30, VL1 to VL5 and
                                 VS1 to VS6 at every CHECKPOINT; VS4 and VS5 on well-formed streams; on both models a restart at
                                 every barrier, each life from the bytes of a table alone; STANDIN-009 (version 5 and version 6
                                 on the stream without advices and answer times) and STANDIN-010; advices lost, repeated and late
python3 standin_check.py misreadings [N]  wrong readings planted in standin_b.py: in how many of N streams each differs, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks; fails
                                 when one shows on no stream or breaks no example
python3 standin_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/stand-in-examples.md, and the
                                 number of values of each example against the one stated in standin_examples.py
python3 standin_check.py raised    raises every number of the examples' results by one, one at a time; each has to be noticed
python3 standin_check.py planted   images with one field another, and what a checker of one table reports (proof-design.md 9.8)
python3 standin_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import hashlib
import json
import os
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', 'mid-year-rule'), os.path.join(HERE, '..', 'approval-life')]
import check as life                                        # the comparison tools of version 4
import limit_check as five                                  # and of version 5
import standin_a
import standin_b
import standin_examples as ex
import standin_invariants as inv
import standin_streams as streams
from standin_a import u

NAMES = {**life.NAMES, **{k: k.lower() for k in ('STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT')}}
new_a = lambda d, mod=standin_a: mod.Model(**d)
new_b = lambda d, mod=standin_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table, played, d_ok, lives = life.table, five.played, five.d_ok, five.lives


def state(m):
    return table(m), b''.join(m.egress), b''.join(m.dlq)


def judged(d, recs, onto=None, regular=False):
    """Violated lines at every barrier. onto: the table and the egress of this model are judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    for r in recs:
        h.feed(r, m.push(r))
        if other:
            other.push(r)
        if r[22] == 0xFF:
            keep, eg = None, m.egress
            if other:
                t, keep = table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
                    m.slot(k).b[:] = t[64 * k:64 * k + 64]
                m.egress = other.egress
            bad.update(v.split()[0] for v in inv.check(m, old[-3:], h, regular))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


def plain(recs):
    """The stream without stand-in: every answer time is 0 and no advice stands in it."""
    return [streams.put(r, 80, bytes(4)) if streams.is_(r, 2, 3) and any(r[80:84]) and r[44] & 1 and standin_a.crc(r) == u(r, 40, 4)
            else r for r in recs if not streams.is_(r, 7)]


def blind(tab, A):
    """A table with AUTH.network_next left out."""
    t = bytearray(tab)
    for h in range(1, A + 1):
        t[64 * h + 36:64 * h + 38] = bytes(2)
    return bytes(t)


def hold_apart(d, base, recs, seen, name):
    """What an edit of advices may change: the hold is missing or later, so the issuer has more to lend.  Every answer that
    differs is the issuer's own, approved against declined for funds, on an account with an edited advice; no answer of the
    network differs and no dead letter does."""
    def told(stream):
        m, out = new_a(d), {}
        for r in stream:
            got = m.push(r)
            if streams.is_(r, 2):
                out.setdefault(u(r, 68, 4), got)
        return m, out
    (x, was), (y, now) = told(base), told(recs)
    where = lambda s: {(i, u(r, 68, 4)) for i, r in enumerate([r for r in s if r[22] == 0xFC or streams.is_(r, 7)]) if streams.is_(r, 7)}
    edited = {(k - x.P0) // x.N for _, k in where(base) ^ where(recs)}
    apart = [k for k in was if was[k] != now[k]]
    seen[f'edited: {name}, another answer of the issuer'] += len(apart)
    return x.dlq == y.dlq and all((k - x.P0) // x.N in edited and {was[k], now[k]} == {'code 1', 'code 2'} for k in apart)


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        regular = seed % 4 == 3
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, v) for v in judged(d, recs, regular=regular)]
        if d['R'] == 6:
            m = new_a(d)
            h = inv.History(m)
            for r in recs:
                h.feed(r, m.push(r))
            flags = {(m.slot(k).response == 6, m.slot(k).flags) for k in range(m.P0, m.slot_count)}
            if h.tidy and flags - {(False, 0), (True, 0), (True, 1)}:
                bad.append((seed, 'STANDIN-085'))           # a flag is never cleared, so the end shows every barrier
            seen['streams with every clearing in order (STANDIN-085)'] += h.tidy and any(streams.is_(r, 4) for r in recs)
            seen['of them with a NO_APPROVAL'] += h.tidy and (True, 1) in flags
        seen['records'] += len(recs)
        seen['barriers'] += len(d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        for z in range(a.A):
            for q in range(a.N):
                s = a.approval(z, q)
                seen[f'response {s.response}'] += s.response > 0
                seen[f'response 6 in state {s.state}, advised {s.legs >> 2 & 1}, flags {s.flags}'] += s.response == 6
        whole = {}
        for make in (new_a, new_b):                         # a restart at every barrier brings back both parties' books
            whole[make] = lives(make, d, recs, [(d['R'], None)])
            stops = d_ok(recs)
            if lives(make, d, recs, [(d['R'], e) for e in stops] + [(d['R'], None)]) != whole[make]:
                bad.append((seed, 'restart at every barrier'))
            seen['restarts'] += len(stops)
        for t in whole[new_a][0].values():
            g = lambda h, o, k: int.from_bytes(t[64 * h + o:64 * h + o + k], 'little')
            seen['barriers with a counter above 0'] += any(g(h, 38, 1) for h in range(1, a.A + 1))
            seen['barriers with an approval that waits for its advice'] += any(
                g(h, 49, 1) == 6 and g(h, 48, 1) == 0 and not g(h, 0, 1) & 4 for h in range(a.P0, a.slot_count))
        if d['R'] == 6:
            bare = plain(recs)
            six, old = (state(played(new_a, {**d, 'R': v}, bare)[0]) for v in (6, 5))
            seen['streams at versions 5 and 6'] += 1
            seen['of them equal but for network_next'] += (blind(six[0], a.A),) + six[1:] == old
            if (blind(six[0], a.A),) + six[1:] != old:
                bad.append((seed, 'STANDIN-009'))
            other = {k: v for k, v in zip(('STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT'), (7, 1, 0, 9))}
            if state(played(new_b, {**d, **other}, bare)[0]) != six:
                bad.append((seed, 'STANDIN-010'))           # no request is late: the values of stand-in change nothing
        if (seed + 1 - first) % 250 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    for seed in range(first // 4, (first + n) // 4):        # the edits of the advices: rules-design.md section 9
        d, base, edits = streams.edited(seed)
        was = state(played(new_a, d, base)[0])
        for name, recs in edits.items():
            seen['edited: ' + name] += 1
            if life.differ(new_a(d), new_b(d), recs) is not None:
                diffs.append((seed, name))
            bad += [(seed, name, v) for v in judged(d, recs)]
            now = state(played(new_a, d, recs)[0])
            if name == 'repeated' and now != was or not hold_apart(d, base, recs, seen, name):
                bad.append((seed, name, 'changes more than it may'))
            seen['edited: ' + name + ', another table at the end'] += now[0] != was[0]
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


# -- the worked examples: standin_examples.py --------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('standin_a', new_a), ('standin_b', new_b)):
        res = [(s.split('.')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:6])
        got = {n: c for n, c, _ in res}
        if got != ex.VALUES:
            ok = False
            print(name, 'other examples or numbers of values than stated:', sorted(set(got.items()) ^ set(ex.VALUES.items())))
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(got.values()), 'stated', sum(ex.VALUES.values()))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings: pairs of text of standin_b.py and text put in its place ------------------------------------------------
LATE = '> self.p.standin_timer_ms)'
YES_ = '        yes = n >= known and x <= p.standin_max_amount and x <= p.standin_day_sum - total and count < p.standin_day_count\n'
BUMP = '        if fresh:\n            self.s(h, 32, 7,'
COUNTED = '        self.refused(h, n)                                  # the issuer\'s own count goes on whatever it says\n'
GIVE = '            self.add(h, 32, 7, x + COUNT)\n'
RISE = '        self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))\n'
BEYOND = '        if place > 15:\n            return\n'
LOG = '        self.add(h, 16, 8, (YES if yes else NO) << 4 * place)\n'
EVERY = '            for a in range(self.p.a):\n'
RESET = '                self.s(self.auth(a), 32, 7, self.g(self.auth(a), 36, 2) * NEXT)\n'
BACK = '        super().settle(a, h, now, closes_day)\n        self.s(h, 49, 1, YES)\n'
BIT = '        self.s(h, 0, 1, self.g(h, 0, 1) | 4)\n'
SHOW = '        if legs & 4:\n            self.s(h, 49, 1, 1)\n        else:\n            self.s(h, 0, 1, legs & 2)\n'
W = [
    ('an answer at the last millisecond is late', (LATE, '>= self.p.standin_timer_ms)')),
    ('an answer one millisecond late is in time', (LATE, '> self.p.standin_timer_ms + 1)')),
    ('"never" is an answer', ('struct.unpack_from("<I", rec, 80)[0] ' + LATE, 'self.p.standin_timer_ms < struct.unpack_from("<I", rec, 80)[0] < 2**32 - 1)')),
    ('the wrong issuer is stood in for', ('if not (fresh and asked and', 'if not (fresh and')),
    ('the greatest amount is itself too much', ('x <= p.standin_max_amount and', 'x < p.standin_max_amount and')),
    ('the greatest sum is itself too much', ('x <= p.standin_day_sum - total', 'x < p.standin_day_sum - total')),
    ('the greatest number is one more', ('count < p.standin_day_count', 'count <= p.standin_day_count')),
    ('the sum is not compared', (' and x <= p.standin_day_sum - total', '')),
    ('a declined request uses the limits up', (YES_, YES_ + '        if not yes and count < 255 and total + x < NEXT:\n            self.add(h, 32, 7, x + COUNT)\n')),
    ('an overtaken request is approved', ('yes = n >= known and', 'yes =')),
    ('an overtaken request in time is declined by the network', ('return super().decide(rec, a, n, x, issuer)     # the issuer', 'return super().decide(rec, a, n, x if n >= known or not fresh else 10**12, issuer)     # the issuer')),
    ('network_next is the number itself', ('max(known, n + 1) * NEXT', 'max(known, n) * NEXT')),
    ('network_next rises only with late requests', (BUMP, '        if fresh and struct.unpack_from("<I", rec, 80)[0] > self.p.standin_timer_ms:\n            self.s(h, 32, 7,')),
    ('network_next rises only with routed requests', (BUMP, '        if fresh and issuer == 1 + a % self.p.issuers:\n            self.s(h, 32, 7,')),
    ('network_next is kept in 8 bits', ('max(known, n + 1) * NEXT', 'max(known, n + 1) % 256 * NEXT')),
    ('a repeat counts again', ('fresh = place > 15 or place >= 0 and not self.g(h, 16, 8) >> 4 * place & 15', 'fresh = True'), (BEYOND, '        if not 0 <= place < 16 or self.g(h, 16, 8) >> 4 * place & 15:\n            return\n'), ('yes = n >= known and', 'yes =')),
    ('the network looks at the credit', (YES_, YES_[:-1] + ' and x <= self.g(h, 8, 8, True) - self.g(h, 28, 4)\n')),
    ('the network looks at the status', (YES_, YES_[:-1] + ' and self.g(h, 0, 1) == 1\n')),
    ('the network knows the request limit', (COUNTED + '        p = self.p\n' + YES_, '        over, p = self.refused(h, n), self.p\n' + YES_[:-1] + ' and not over\n')),
    ('a late request is not counted for the request limit', (COUNTED, '')),
    ('only an approved late request is counted for the request limit', (COUNTED, ''), (GIVE, GIVE + '            self.refused(h, n)\n')),
    ('only a late request that is logged is counted for the request limit', (COUNTED, '        if place < 16:\n            self.refused(h, n)\n')),
    ('an approval by the network is a hold of the window', (LOG, LOG + '        if yes:\n            self.add(h, 28, 4, x)\n')),
    ('a stand-in approval has the code of the issuer\'s', (LOG, '        self.add(h, 16, 8, (1 if yes else NO) << 4 * place)\n')),
    ('a stand-in decline has the code of the funds', (LOG, '        self.add(h, 16, 8, (YES if yes else 2) << 4 * place)\n')),
    ('window_next stays for a late request', (RISE, '')),
    ('beyond the log the network counts nothing', (GIVE, '            self.add(h, 32, 7, (x + COUNT) * (place < 16))\n')),
    ('beyond the log an approval reaches egress', (BEYOND + LOG, '        if place < 16:\n' + '    ' + LOG)),
    ('a declined request reaches egress', ('        if yes:\n            out = bytearray(rec)\n', '        if True:\n            out = bytearray(rec)\n')),
    ('the counters end with every step', ('self.g(0, 20, 4) > closed', 'self.g(0, 8, 8) >= S')),
    ('the counters end only for open accounts', (RESET, '                if self.g(self.auth(a), 0, 1):\n    ' + RESET)),
    ('the sum ends with the day and the number does not', (RESET, '                self.s(self.auth(a), 32, 4, 0)\n')),
    ('network_next ends with the day', (RESET, '                self.s(self.auth(a), 32, 7, 0)\n')),
    ('the counters never end', (RESET, '                pass\n')),
    ('the advice alone makes the hold', (SHOW, SHOW.replace('1, 1)', '1, 1)\n            self.s(h, 0, 1, legs | 1)'))),
    ('an approval is confirmed without its advice', (SHOW, '        self.s(h, 49, 1, 1)\n')),
    ('an approval without its advice is declined at once', (SHOW, SHOW.replace('self.s(h, 0, 1, legs & 2)', 'self.s(h, 49, 1, 2)'))),
    ('the hold is dated by the request', (BACK, BACK + '        if self.g(h, 48, 1) == 1:\n            self.s(h, 60, 4, self.g(h, 8, 4))\n')),
    ('an approval without its advice ends with the term', (BACK, BACK + '        if closes_day and not self.g(h, 48, 1) and legs == 1 and now - self.g(h, 8, 4) >= self.p.hold_days * 86_400:\n            self.s(h, 48, 1, 4)\n')),
    ('a clearing brings the advice with it', (SHOW, '        legs |= 4 if legs & 2 else 0\n' + SHOW)),
    ('an advice after the clearing takes the mark back', (BIT, BIT + '        if self.g(h, 50, 1) & 1 and self.g(h, 49, 1) == YES:\n            self.s(h, 50, 1, 0)\n')),
    ('the hold is the advised amount', (BIT, BIT + '        if not self.g(h, 48, 1) and self.g(h, 0, 1) & 1:\n            self.s(h, 4, 4, val)\n')),
    ('an advice counts for an approval that was named before', (BIT, '        if self.g(h, 0, 1) & 1:\n    ' + BIT)),
    ('an advice sets the bit of the clearing', (BIT, '        self.s(h, 0, 1, self.g(h, 0, 1) | 6)\n')),
    ('the answer time of the record leg is refused', ('elif self.R >= 6 and cat in (2, 3):', 'elif self.R >= 6 and cat == 2:')),
    ('the payload behind the answer time is not read', ('rec = rec[:80] + rec[84:]', 'rec = rec[:80]')),
    ('version 5 knows the advice', ('self.advice = self.R >= 6 and cat == 7', 'self.advice = self.R >= 5 and cat == 7')),
    ('version 5 reads the answer time', ('elif self.R >= 6 and cat in (2, 3):', 'elif self.R >= 5 and cat in (2, 3):')),
    ('the reset ends the count of the request limit as well', (RESET, RESET + '                self.s(self.auth(a), 42, 2, 0)\n')),
    ('the reset stops at the first account', (EVERY + RESET, EVERY.replace('self.p.a', '1') + RESET)),
    ('the reset leaves out the last account', (EVERY + RESET, EVERY.replace('self.p.a', 'self.p.a - 1') + RESET)),
    ('the hold that a clearing releases is the amount of the clearing',
     (BACK, BACK + '        if legs & 7 == 7 and self.g(h, 48, 1) == 2:\n            self.add(self.ledger(a), 8, 8, self.g(h, 4, 4) - self.g(h, 16, 4))\n')),
    ('an advice writes an amount of clearing where none stands', (BIT, BIT + '        if not self.g(h, 16, 4):\n            self.s(h, 16, 4, val)\n')),
    ('a request that the network declines at a limit that is used up has the issuer\'s code',
     (COUNTED, COUNTED.replace('self.refused', 'over = self.refused')), (LOG, LOG.replace('else NO', 'else 5 if over else NO'))),
    ('a clearing without an advice waits when the step closes a day', (SHOW, SHOW.replace('else:\n', 'elif closes_day:\n            return\n        else:\n'))),
    ('a clearing may carry the answer time', ('elif self.R >= 6 and cat in (2, 3):', 'elif self.R >= 6 and cat in (2, 3, 4):')),
]


def plant(pairs):
    src = open(standin_b.__file__, encoding='utf-8').read()
    for old, new in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('planted6')
    mod.__file__ = standin_b.__file__
    sys.modules['planted6'] = mod
    exec(compile(src, 'planted6', 'exec'), mod.__dict__)
    return mod


def misreadings(n):
    cases = [streams.make(s) for s in range(n)]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed = 0
    for what, *pairs in W:
        make = lambda d, mod=plant(pairs): new_b(d, mod)

        def wrong(d, recs):                                 # a planted model that stops is a difference too
            try:
                return state(played(make, d, recs)[0])
            except (OverflowError, struct.error, AssertionError):
                return None
        hit = [c for c, r in zip(cases, right) if wrong(*c) != r]
        found = collections.Counter(v for c in hit[:20] if wrong(*c) for v in judged(*c, onto=make))
        shown = [s.split('.')[0] for s in ex.sections() if broken(s, make)]
        missed += not hit or not shown
        print(f"{len(hit):5} of {n}  {what}  (invariants, first {min(20, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, 'of', len(W), 'misreadings shown by a stream and by an example')
    return not missed


def broken(sec, make):
    try:
        return bool(ex.example(sec, make)[1])
    except (OverflowError, struct.error, AssertionError):
        return True


# -- images that a checker of the invariants is given (proof-design.md 9.8) --------------------------------------------
PLANTED = [  # example, the barrier's place, (slot, byte, size, planted), with the ingress, reported
    ('S41', (1, 36, 2, 3), False, 'VS1'),
    ('S41', (1, 38, 1, 1), False, 'VS2'),
    ('S41', (1, 32, 4, 40_001), False, 'VS2'),
    ('S41', (1, 32, 4, 39_999), True, 'VS6'),
    ('S41', (1, 38, 1, 3), True, 'VS6'),
    ('S41', (1, 39, 1, 1), False, 'INV-013'),
    ('S41', (7, 0, 1, 9), False, 'WIRE-110'),
]


def well_formed_images():
    """Planted values at the last barrier of the set `standin`: [(slots with (byte, size, value), what is known, reported)]."""
    import standin_world as w
    recs, d, _ = w.generate(w.standin)
    m = new_a(d)
    h = inv.History(m)
    for r in recs:
        h.feed(r, m.push(r))
        if r[22] == 0xFF:
            last = {k: bytes(s.b) for k, s in m.slots.items()}
    of = lambda test: next(k for k in range(m.P0, m.slot_count) if test(m.slot(k)))
    waits, issuer = of(lambda q: q.response == 6 and q.state == 0), of(lambda q: q.response == 1 and q.state == 2)
    return m, h, last, [
        ([(1, 32, 4, 1), (1, 38, 1, 1)], 'ingress', 'VS3'),
        ([(waits, 4, 4, m.MAX + 1)], 'all', 'VS4'),
        ([(issuer, 50, 1, 1)], 'all', 'STANDIN-085')]


def planted():
    bad = 0
    m, h, last, rows = well_formed_images()
    for k, b in last.items():
        assert bytes(m.slot(k).b) == b                      # nothing stands after the last CHECKPOINT but the END_OF_STREAM
    bad += bool(inv.check(m, (), h, True))
    for places, known, want in rows:
        for slot, off, size, v in places:
            m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, (), h if known == 'all' else None, known == 'all')})
        bad += got != [want]
        print('standin', *places, 'known:', known, 'reported', got, 'wanted', want)
        for slot, *_ in places:
            m.slot(slot).b[:] = last.get(slot, bytes(64))
    for name, (slot, off, size, v), ingress, want in PLANTED:
        d, recs = ex.stream(ex.named(name))
        m = new_a(d)
        h = inv.History(m)
        for r in recs:
            h.feed(r, m.push(r))
            if r[22] == 0xFF:
                break
        clean = inv.check(m, (), h)
        was = u(m.slot(slot).b, off, size)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, (), h if ingress else None)})
        bad += bool(clean) or got != [want]
        print(name, 'slot', slot, 'byte', off, 'right', was, 'planted', v, 'with' if ingress else 'without', 'the ingress, reported', got, 'wanted', want)
    return not bad


# -- vectors -------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: worked examples, then seeded ones."""
    for sec in ex.sections():
        if sec.split('.')[0] in ('S11', 'S22', 'S41', 'S42', 'S43', 'S53', 'S57', 'S59', 'S60', 'S62', 'S64', 'S65'):
            yield sec.split('.')[0], *ex.stream(sec)
    for seed in range(10**6):
        d, recs = streams.make(seed)
        yield f'seed {seed}', d, recs[:250]


def packed(name, d, recs, make):
    m = played(make, d, recs)[0]
    return five.pack((None, *state(m)), recs, d, name)


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        got = [packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
            'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. '
            'Synthetic data.')
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad, seen = [], collections.Counter()
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            if packed(v['name'], d, recs, make) != v:
                bad.append(v['name'])
        first = standin_a.Model(**d).P0
        codes = {int(s[98:100], 16) for k, s in v['slots'].items() if len(s) >= 100 and int(k) >= first}
        seen.update([f"version {d['R']}"] + ['with a response 6'] * (6 in codes) + ['with a response 7'] * (7 in codes)
                    + ['with an advice'] * any(streams.is_(r, 7) for r in recs))
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted, 'write': lambda: write(*(arg or [100])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
