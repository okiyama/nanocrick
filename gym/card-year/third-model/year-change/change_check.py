"""Compares change_a and change_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 change_check.py compare [N [FIRST]]  N streams of change_streams.py: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end; the invariants at every
                                 CHECKPOINT, each table by the rules of its part; on both models a restart at every barrier, each
                                 life from the bytes of a table alone; SWITCH-067 (up to E a run of the old version alone),
                                 SWITCH-068 and -069 (the throughout run, where these lines compare it)
python3 change_check.py misreadings [N [PART OF]]  wrong readings planted in change_b.py: on how many of the first streams, at most N
                                 and until 12 differ, each shows; which invariants reject its tables there; and which worked
                                 examples it breaks.  Fails when one breaks no example, or shows on no stream and is not in BY_HAND
python3 change_check.py every [N]  a program that loses network_next at a restart, under two rules of levelling: how often each shows
python3 change_check.py tables    a wrong network_next in the stretch and at E: which invariant reports each
python3 change_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/year-change-examples.md, and the
                                 number of values of each example against the one stated in change_examples.py
python3 change_check.py raised    raises every number of the examples' results by one, one at a time; each has to be noticed
python3 change_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import hashlib
import json
import os
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('stand-in', 'mid-year-rule', 'approval-life')]
import check as life                                        # the comparison tools of version 4
import limit_check as five                                  # and of version 5
import change_a
import change_b
import change_examples as ex
import change_invariants as inv
import change_streams as streams
from change_a import u

NAMES = {**life.NAMES, **{k: k.lower() for k in ('STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT', 'PRIOR_TAG',
                                                 'CHANGE_EPOCH')}, 'PRIOR_R': 'prior_version'}
new_a = lambda d, mod=change_a: mod.Model(**d)
new_b = lambda d, mod=change_b: mod.Year(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table, accepted = life.table, streams.accepted
ERRORS = OverflowError, struct.error, AssertionError, AttributeError


def plain(d, R, tag):
    """The parameters of a run of one version."""
    return {**{k: v for k, v in streams.own(d, R).items() if k not in ('PRIOR_R', 'PRIOR_TAG', 'CHANGE_EPOCH')}, 'RUN_TAG': tag}


def played(make, d, recs):
    m = make(d)
    for r in recs:
        m.push(r)
    return m


def state(m):
    return table(m), b''.join(m.egress), b''.join(m.dlq)


def lives(make, d, recs, stops=()):
    """Runs the stream; after the CHECKPOINTs at the indices `stops` a new model goes on from the table and its epoch.
    -> ({index of a barrier: table}, last table, egress, dead letters, {index: records of both outputs})"""
    m, ok, tables, sizes = make(d), set(accepted(recs)), {}, {}
    for i, r in enumerate(recs):
        m.push(r)
        if i in ok:
            tables[i], sizes[i] = table(m), (len(m.egress), len(m.dlq))
            if i in stops:
                eg, dl = m.egress, m.dlq
                m = make(d)
                m.load(tables[i], u(r, 0, 8))
                m.egress, m.dlq = eg, dl
    return tables, *state(m), sizes


def judged(d, recs, onto=None, regular=False):
    """Violated lines at every barrier. onto: the table and the egress of this model are judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    for i, r in enumerate(recs):
        did = m.push(r)
        h.feed(r, did)
        if other:
            other.push(r)
        if did == 'checkpoint':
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


def masked(t, A, network):
    """A table without the run tag, and, where asked, without AUTH.network_next."""
    t = bytearray(t)
    t[0:8] = bytes(8)
    for h in range(1, A + 1) if network else ():
        t[64 * h + 36:64 * h + 38] = bytes(2)
    return bytes(t)


