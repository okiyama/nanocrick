#!/usr/bin/env python3
"""Lines of other versions held against the right tables of the worked examples of version 19 on the joined model A (third-model/joined/joined_a.py,
which gives every stated value).  The predicates are those of old_lines_v15.py beside this file, tried at versions 19 and 20 on every record
and every step of the examples of acquirers-examples.md.

python3 old_lines_v19.py TREE    (TREE: a checkout of the line)

A line that a table breaks is printed with the version and the examples.  `KNOWN` has those that end below 19 or that the text rewords."""
import collections
import os
import re
import sys
sys.dont_write_bytecode = True
HERE, TREE = os.path.dirname(os.path.abspath(__file__)), sys.argv[1]
sys.path.insert(0, TREE + '/gym/card-year/third-model/joined')
import joined_a as J
import joined_examples as X
u, F = J.u, {**J.F, 'AUTH': {**J.F['AUTH'], 'standin_count': (38, 1, 0)}}
NAMES = dict(DAY_NS=86_400 * 10**9, CARD=3, CLAIMED=4, MARK=8, PROVEN=1, REFUSED=2)
was = open(os.path.join(HERE, 'old_lines_v13.py')).read()
space13 = {}
exec(was[was.index('REWORDED = ['):was.index('class Base(')], space13)
REWORDED, KNOWN = space13['REWORDED'], dict(space13['KNOWN'])
ALSO = {'OPS-041': 'to 14; a payment goes to its place', 'SETTLE-063 SETTLE-092': 'to 14; the window of payment numbers does not exist from 15 on'}
KNOWN.update(ALSO)
KNOWN.update({'STANDIN-026 INTEREST-013': '6 to 11 and 8 to 11', 'STANDIN-026 without numbers': '6 to 11', 'WIRE-104 -102': 'to 7 and to 16', 'TOKEN-063': '12 to 19; from 18 on it excepts 46 and 47 of AUTH', 'TOKEN-073 but for byte 39': '12 to 19; the same'})


class Base(J.Model):
    def table(m): return bytes(m.t)

    TIMER = property(lambda m: m.STANDIN_TIMER_MS)
    MAX = property(lambda m: m.STANDIN_MAX_AMOUNT)
    DAY_SUM = property(lambda m: m.STANDIN_DAY_SUM)
    DAY_COUNT = property(lambda m: m.STANDIN_DAY_COUNT)
    clean = False

    @property
    def slots(m): return {h: type('S', (), {'b': bytes(m.slot(h))}) for h in range(m.slot_count)}

    def sec(m, t): return super().sec(t) if isinstance(t, (bytes, bytearray)) else (t - m.OPEN_NS) // 10**9

    def cls(m, v): return super().cls(v if isinstance(v, int) else u(v, 32, 8))

    def token_good(m, *k): return False

    def push(m, rec):
        rec = bytes(rec)
        d, k, before = len(m.dlq), u(rec, 20, 2) if rec[22] == 1 else 0, m.table()
        super().push(rec)
        if len(m.dlq) > d:
            return 'dead letter'
        if rec[22] in (1, 0xFC):
            m.clean = rec[22] == 0xFC
        if rec[22] == 0xFC:
            return 'tick' if m.table()[64:] != before[64:] or m.table()[8:16] != before[8:16] else 'no step'
        if k == 2:
            h = 64 * u(rec, 16, 4)
            log = u(m.table(), h + 16, 8) ^ u(before, h + 16, 8)
            while log and not log & 15:
                log >>= 4
            return 'code %d' % (log & 15) if log else 'no entry'
        return 'taken'


def predicates(version, low):
    text = open(os.path.join(HERE, 'old_lines_v%d.py' % version)).read()
    text = text[text.index('used, hits, name'):text.index('\nran = []')]
    text = re.sub(r'class Watch\(.*?\):', 'class Watch(Base):', text)
    text = text.replace('m.R != %d' % version, 'm.R != %d' % low)
    for old, new in REWORDED:
        text = text.replace(old, new)
    old = "say('OPS-041 SETTLE-065', same(b, c, (0, 32), (40, 64)))"   # one predicate for two lines, of which one ends at 14
    assert text.count(old) == 1
    text = text.replace(old, "say('OPS-041', same(b, c, (0, 32), (40, 64))), say('SETTLE-065', m.kind(dom) == 'PAYMENT' or same(b, c, (0, 32), (40, 64)))")
    old = 'routed, late, '                                              # ACQUIRER-024: a request from the wrong bank is not routed
    assert text.count(old) == 1 and text.count('u(rec, 78, 2) == 1 + a % m.I,') == 1
    text = text.replace('u(rec, 78, 2) == 1 + a % m.I,', 'u(rec, 78, 2) == 1 + a % m.I and u(rec, 100, 2) == 1 + u(rec, 72, 4) % m.Q,')
    if low >= 19 and '(8, 32), (36, 46)' in text:                        # LIFE-190 names APPROVAL.acquirer from version 19 on
        text = text.replace('(8, 32), (36, 46)', '(8, 32), (36, 40), (42, 46)')
    text = text.replace('if h >= m.P0', 'if m.P0 <= h < m.P0 + m.A * m.N')     # behind the APPROVAL slots stand those of refunds and payouts
    space = dict(NAMES, collections=collections, Base=Base, u=u, F=F, crc=J.crc, result=getattr(J, 'result', None), T=type('T', (), NAMES),
                 parts=lambda word: (word & 7, word >> 3 & 3, word >> 5 & 0, word >> 32))
    exec(compile(text, 'old_lines_v%d.py' % version, 'exec'), space)
    return space


if __name__ == '__main__':
    fault = 0
    for version, at in ((12, 19), (17, 19), (20, 20)):
        space = predicates(version, at)
        ran = values = 0
        for sec in (s for s in X.banks.sections() if not s.startswith('RQ37')):           # RQ37 is no run
            space['name'] = re.split(r'[:. ]', sec)[0]
            space['past'][space['name']] = ({}, {}, [], {})[:3 + (version == 20)]
            got = X.PAGES['acquirers-examples.md'][2](sec, X.named_by_the_page('acquirers-examples.md', X.placed(lambda par: (space['Watch'] if par['R'] == 19 else J.Model)(**{**par, 'R': at if par['R'] == 19 else par['R']}))))
            n, err = (got[0], got[1]) if isinstance(got[0], int) else (got[1], got[0])
            ran, values = ran + 1, values + n
            if err:
                print('WRONG VALUE', space['name'], err[:2])
        used, hits = space['used'], space['hits']
        print('version', at, ':', ran, 'examples,', values, 'values,', len(used), 'predicates,', sum(used.values()), 'tests')
        for k, v in sorted(hits.items()):
            fault += k not in KNOWN
            print('   known ' if k in KNOWN else '   FAULT ', k, '| by', len(v), 'of them:', ' '.join(list(v)[:12]), '| first:', next(iter(v.values()))[0], '|', KNOWN.get(k, ''))
    print('faults:', fault)
    sys.exit(bool(fault))
