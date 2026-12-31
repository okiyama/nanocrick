"""Compares complete_a and complete_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 complete_check.py compare [N [FIRST]]  N streams of complete_streams.py: the addressed slot after every data record, the
                                 table after every control record, egress and dead letters at the end; the invariants at every
                                 CHECKPOINT; on both models a restart at every barrier, each life from the bytes of a table alone;
                                 STANDIN-100 (versions 6 and 17 on the stream without late requests, late answers and reports) and
                                 STANDIN-101; late answers and reports lost, repeated and moved behind the step.  From FIRST
                                 1000000 on the streams are those that aim at rare situations
python3 complete_check.py change [N]   a run of version 6 that goes on as version 17 at each midnight barrier
python3 complete_check.py misreadings [N [PART OF [ENOUGH]]]  wrong readings planted in complete_b.py: each is played on N streams
                                 and N/2 aimed ones until ENOUGH (10) differ; which invariants reject the wrong tables of these, and which worked
                                 examples it breaks; fails when one shows on no stream or breaks no example. PART OF: a share
python3 complete_check.py examples  both models against stand-in-complete-examples.md, the examples of version 6 at version 17
                                 with it, and the numbers of values against those stated in complete_examples.py
python3 complete_check.py raised    raises every number of the examples' results by one, one at a time; each has to be noticed
python3 complete_check.py planted   images with one field another, and what a checker of one table reports
python3 complete_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', 'stand-in')]
import standin_check as six
import complete_a
import complete_b
import complete_examples as ex
import complete_invariants as inv
import complete_streams as streams
from complete_a import V, u
from standin_check import d_ok, life, lives, played, state

NAMES = {**six.NAMES, **{k: k.lower() for k in complete_a.NEW}}
new_a = lambda d, mod=complete_a: mod.Model(**d)
new_b = lambda d, mod=complete_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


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
                t, keep = life.table(other), {k: bytes(s.b) for k, s in m.slots.items()}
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


def bare(d, recs):
    """The stream of STANDIN-100: no request that its issuer answers late, no late answer, no report."""
    return [streams.put(r, 80, bytes(4)) if streams.is_(r, 2) and u(r, 80, 4) > d['STANDIN_TIMER_MS'] and not any(r[84:]) and r[44] & 1
            and complete_a.crc(r) == u(r, 40, 4) else r for r in recs if not streams.is_(r, 7, V)]


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        regular = streams.regular(seed)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, v) for v in judged(d, recs, regular=regular)]
        seen['records'] += len(recs)
        seen['barriers'] += len(d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] == V:
            m = new_a(d)
            for r in recs:
                was = m.slot(0).standin_breaks, [m.block(m.auth(z)) for z in range(m.A)]
                got = m.push(r)
                if streams.is_(r, V):
                    seen['late answer: ' + (got if not got.startswith('dead') else 'dead letter')] += 1
                if got == 'another amount':
                    seen['a report of another amount'] += 1
                if got == 'tick':
                    for z, k in enumerate(was[1]):
                        now = m.block(m.auth(z))
                        seen[f'a block ends on day {complete_a.day_of(k)}' + ', answered' * (k > 4)] += bool(k and not now)
                    seen['breaks'] += m.slot(0).standin_breaks - was[0]
            for z in range(a.A):
                for q in range(a.N):
                    s = a.approval(z, q)
                    if s.response in (6, 7, 12):
                        seen[f'response {s.response} in state {s.state}, reported {s.legs >> 2 & 1}, flags {s.flags}'] += 1
            plain = bare(d, recs)
            old, new = (state(played(new_a, {**d, 'R': v}, plain)[0]) for v in (6, V))
            seen['streams at versions 6 and 17'] += 1
            if old != new:
                bad.append((seed, 'STANDIN-100'))
            other = {k: v for k, v in zip((*complete_a.SUMS, *complete_a.COUNTS), (0, 1, 2, 3, 0, 1, 2, 3))}
            if state(played(new_b, {**d, **other}, plain)[0]) != new:
                bad.append((seed, 'STANDIN-101'))
        whole = {}
        for make in (new_a, new_b):                         # a restart at every barrier brings back both parties' books
            whole[make] = lives(make, d, recs, [(d['R'], None)])
            stops = d_ok(recs)
            if lives(make, d, recs, [(d['R'], e) for e in stops] + [(d['R'], None)]) != whole[make]:
                bad.append((seed, 'restart at every barrier'))
            seen['restarts'] += len(stops)
        for t in whole[new_a][0].values():
            seen['barriers with a block open'] += d['R'] == V and any(t[64 * h + 38] for h in range(1, a.A + 1))
            seen['barriers with a late yes in the log'] += any(12 in (x & 15, x >> 4) for h in range(1, a.A + 1) for x in t[64 * h + 16:64 * h + 24])
        if (seed + 1 - first) % 100 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    for seed in range(first // 4, (first + n) // 4):
        d, base, edits = streams.edited(seed)
        was = state(played(new_a, d, base)[0])
        for name, recs in edits.items():
            seen['edited: ' + name] += 1
            if life.differ(new_a(d), new_b(d), recs) is not None:
                diffs.append((seed, name))
            bad += [(seed, name, v) for v in judged(d, recs)]
            now = state(played(new_a, d, recs)[0])
            if name.endswith('repeated') and now != was or now[2] != was[2]:
                bad.append((seed, name, 'changes more than it may'))
            if name == 'answers behind the step' and now != state(played(new_a, d, edits['answers lost'])[0]):
                bad.append((seed, name, 'STANDIN-134'))
            seen['edited: ' + name + ', another table at the end'] += now[0] != was[0]
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


def change(n):
    """Version 6 until a midnight barrier, version 17 from it on: no table of version 6 there holds a count or a sum, but at the
    barrier of START_NS, whose step closes no day."""
    bad, seen = [], collections.Counter()
    for seed in range(n):
        d, recs = streams.make(4 * seed + 3)
        start = new_a(d).START_NS
        first = [i for i in d_ok(recs) if u(recs[i], 8, 8) <= start]
        for stop in first:
            m = played(new_a, {**d, 'R': 6}, recs[:stop + 1])[0]
            seen['barriers of START_NS with a count of version 6'] += any(m.auth(a).standin_count for a in range(m.A))
        stops = [i for i in d_ok(recs) if i not in first][:-1]
        for stop in stops[::max(1, len(stops) // 4)]:
            got = []
            for make in (new_a, new_b):
                got.append(lives(make, d, recs, [(6, stop), (V, None)]))
            seen['changes'] += 1
            tables = got[0][0]
            t = tables[stop]
            if got[0] != got[1] or any(any(t[64 * h + 32:64 * h + 36]) or t[64 * h + 38] for h in range(1, d['A'] + 1)):
                bad.append((seed, stop, 'models or counters'))
            old, m = new_a({**d, 'R': 6}), new_a(d)
            for r in recs[:stop + 1]:
                old.push(r)
            m.load(old.table(), u(recs[stop], 0, 8))
            m.egress = list(old.egress)
            since = {a: m.auth(a).window_base for a in range(m.A)}
            h = inv.History(m, since)
            h.count = h.sent = len(m.egress)
            h.seen, h.days = {a: v for a, v in since.items()}, m.slot(0).days_closed
            for r in recs[:stop + 1]:                       # the issuer's and the network's records of before
                app = u(r, 68, 4)
                if streams.is_(r, 3): h.recorded.setdefault(app, u(r, 24, 8))
            for r in recs[stop + 1:]:
                h.feed(r, m.push(r))
                if r[22] == 0xFF:
                    keep = inv.view(m)
                    inv.restore(m, keep)
                    for v in inv.check(m, (), h):
                        if v.split()[0] in ('VS1', *('VS%d' % k for k in range(7, 16))):
                            bad.append((seed, stop, v))
            marked = [(a, q) for a in range(m.A) for q in range(m.N) if m.approval(a, q).flags & 32]
            seen['marks after a change'] += len(marked)
            seen['approvals of version 6 that no report names, not marked'] += sum(
                m.approval(a, q).response == 6 and not m.approval(a, q).legs & 4 for a in since for q in range(since[a]))
            if any(q < since[a] for a, q in marked):
                bad.append((seed, stop, 'an approval of version 6 is marked'))
    print(n, 'streams;', len(bad), 'violations', bad[:6], dict(seen))
    return not bad


def examples():
    ok = True
    for name, make in (('complete_a', new_a), ('complete_b', new_b)):
        res = [(s.split('.')[0], *ex.example(s, make)) for s in ex.sections()]
        for s in ex.sections():
            if s.split('.')[0] not in ex.SPECIAL:
                bad = judged(*ex.stopped(s), onto=make)
                ok &= not bad
                if bad:
                    print(name, s.split('.')[0], 'violates', bad)
        for k, _, err in res:
            if err:
                ok = False
                print(name, k, err[:6])
        got = {k: c for k, c, _ in res}
        if got != ex.VALUES:
            ok = False
            print(name, 'other examples or numbers of values than stated:', sorted(set(got.items()) ^ set(ex.VALUES.items())), got)
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(got.values()), 'stated', sum(ex.VALUES.values()))
        k, c, err = ex.older(make)
        ok &= not err and (k, c) == ex.VALUES_OLDER
        print(name, 'examples of version 6 at version 17:', k, 'values', c, 'stated', ex.VALUES_OLDER, 'mismatches', err[:6])
    names = {e[0] for e in ex.older(new_a, False)[2]}
    ok &= names == set(ex.table())
    print('without the table at the end these differ:', *sorted(names, key=lambda s: int(s[1:])))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings: pairs of text of complete_b.py and text put in its place -------------------------------------------------
ENTRY = ' or self.g(w, 16, 8) // 16**place % 16 != 6'
ISSUER = ' or self.wrote != 1 + a % self.p.issuers'
PLACE = '        if place not in range(16) or'
LATE_ = 'self.late, self.wrote = self.v17 and cat == V,'
OPEN_ = 'self.g(w, 0, 1) and not full and '
FIT = 'val + self.g(w, 28, 4) <= self.g(w, 8, 8, True)'
SIX = '            self.add(w, 16, 8, 6 * 16**place)\n'
HOLD = '            self.add(w, 28, 4, val)\n'
AMOUNT = 'if self.v17 and self.advice and self.g(h, 0, 1) & 1 and self.g(h, 4, 4) != val:'
DAY = 'day = (block or 1) - (4 if block > 4 else 0)'
NEW = 'new = n >= self.g(h, 36, 2)'
OPENS = '            block = block or 1\n'
MARKS = '        elif new and block in (1, 2, 3) and issuer == 1 + a % self.p.issuers and struct.unpack_from("<I", rec, 80)[0] <= self.p.standin_timer_ms:\n'
FIRST = 'if self.g(h, 38, 1) > 31 and not self.g(led, 28, 2):'
ENDS = 'if k and block and (block > 4 or block + k > 4):'
CMP = '                self.compare(a, total, count)\n'
KNOWN = 'elif code in (6, BOTH):'
CODE = '                self.s(self.approval(a, base + i), 49, 1, BOTH)\n'
FLAG = '                self.add(h, 50, 1, MARK)\n'
TOLD = 'if code == 6 and not told:'
BREAK = 'self.add(0, 32, 4, bool(total or count))'
TICKS = '        for a, (total, byte) in enumerate(away):\n'
W = [
    ('a late yes is taken although the network refused', (ENTRY, ' or self.g(w, 16, 8) // 16**place % 16 not in (6, 7)'), (SIX, '            self.add(w, 16, 8, (12 - self.g(w, 16, 8) // 16**place % 16) * 16**place)\n')),
    ('a late no takes the approval of the network away', (FIT + ':\n', FIT + ':\n            pass\n        else:\n            self.add(w, 16, 8, 16**place)\n            return\n        if True:\n')),
    ('a second late yes reserves a second time', (ENTRY, ' or self.g(w, 16, 8) // 16**place % 16 not in (6, 12)'), (SIX, '            self.s(w, 16, 8, self.g(w, 16, 8) & ~(15 << 4 * place) | 12 << 4 * place)\n')),
    ('a late yes reserves nothing', (HOLD, '')),
    ('a late yes reserves nothing and is not remembered', (SIX + HOLD, '            pass\n')),
    ('a late answer from any issuer counts', (ISSUER, '')),
    ('a late yes needs no open account', (OPEN_, 'not full and ')),
    ('a late answer does not look at the request limit', (OPEN_, 'self.g(w, 0, 1) and ')),
    ('a late answer uses up a request of the limit', (HOLD, HOLD + '            if word % 65_536:\n                self.add(w, 42, 2, 1)\n')),
    ('a late answer does not look at the credit', (FIT, 'True')),
    ('a late yes for exactly what is left is a no', (FIT, FIT.replace('<=', '<'))),
    ('a late answer leaves the credit reserved in the window out', (FIT, 'val <= self.g(w, 8, 8, True)')),
    ('a late answer for another amount is no answer', (FIT, FIT + ' and self.g(h, 4, 4) == val'), ('return self.answer(h, val)', 'return self.answer(h, val)  # planted')),
    ('a late answer is a request that the network has seen', (OPEN_[:0] + '        word = self.g(w, 40, 6)\n', '        self.s(w, 36, 2, self.g(w, 36, 2) + 1)\n        word = self.g(w, 40, 6)\n')),
    ('a late yes reaches egress', (HOLD, HOLD + '            self.egress.append(self.egress[-1])\n')),
    ('a late yes ends the block at midnight', (HOLD, HOLD + '            if 32 <= self.g(w, 38, 1) < 128:\n                self.add(w, 38, 1, 128)\n')),
    ('a late answer that finds no entry of the log is a dead letter', ('        if place not in range(16)', '        if place not in range(16):\n            raise AssertionError\n        if False')),
    ('the hold of a late yes waits for the report', (CODE, '                self.s(self.approval(a, base + i), 49, 1, 6)\n')),
    ('an approval known by a late yes is stored as the issuer\'s', (CODE, '                pass\n')),
    ('the limits of day 1 hold on every day', (DAY, 'day = 1')),
    ('the mark counts as four more days', (DAY, 'day = min(4, block or 1)')),
    ('an answer in time ends the count at once', (MARKS + '            block += 4\n', MARKS + '            block = 0\n            self.s(h, 32, 4, 0)\n            self.s(h, 38, 1, 0)\n')),
    ('an answer in time ends nothing', (MARKS + '            block += 4\n', '')),
    ('a repeat in time marks the block', (NEW, 'new = True')),
    ('a request without a route marks the block', (' and issuer == 1 + a % self.p.issuers and struct', ' and struct')),
    ('an answer one millisecond late marks the block', ('[0] <= self.p.standin_timer_ms:', '[0] <= self.p.standin_timer_ms + 1:')),
    ('only an approval in time marks the block', ('elif new and block', 'elif new and self.g(h, 16, 8) >> 4 * (n - self.g(h, 2, 2)) & 15 == 1 and block')),
    ('an answer in time without a block opens a marked one', ('block in (1, 2, 3) and issuer', 'block in (0, 1, 2, 3) and issuer'), ('            block += 4\n', '            block = 4 + (block or 1)\n')),
    ('an answer in time on day 4 moves the block on', ('block in (1, 2, 3) and issuer', 'block in (1, 2, 3, 4) and issuer'), ('            block += 4\n', '            block = min(7, block + 4)\n')),
    ('a block has three days', (ENDS, ENDS.replace('block + k > 4', 'block + k > 3'))),
    ('a block never ends by itself', (ENDS, 'if k and block > 4:'), ('                byte += 32 * k\n', '                byte = min(4, block + k) * 32 + count\n')),
    ('a step that closes two days is one day', ('                byte += 32 * k\n', '                byte += 32 * bool(k)\n'), (ENDS, 'if k and block and (block > 4 or block == 4):')),
    ('the count ends every midnight, as in version 6', (ENDS, 'if k and block:')),
    ('the sum is kept over the days and the number is not', ('                byte += 32 * k\n', '                byte = 32 * (block + k) + (1 if k else count)\n')),
    ('the network\'s own refusal opens a block', ('        if self.g(h, 38, 1) > count:\n', '        if self.g(h, 38, 1) > count or new and not block and struct.unpack_from("<I", rec, 80)[0] > self.p.standin_timer_ms:\n')),
    ('the block begins at request 0', ('self.s(led, 28, 2, base + 1)', 'self.s(led, 28, 2, 1)')),
    ('the first request of a block moves with every window', (FIRST, 'if self.g(h, 38, 1) > 31:')),
    ('nothing is compared', (CMP, '                self.s(self.ledger(a), 28, 2, 0)\n')),
    ('the comparison forgets the mark', (FLAG, '                pass\n')),
    ('a break is not counted', (BREAK, 'pass')),
    ('every missing report is a break', (BREAK, 'self.add(0, 32, 4, count)')),
    ('only the numbers are compared', (BREAK, 'self.add(0, 32, 4, bool(count))')),
    ('an approval known by a late yes needs a report as well', (TOLD, 'if code in (6, BOTH) and not told:')),
    ('an approval known by a late yes is no part of the comparison', (KNOWN, 'elif code == 6:')),
    ('a cleared approval counts as reported', (TOLD, 'if code == 6 and not told and self.g(h, 48, 1) != 2:')),
    ('the comparison leaves out what the same step changed', (KNOWN, 'elif code in (6, BOTH) and self.g(h, 60, 4) != self.g(0, 8, 8) // NS - (self.true.start_day - 1) * 86_400:')),
    ('the mark takes the place of the other flags', (FLAG, '                self.s(h, 50, 1, MARK)\n')),
    ('a break stops the account\'s mark', (FLAG, '                if not self.g(0, 32, 4):\n    ' + FLAG)),
    ('a report takes the mark back', ('        if mark:\n            self.add(h, 50, 1, MARK)\n', '        if mark and not self.g(h, 0, 1) & 4:\n            self.add(h, 50, 1, MARK)\n')),
    ('a clearing takes the mark back', ('        if mark:\n            self.add(h, 50, 1, MARK)\n', '        if mark and self.g(h, 48, 1) != 2:\n            self.add(h, 50, 1, MARK)\n')),
    ('the amount in a report is not compared', (AMOUNT, 'if False:')),
    ('a report of a higher amount counts', (AMOUNT, AMOUNT.replace('!= val', '> val'))),
    ('a report before the record leg has no effect', (AMOUNT, 'if self.v17 and self.advice and self.g(h, 4, 4) != val:')),
    ('version 6 knows the late answer', ('self.v17 and cat == V', '(self.v17 or self.true.rules_version == 6) and cat == V')),
    ('the first account alone has blocks that end', (ENDS, ENDS.replace('if k', 'if a == 0 and k'))),
    ('a late answer reads the credit left without its sign', (FIT, 'val + self.g(w, 28, 4) <= self.g(w, 8, 8)')),
    ('the sixteenth entry of the log is out of reach', (PLACE, '        if place not in range(15) or')),
    ('the place in the log is taken modulo 16', (PLACE, '        place %= 16\n' + PLACE)),
    ('a late answer that states an answer time within the timer is none', (LATE_, 'self.late, self.wrote = self.v17 and cat == V and struct.unpack_from("<I", rec, 80)[0] > self.p.standin_timer_ms,')),
    ('a late answer stamped before the last step has no effect', ('            return self.answer(h, val)', '            return self.answer(h, val) if ts >= self.g(0, 8, 8) else None')),
    ('a late yes for more than the request is a no', (FIT, FIT + ' and not 0 < self.g(h, 4, 4) < val')),
    ('a late yes above the greatest amount of the network is a no', (FIT, FIT + ' and val <= self.p.standin_max_amount')),
]


def plant(pairs):
    src = open(complete_b.__file__, encoding='utf-8').read()
    for old, new in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('planted17')
    mod.__file__ = complete_b.__file__
    sys.modules['planted17'] = mod
    exec(compile(src, 'planted17', 'exec'), mod.__dict__)
    return mod


STOPS = OverflowError, struct.error, AssertionError, IndexError, ValueError


def broken(sec, make):
    try:
        return bool(ex.example(sec, make)[1])
    except STOPS:
        return True


def misreadings(n, part=0, of=1, enough=10):
    seeds = [s for k in range(n // 2) for s in (2 * k, streams.AIMED + k, 2 * k + 1)]
    cases = [streams.make(s) for s in seeds]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed, silent = 0, []
    for what, *pairs in W[part::of]:
        make = lambda d, mod=plant(pairs): new_b(d, mod)

        def wrong(d, recs):                                 # a planted model that stops is a difference too
            try:
                return state(played(make, d, recs)[0])
            except STOPS:
                return None
        hit, played_ = [], 0
        for i, (c, r) in enumerate(zip(cases, right)):
            played_ += 1
            if wrong(*c) != r:
                hit.append(i)
            if len(hit) == enough:
                break
        found = collections.Counter(v for i in hit if wrong(*cases[i]) for v in judged(*cases[i], onto=make, regular=streams.regular(seeds[i])))
        shown = [s.split('.')[0] for s in ex.sections() if broken(s, make)]
        missed += not hit or not shown
        # STANDIN-169 alone is no catch: whether a clearing came before its approval expired is judged by the right model's calendar,
        # which a checker of the wrong program does not have
        if not set(found) - {'STANDIN-169'}:
            silent.append(what)
        print(f"{len(hit):3} of {played_:3}  {what}  (invariants: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example')
    print('pass every invariant:', *silent, sep='\n   ')
    return not missed


# -- images that a checker of the invariants is given (proof-design.md, section 27) -----------------------------------------
PLANTED = [  # example, its first CHECKPOINT (0) or one after the TICK of this time, (slot, byte, size, planted), with ingress and egress, reported
    ('S102', 0, (1, 38, 1, 1 << 5 | 3), False, 'VS7'),
    ('S102', 0, (1, 38, 1, 3 << 5 | 2), False, 'VS7'),
    ('S102', 0, (1, 38, 1, 4 << 5 | 3), True, 'VS9'),
    ('S102', 0, (1, 38, 1, 7 << 5 | 3), True, 'VS9'),
    ('S102', 0, (1, 32, 4, 59_999), True, 'VS9'),
    ('S102', 0, (3, 28, 2, 0), True, 'VS10 VS8'),
    ('S102', 0, (3, 28, 2, 2), False, 'VS10'),
    ('S102', 0, (0, 32, 4, 1), True, 'VS11'),
    ('S102', 0, (3, 30, 1, 1), False, 'INV-013'),
    ('S102', 0, (0, 36, 1, 1), False, 'INV-013'),
    ('S88', 0, (1, 16, 8, 6), True, 'VS12'),
    ('S88', 0, (1, 28, 4, 0), True, 'VS12'),
    ('S88', 0, (1, 28, 4, 50_001), False, 'VS13'),
    ('S88', 0, (1, 0, 1, 0), False, 'VS14'),
    ('S86', 0, (1, 16, 8, 12), True, 'VS12 VS15'),
    ('S103', '2028-01-02T00:00:00', (27, 50, 1, 0), False, 'VS10'),
    ('S103', '2028-01-02T00:00:00', (29, 50, 1, 32), False, 'VS10'),
    ('S103', '2028-01-02T00:00:00', (0, 32, 4, 2), True, 'VS11'),
    ('S103', '2028-01-02T00:00:00', (7, 50, 1, 32), True, ''),
]


def planted():
    bad = 0
    for name, at, (slot, off, size, v), known, want in PLANTED:
        d, recs = ex.stream(ex.named(name))
        m = new_a(d)
        h = inv.History(m)
        stop = complete_a.ts(at) if at else 0
        for r in recs:
            h.feed(r, m.push(r))
            if stop and r[22] == 0xFC and u(r, 8, 8) == stop:
                r = complete_a.CHECKPOINT(1, stop)
                h.feed(r, m.push(r))
                break
            if not stop and r[22] == 0xFF:
                break
        clean = inv.check(m, (), h)
        was = u(m.slot(slot).b, off, size)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, (), h if known else None)})
        bad += bool(clean) or got != want.split() or was == v
        print(name, 'slot', slot, 'byte', off, 'right', was, 'planted', v, 'with' if known else 'without', 'ingress and egress, reported', got, 'wanted', want or 'nothing', clean or '')
    # a judge that takes the recorded amounts of the barrier in place of those of the step reports the right program at S127 alone
    right, inv.History.breaks = inv.History.breaks, lambda self, m: right(self, m, True)
    wrong = {n: v for n in (s.split('.')[0] for s in ex.sections()) if n not in ex.SPECIAL and (v := judged(*ex.stopped(ex.named(n))))}
    inv.History.breaks = right
    print('a judge with the recorded amounts of the barrier reports', wrong)
    return not bad and wrong == {'S127': {'VS11'}}


# -- vectors -------------------------------------------------------------------------------------------------------------
IN_VECTORS = 'S73 S75 S76 S78 S80 S82 S83 S84 S85 S89 S90 S91 S94 S96 S98 S101 S103 S104 S106 S107 S110 S112 S113 S114 S118'.split()


def write(n):
    pool = [(k, *ex.stream(ex.named(k))) for k in IN_VECTORS]
    seed = 0
    while len(pool) < n:
        d, recs = streams.make(seed)
        pool.append((f'seed {seed}', d, recs[:250]))
        seed += 1
    out = []
    for name, d, recs in pool[:n]:
        got = [six.packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
            'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. '
            'Made before the versions were joined, by models that have nothing of versions 7 to 12. The tables, egress records and '
            'dead letters are not true of a program that holds every version up to 17, and no test takes them as expected values '
            'before the file is made again with a model of all of them. Synthetic data.')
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
            if six.packed(v['name'], d, recs, make) != v:
                bad.append(v['name'])
        first = new_a(d).P0
        slots = {int(k): bytes.fromhex(s).ljust(64, b'\0') for k, s in v['slots'].items()}
        seen.update([f"version {d['R']}"] + ['with a late answer'] * any(streams.is_(r, V) for r in recs)
                    + ['with a break'] * (slots.get(0, bytes(64))[32] > 0)
                    + sorted({f'with a response {s[49]}' for k, s in slots.items() if k >= first and s[49] in (6, 7, 12)})
                    + ['with a mark'] * any(s[50] & 32 for k, s in slots.items() if k >= first))
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'change': lambda: change(*(arg or [40])), 'misreadings': lambda: misreadings(*(arg or [200])),
          'examples': examples, 'raised': raised, 'planted': planted, 'write': lambda: write(*(arg or [100])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