def alike(d, recs, at):
    """Whether SWITCH-068 or -069 compares this stream with the throughout run, and the index of the first accepted TICK after E."""
    m, first, ok = new_a(d), None, True
    fourth = d['PRIOR_R'] == 4
    for i, r in enumerate(recs):
        if i <= at and r[22] == 1:
            w = new_a(plain(d, d['R'], 1)) if any(streams.is_(r, k) for k in (6, 7)) or streams.is_(r, 2, 3) and any(r[80:84]) else None
            if w and w.push(r)[:4] != 'dead' and m.push(r)[:4] == 'dead':
                ok = False
                continue
            if w:
                continue
        if m.unlevelled() and streams.is_(r, 2) and u(r, 80, 4) > m.TIMER:
            s, (a, n) = None, divmod(u(r, 68, 4) - m.P0, m.N)
            if 0 <= a < m.A and u(r, 78, 2) == 1 + a % m.I and n < m.auth(a).window_next:
                s = table(m)
            did = m.push(r)
            ok = ok and (s is None or did.startswith('dead'))
            continue
        did = m.push(r)
        if first is None and i > at and did.startswith('tick'):
            first = i
    return ok, len(recs) if first is None else first


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        pair = '%d to %d' % (d['PRIOR_R'], d['R'])
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, v) for v in judged(d, recs, regular=streams.is_regular(seed))]
        stops = accepted(recs)
        E = next(i for i in stops if u(recs[i], 0, 8) == d['CHANGE_EPOCH'])
        whole = {make: lives(make, d, recs) for make in (new_a, new_b)}
        for make in whole:
            if lives(make, d, recs, stops) != whole[make]:
                bad.append((seed, 'SWITCH-070'))
        seen['restarts'] += 2 * len(stops)
        seen['records'] += len(recs)
        seen['streams ' + pair] += 1
        tables, _, eg, dl, sizes = whole[new_a]
        # up to E: a run of the old version under its own manifest, nothing masked
        old = lives(new_a, plain(d, d['PRIOR_R'], d['PRIOR_TAG']), recs[:E + 1])
        e, k = sizes[E]
        if old[0] != {i: t for i, t in tables.items() if i <= E} or old[2] != eg[:128 * e] or old[3] != dl[:128 * k]:
            bad.append((seed, 'SWITCH-067'))
        # the throughout run of the new version
        through = lives(new_a, plain(d, d['R'], d['RUN_TAG']), recs)
        same, tick = alike(d, recs, E)
        six = d['R'] == 6
        equal = through[2:4] == (eg, dl) and all(masked(t, a.A, six and i < tick) == masked(through[0][i], a.A, six and i < tick) for i, t in tables.items())
        seen[pair + ': compared with the throughout run'] += same
        seen[pair + ': not compared, and it differs'] += not same and not equal
        if same and not equal:
            bad.append((seed, 'SWITCH-068' if d['R'] == 5 else 'SWITCH-069'))
        # what the stream has at and after E
        g = lambda t, h, o, z: int.from_bytes(t[64 * h + o:64 * h + o + z], 'little')
        t = tables[E]
        A, P0 = a.A, a.P0
        opened = any(g(t, h, 2, 2) != g(t, h, 4, 2) for h in range(1, A + 1))
        witness = t != through[0][E] and masked(t, A, False) != masked(through[0][E], A, False)
        seen[pair + ': a witness at E'] += witness
        seen[pair + ': E inside a window'] += opened
        if six:
            asked = any(g(t, h, 4, 2) for h in range(1, A + 1))
            seen['5 to 6: a request before E'] += asked
            if any(g(t, h, 4, 2) and not g(through[0][E], h, 36, 2) or g(t, h, 36, 2) for h in range(1, A + 1)):
                bad.append((seed, 'the witness'))
            gap = recs[E + 1:tick]
            seen['5 to 6: a CHECKPOINT before the first TICK'] += any(E < i < tick for i in stops)
            seen['5 to 6: no TICK after E'] += tick == len(recs)
            if tick < len(recs):
                m = played(new_a, d, recs[:tick])
                was = [m.auth(z).network_next for z in range(A)], m.slot(0).ticks_ignored
                m.push(recs[tick])
                now = [m.auth(z).network_next for z in range(A)]
                seen['5 to 6: the first TICK levels an account'] += was[0] != now
                seen['5 to 6: the first TICK is ignored and levels an account'] += was[0] != now and m.slot(0).ticks_ignored > was[1]
                seen['5 to 6: ... in an open window'] += was[0] != now and any(m.auth(z).window_base != m.auth(z).window_next for z in range(A))
                seen['5 to 6: ... an account that is not open'] += any(p != q and not m.auth(z).status for z, (p, q) in enumerate(zip(was[0], now)))
            seen['5 to 6: a late request in the stretch'] += any(streams.is_(r, 2) and u(r, 80, 4) > d['STANDIN_TIMER_MS'] for r in gap)
        seen[pair + ': a request limit half used at E'] += any(0 < g(t, h, 42, 2) < g(t, h, 40, 2) for h in range(1, A + 1))
        seen[pair + ': a hold open at E that has expired at the end'] += any(
            g(t, h, 48, 1) == 1 and g(whole[new_a][1], h, 48, 1) == 4 for h in range(P0, a.slot_count))
        seen[pair + ': a payment owed at E'] += any(g(t, h, 32, 6) >> 43 for h in range(A + 1, 2 * A + 1))
        seen[pair + ': a late fee of the running cycle at E'] += any(g(t, h, 58, 2) for h in range(A + 1, 2 * A + 1))
        if (seed + 1 - first) % 50 == 0:
            print(seed + 1 - first, len(diffs), len(bad), diffs[:3], bad[:6], flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- the worked examples: change_examples.py --------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('change_a', new_a), ('change_b', new_b)):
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


