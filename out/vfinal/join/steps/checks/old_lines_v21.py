#!/usr/bin/env python3
"""Lines older than version 21 held against the right tables of the worked examples of version 21, N01 to N23.  The model is j21.py: the
resolver over the entry limits, the blocks and the parts.  Part 1 plays the predicates of old_lines_v20.py on what the edge accepts, where a
number is read as the line of version 21 says (the twin).  Part 2 holds the lines that speak of a number, of a dead letter or of the legs as
they come, in their own words, against the records as they come: `ENDED` must be broken, or the check cannot find anything.

python3 old_lines_v21.py TREE    (TREE: a checkout of the line)"""
import collections
import io
import os
import sys
from contextlib import redirect_stdout
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import j21
import numbers_a as A
from numbers_a import u, crc, number
import evidence_a
import numbers_examples as ex
with redirect_stdout(io.StringIO()):
    import old_lines_v20 as v20
v20.used.clear(); v20.hits.clear(); v20.past.clear()
used, hits, name = v20.used, v20.hits, ''
ENDED = {'TOKEN-005', 'TOKEN-007', 'TOKEN-008', 'TOKEN-009', 'TOKEN-010', 'TOKEN-013', 'TOKEN-045', 'WIRE-083 of an opening', 'OPS-352', 'SETTLE-078'}
WORD = {'WIRE-088 on what came', 'WIRE-092 on what came', 'FRONT: the evidence value over the record as it comes'}   # true of the resolved record, by the paragraph of that name


class W21(j21.N, v20.Watch):
    """N hands the twin on; Watch sees it as a stream of version 20."""
    def push(m, rec):
        rec = bytes(rec)
        if rec[22] != 1 or m.ended or m.judge.host(rec):
            return super().push(rec)
        q = m.judge.resolve(rec)
        k, v, dom = u(rec, 20, 2), u(rec, 32, 8), u(rec, 16, 4)
        d, e = len(m.dlq), len(m.egress)
        did = super().push(rec)
        dead, out = did.startswith('dead'), m.egress[e:]
        say = m.say
        of = lambda acc: {number(acc - 1, c, m.I) for c in (1, 2, 3)}
        if k in (2, 3):
            named = 1 <= u(rec, 64, 4) <= m.A
            good = v == 0 or named and v in of(u(rec, 64, 4))
            say('TOKEN-008', good or dead, 'a number not of its account accepted')
            say('TOKEN-009', not good or not dead or rec[85] & 3 == 3, 'a good number refused')
            say('TOKEN-005', dead or v == 0 or named and v in of(u(rec, 64, 4)), v)
            say('SETTLE-078', q == rec, 'the engine gets another record')
            say('WIRE-092 on what came', all(x[:22] == rec[:22] for x in out))
            say('FRONT: the evidence value over the record as it comes', dead or not rec[85] & 1 or rec[85] & 6 or rec[88:96] == evidence_a.value(rec))
        elif k == 1:
            say('TOKEN-010', dead or v == 0, 'an opening with a number')
            say('WIRE-083 of an opening', v == 0 or dead)
        elif k == 12:
            say('TOKEN-013', dead or 1 <= dom <= m.A and v in of(dom), v)
            say('TOKEN-007', dead or v in of(dom))
        else:
            say('TOKEN-010 of the other kinds', dead or v == 0, k)
            say('SETTLE-078 of the other kinds', q == rec)
        say('OPS-352', dead == m.edge12(rec), k)
        if dead:
            x = m.dlq[d]
            say('WIRE-088 on what came', x[:45] == rec[:45] and x[48:] == rec[48:])
            say('WIRE-088 on what is resolved', x[:45] == q[:45] and x[48:] == q[48:])
        return did

    def edge12(m, rec):
        """Whether card.edge rejects the record as version 12 does."""
        t = v20.T.tokens.Model
        k = u(rec, 20, 2)
        try:
            return not (m.low12.credential_ok(rec) if k == 12 else m.low12.application(rec))
        except Exception:
            return True

    low12 = None


ran, wrong = [], 0
ex.COUNTS.clear()


def make(p):
    if p.get('R', 21) < 21:
        return A.Model(**p)
    m = W21(**p)
    m.low12 = A.tokens.Model(**{**{k: v for k, v in p.items() if k not in j21.LOW and k not in j21.OFF}, 'R': 12})
    return m


for sec in ex.sections():
    name = v20.name = sec.split('.')[0]
    if name in ('N17', 'N20', 'N21'):                       # files, version 12 and parameters
        continue
    before = sum(used.values())
    n, err = ex.example(sec, make)
    ran.append((name, sum(used.values()) - before))
    if err:
        wrong += len(err)
        print('WRONG VALUE', name, str(err[:1])[:300])
print(len(ran), 'examples;', wrong, 'wrong values; without a test:', [n for n, k in ran if not k])
print(len(used), 'predicates,', sum(used.values()), 'tests')
OLD = v20.ENDED - {'TOKEN-010'}
for k, v in sorted(hits.items()):
    tag = 'RESOLVED' if k in WORD else 'ENDED ' if k in ENDED or any(e in k for e in OLD) else 'BROKEN'
    print(tag, k, 'by', len(v), 'examples:', ' '.join(v), '| first:', next(iter(v.values()))[0])
print('ended at 20 and broken by no example:', sorted(e for e in ENDED if e not in hits))
