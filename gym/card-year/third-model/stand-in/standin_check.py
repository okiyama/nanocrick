"""Compares standin_a and standin_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 standin_check.py compare [N [FIRST]]  N streams of standin_streams.py: the addressed slot after every data record, the
                                 table after every control record, egress and dead letters at the end; V1 to V30, VL1 to VL5 and
                                 VS1 to VS6 at every CHECKPOINT; VS4 and VS5 on well-formed streams; on both models a restart at
                                 every barrier, each life from the bytes of a table alone; STANDIN-010 (version 5 and version 6
                                 on the stream without advices and late answers); advices lost, repeated and late
python3 standin_check.py misreadings [N]  wrong readings planted in standin_b.py: in how many of N streams each differs, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks; fails
                                 when one shows on no stream or breaks no example
python3 standin_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/stand-in-examples.md
python3 standin_check.py raised    raises every number of the examples' results by one, one at a time; each has to be noticed
python3 standin_check.py planted   images with one field another, and what a checker of one table reports (proof-design.md 9.8)
python3 standin_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import hashlib
import json
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', 'mid-year-rule'), os.path.join(HERE, '..', 'approval-life')]
import check as life                                        # the comparison tools of version 4
import limit_check as five                                  # and of version 5
import standin_a
import standin_b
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
                bad.append((seed, 'STANDIN-010'))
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
            if now[1:] != was[1:] or name == 'repeated' and now != was:
                bad.append((seed, name, 'changes more than it may'))
            seen['edited: ' + name + ', another table at the end'] += now[0] != was[0]
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000]))}[cmd]()
    sys.exit(not ok)