# -- misreadings: pairs of text of change_b.py and text put in its place ---------------------------------------------------
PUT = "            c.s(c.auth(a), 36, 2, c.g(c.auth(a), 4, 2))\n"
ALL = "        for a in range(self.p.a):\n"
FIRST = "        c.push(rec)\n        if rec[22] == 0xFC and len(self.dlq) == dead:\n            self.level()\n"
COPY = "        self.new.load(bytes(self.now.t), self.now.ckpt)\n"
WHEN = "            if before < c.ckpt == self.p.change_epoch:\n"
WRITE = "            if len(self.dlq) == dead:\n                c.s(h, 32, 7, word)\n"
YES = "asked and n >= known and x <= p.standin_max_amount and total + x <= p.standin_day_sum and count < p.standin_day_count:"
WORD = "total + max(known, n + 1) * NEXT + count * COUNT"
HELD = "            c.push(rec)\n            if before"
TURNED = "        self.now = self.new\n        self.books = self.p.prior_version == 5\n\n"
after = lambda text: (COPY, COPY + text)
auths = lambda text: after("        for h in range(1, self.p.a + 1):\n            " + text + "\n")
again = lambda kinds: [(HELD, "            k = len(self.dlq)\n            c.push(rec)\n            if len(self.dlq) > k and self.dlq[k][46] == 11 and rec[20] in %s:\n"
                        "                self.__dict__.setdefault('held', []).append(rec)\n            if before" % (kinds,)),
                       (TURNED, TURNED[:-1] + "        for r in self.__dict__.pop('held', []):\n            self.push(r)\n\n")]
W = [
    ('nothing is levelled', (PUT, '            pass\n')),
    ('an ignored TICK ends the stretch and levels nothing', (FIRST, "        was = c.g(0, 24, 4)\n" + FIRST.replace('self.level()', 'self.level() if c.g(0, 24, 4) == was else setattr(self, "books", False)'))),
    ('only a settlement step levels, the first after the change', (FIRST, "        was = c.g(0, 24, 4)\n" + FIRST.replace('== dead:', '== dead and c.g(0, 24, 4) == was:'))),
    ('the first CHECKPOINT levels, not the first TICK', (FIRST, FIRST.replace('0xFC', '0xFF'))),
    ('the change itself levels', (TURNED, TURNED[:-1] + '        self.level() if self.books else None\n\n')),
    ('levelled to window_base', (PUT, PUT.replace('4, 2', '2, 2'))),
    ('levelled to limit_next', (PUT, PUT.replace('4, 2', '44, 2'))),
    ('levelled to one more', (PUT, PUT.replace('4, 2)', '4, 2) + 1'))),
    ('levelled to one less', (PUT, PUT.replace('c.g(c.auth(a), 4, 2)', 'max(0, c.g(c.auth(a), 4, 2) - 1)'))),
    ('only one byte of the number is levelled', (PUT, PUT.replace('36, 2', '36, 1'))),
    ('only open accounts are levelled', (PUT, '            if c.g(c.auth(a), 0, 1):\n    ' + PUT)),
    ('only accounts whose number is still 0 are levelled', (PUT, '            if not c.g(c.auth(a), 36, 2):\n    ' + PUT)),
    ('only the first account is levelled', (ALL, ALL.replace('self.p.a', '1'))),
    ('the last account is not levelled', (ALL, ALL.replace('self.p.a', 'self.p.a - 1'))),
    ('levelling also ends the counters', (PUT, PUT + '            c.s(c.auth(a), 32, 4, 0)\n            c.s(c.auth(a), 38, 1, 0)\n')),
    ('levelling lowers window_next', (PUT, '            c.s(c.auth(a), 4, 2, max(c.g(c.auth(a), 2, 2), c.g(c.auth(a), 36, 2)))\n')),
    ('the network takes window_next for the number it has seen', (YES, YES.replace('n >= known', 'n >= max(known, c.g(h, 4, 2))'))),
    ('a request that the account drops moves nothing of the network', (WRITE, WRITE.replace('== dead', '< 0'))),
    ('a dropped request is counted and its number is not noted', (WORD, 'total + (max(known, n + 1) if n >= c.g(h, 4, 2) else known) * NEXT + count * COUNT')),
    ('in the stretch only a late request raises the number', (WORD, 'total + (max(known, n + 1) if asked else known) * NEXT + count * COUNT')),
    ('in the stretch the greatest amount is not compared', (YES, YES.replace('x <= p.standin_max_amount and ', ''))),
    ('in the stretch the sum is not compared', (YES, YES.replace('total + x <= p.standin_day_sum and ', ''))),
    ('in the stretch the number of approvals is not compared', (YES, YES.replace('count < p.standin_day_count', 'count < 255'))),
    ('a request that is rejected counts for the network', (WRITE, WRITE.replace('len(self.dlq) == dead', 'rec[64:68] == h.to_bytes(4, "little")'))),
    ('a TICK that is rejected levels', (FIRST, FIRST.replace(' and len(self.dlq) == dead', ''))),
    ('the last entry of the decision log is taken as beyond it', (WRITE, WRITE.replace('== dead:', '== dead and (int.from_bytes(rec[68:72], "little") - c.ap0) % self.p.n - c.g(h, 2, 2) != 15:'))),
    ('a dropped repeat that the network approves reaches egress', (WRITE, WRITE + '                if word >> 48 > known >> 48 and len(self.egress) == sent:\n                    self.egress.append(rec)\n'),
     ('            h, word = self.network(rec)\n', '            h, word = self.network(rec)\n            known, sent = c.g(h, 32, 7), len(self.egress)\n')),
    ('a dropped repeat counts for the request limit again', (WRITE, WRITE + '                n = (int.from_bytes(rec[68:72], "little") - c.ap0) % self.p.n\n                if n < seen <= n + 99 and 0 < c.g(h, 40, 2) > c.g(h, 42, 2):\n                    c.add(h, 42, 2, 1)\n'),
     ('            h, word = self.network(rec)\n', '            h, word = self.network(rec)\n            seen = c.g(h, 44, 2)\n')),
    ('a change from 4 to 5 levels as well', (TURNED, TURNED.replace('== 5', '> 0'))),
    ('the first part applies the new rules', ('rules_version=p.prior_version, run_tag', 'rules_version=p.rules_version, run_tag')),
    ('the new rules begin at the first TICK after E', (WHEN, '            if c.ckpt >= self.p.change_epoch and rec[22] == 0xFC:\n')),
    ('the new rules begin at the CHECKPOINT after E', (WHEN, '            if before == self.p.change_epoch < c.ckpt:\n')),
    ('the new rules begin at the CHECKPOINT before E', (WHEN, '            if before < c.ckpt == max(1, self.p.change_epoch - 1) or before == 0 and self.p.change_epoch == 1 and rec[22] == 0xFC:\n')),
    ('the first part has the tag of the second', ('run_tag=p.prior_tag))', 'run_tag=p.run_tag))')),
    ('the second part keeps the tag of the first', ('standin.Card(standin.Params(**own))', 'standin.Card(standin.Params(**{**own, "run_tag": p.prior_tag if p.prior_version else p.run_tag}))')),
    ('the epochs begin again', (COPY, COPY.replace('self.now.ckpt', '0'))),
    ('the outputs begin again', after('        self.new.egress, self.new.dlq = [], []\n')),
    ('the request limit is lost at E', auths('self.new.s(h, 40, 6, 0)')),
    ('the count of the request limit begins again at E', auths('self.new.s(h, 42, 2, 0)')),
    ('limit_next begins again at E', auths('self.new.s(h, 44, 2, 0)')),
    ('the decision log is lost at E', auths('self.new.s(h, 16, 8, 0)')),
    ('the holds of the window are lost at E', auths('self.new.s(h, 28, 4, 0)')),
    ('the term of a hold begins again at E', after('        c = self.new\n        for h in range(c.ap0, c.slots):\n            if c.g(h, 48, 1) == 1:\n                c.s(h, 60, 4, (c.g(0, 8, 8) - c.open_ns) // 10**9)\n')),
    ('an approval without its record leg is lost at E', after('        c = self.new\n        for h in range(c.ap0, c.slots):\n            if c.g(h, 48, 1) == 0 and not c.g(h, 0, 1):\n                c.s(h, 0, 64, 0)\n')),
    ('the marks of owed payments are lost at E', after('        c = self.new\n        for a in range(self.p.a):\n            c.s(c.ledger(a), 32, 6, c.g(c.ledger(a), 32, 6) % 2**43)\n')),
    ('the late fee of the running cycle is lost at E', after('        for a in range(self.p.a):\n            self.new.s(self.new.ledger(a), 58, 2, 0)\n')),
    ('the statements are lost at E', after('        for h in range(self.new.stmt(0, 0), self.new.ap0):\n            self.new.s(h, 0, 64, 0)\n')),
    ('the counts of WORLD begin again at E', after('        self.new.s(0, 16, 16, 0)\n')),
    ('the last settlement step is forgotten at E', after('        self.new.s(0, 8, 8, 0)\n')),
    ('a LIMIT_SET that the first part rejected takes effect at E', *again('(6,)')),
    ('requests and advices that the first part rejected are offered again at E', *again('(2, 3, 7)')),
    ('a process that begins at E does not know that no TICK has come', ('        self.books = self.p.prior_version == 5 and self.now is self.new and self.g(0, 0, 8) != self.p.run_tag\n', '        self.books = False\n')),
]

SILENT = ('the network takes window_next for the number it has seen', 'a request that the account drops moves nothing of the network',
          'a dropped request is counted and its number is not noted', 'in the stretch only a late request raises the number',
          'the second part keeps the tag of the first', 'the epochs begin again', 'the holds of the window are lost at E',
          'a process that begins at E does not know that no TICK has come', 'a TICK that is rejected levels')    # no invariant rejects a table of these


BY_HAND = 'the last entry of the decision log is taken as beyond it',     # sixteen requests in the window of E: no seeded stream has them


def plant(pairs):
    src = open(change_b.__file__, encoding='utf-8').read()
    for old, new in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('planted_year')
    mod.__file__ = change_b.__file__
    sys.modules['planted_year'] = mod
    exec(compile(src, 'planted_year', 'exec'), mod.__dict__)
    return mod


def ended(make, d, recs, stops):
    try:                                                    # a planted model that stops is a difference too
        return lives(make, d, recs, stops)
    except ERRORS:
        return None


def near(d, recs):
    """The barriers a planted model is restarted at: E and the next one."""
    ok = accepted(recs)
    at = next(k for k, i in enumerate(ok) if u(recs[i], 0, 8) == d['CHANGE_EPOCH'])
    return ok[at:at + 2]


def misreadings(n, part=0, of=1, enough=12):
    """Goes through the streams until a misreading has shown on `enough` of them."""
    planned = W[part::of]
    cases = [streams.make(s) for s in range(n)]
    stops = [near(d, recs) for d, recs in cases]
    right = {}
    missed, silent, other = 0, [], []
    for what, *pairs in planned:
        make = lambda d, mod=plant(pairs): new_b(d, mod)
        hit, seen, found = 0, 0, collections.Counter()
        for k, case in enumerate(cases):
            if hit == enough:
                break
            seen += 1
            if k not in right:
                right[k] = ended(new_a, *case, ())
            free = ended(make, *case, ())                   # without a restart, and with one at E and the next barrier
            if free != right[k] or ended(make, *case, stops[k]) != right[k]:
                hit += 1
                found.update(v for v in (judged(*case, onto=make) if free else ()))
        shown = [s.split('.')[0] for s in ex.sections() if broken(s, make)]
        missed += not shown or not hit and what not in BY_HAND
        silent += [what] * (hit > 0 and not found)
        other += [what] * (hit > 0 and (not found) != (what in SILENT))
        print(f"{hit:5} of {seen}  {what}  (invariants: {', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; "
              f"examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(planned) - missed, 'of', len(planned), 'misreadings shown by an example and, but for BY_HAND, by a stream;', len(silent), 'pass every invariant')
    print('other than SILENT says:', other)
    return not missed and not other


def broken(sec, make):
    try:
        return bool(ex.example(sec, make)[1])
    except Exception:                                       # the unplanted models pass every example, so the plant is what stops here
        return True


def every(n):
    """A program that comes back from each restart with network_next 0, once with the right rule of levelling and once with one that
    levels at every TICK; and that second rule in a program that loses nothing.  Over J24 and the changed years 5 to 6, with a restart
    at every barrier but the last, behind which no TICK comes."""
    load = '        self.now.load(table, epoch)\n'
    lost = load + '        for h in range(1, self.p.a + 1):\n            self.now.s(h, 36, 2, 0)\n'
    each = ('        if not self.books or c.ended:\n            return c.push(rec)\n',
            '        if not self.books or c.ended:\n            c.push(rec)\n            if rec[22] == 0xFC and len(self.dlq) == dead and self.p.prior_version == 5:\n                self.level()\n            return\n')
    six = [streams.make(s) for s in range(n) if s % 5 != 4]
    formed = [streams.make(5 * s + 3) for s in range(n // 4)]
    sets = ('J24', [ex.stream(ex.named('J24'))]), ('streams of any order', [c for i, c in enumerate(six) if i % 4 != 3]), ('well-formed years', formed)
    out = {}
    for what, *pairs in (('loses the number, the first TICK levels', (load, lost)), ('loses the number, every TICK levels', (load, lost), each),
                         ('loses nothing, every TICK levels', each)):
        make = lambda d, mod=plant(pairs): new_b(d, mod)
        for name, cases in sets:
            shown = sum(ended(make, d, r, accepted(r)[:-1]) != lives(new_a, d, r) for d, r in cases)
            out[what, name] = shown
            print(f'{shown:5} of {len(cases)} {name}: {what}')
    return (out['loses the number, the first TICK levels', 'J24'] == 1 and out['loses the number, every TICK levels', 'J24'] == 0
            and out['loses the number, every TICK levels', 'well-formed years'] == 0
            and not any(v for (w, _), v in out.items() if w.startswith('loses nothing')))


def tables():
    """A table with one wrong number of the network, in the stretch and at E: the invariant that has to report it, and no other."""
    par, recs = ex.stream(ex.named('J02'))
    e = next(i for i, r in enumerate(recs) if r[22] == 0xFF)
    ok = True
    for what, extra, raised, want in (('at a CHECKPOINT in the stretch', [change_a.CHECKPOINT(2)], 3, 'VS1'), ('at E', [], 1, 'INV-013')):    # V13 as the checker of version 5 has it
        m, h = new_a(par), inv.History(new_a(par))
        for r in recs[:e + 1] + extra:
            m.push(r)
            h.feed(r, h.m.push(r))
        right = {v.split()[0] for v in inv.check(m, (), h)}
        m.auth(0).network_next = raised
        got = {v.split()[0] for v in inv.check(m, (), h)}
        ok &= not right and got == {want}
        print(what, 'network_next', raised, 'is reported as', *sorted(got or {'nothing'}))
    return ok


# -- vectors ---------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: the worked examples that are streams, then seeded ones, cut short but never before E."""
    for sec in ex.sections():
        if sec.split('.')[0] not in ex.SPECIAL:
            yield sec.split('.')[0], *ex.stream(sec)
    for seed in range(10**6):
        d, recs = streams.make(seed)
        E = next(i for i in accepted(recs) if u(recs[i], 0, 8) == d['CHANGE_EPOCH'])
        if E < 200:
            yield f'seed {seed}', d, recs[:max(250, E + 100)]


def packed(name, d, recs, make):
    """The end of the stream, and the table at E by its hash, which is that of the first part."""
    v = five.pack((None, *state(played(make, d, recs))), recs, d, name)
    E = next(i for i in accepted(recs) if u(recs[i], 0, 8) == d['CHANGE_EPOCH'])
    return {**v, 'change_records': E + 1, 'change_table_sha256': hashlib.sha256(table(played(make, d, recs[:E + 1]))).hexdigest()}


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        got = [packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Changed years. Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are '
            'zero. The state is the one after the last record. change_records counts the records up to and including the CHECKPOINT of '
            'CHANGE_EPOCH, and change_table_sha256 is the hash of the table there. dead_letters: [dlq_op_index, dlq_reason] in order; '
            'the hashes are over whole records. Synthetic data.')
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad, seen = [], collections.Counter()
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        bad += [v['name'] for make in (new_a, new_b) if packed(v['name'], d, recs, make) != v]
        seen.update(['%d to %d' % (d['PRIOR_R'], d['R'])])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'write': lambda: write(*(arg or [80])), 'vectors': vectors, 'every': lambda: every(*(arg or [200])), 'tables': tables}[cmd]()
    sys.exit(not ok)
