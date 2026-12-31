"""The world generator of world-design.md at rules version 7 with silent issuers, joined of the authors' two (../stand-in/standin_world.py
and ../approval-parts/parts_world.py), and the named set `standin-parts`: `standin` with parts and reversals.

    python3 joined_world.py         the joined generator beside the two; the floor of `standin-parts`; both joined models and every
                                    invariant on its stream; W21, W23 and W24; five wrong programs on it

The generator is that of version 6. What a merchant sends is asked of version 7's `messages`; the places of the text that write a
clearing are read for it, and each place has to stand there once."""
import collections
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('approval-parts', 'year-change', 'stand-in', 'mid-year-rule')]
import joined_a
import parts_world
import standin_world
from joined_a import u

READ = [("        if not later(c, 4, app, a, x, (mer, code)):\n            n['clearings_beyond_range'] += 1\n",
         "        what, todo = messages(p, a, k, j, x, t, c)\n        n['approvals ' + what] += 1\n"
         "        for q, rank, y, part, more in todo:\n"
         "            if not later(q, 8 if rank == 7 else 4, app, part, a, y, more, (mer, code)):\n"
         "                n[('clearings' if rank == 4 else 'reversals') + '_beyond_range'] += 1\n"),
        ("        elif rank in (4, 7):\n",
         "        elif rank in (4, 8):\n            app, part, a, y, more, (mer, code) = e\n"
         "            kw = dict(issuer=1 + a % p['I'], merchant=mer, mcc=code)\n"
         "            push(PART(1 + a, app, y, t * 10**6, part, more, **kw) if rank == 4 else REVERSE(1 + a, app, y, t * 10**6, **kw))\n"
         "            n['clearings' if rank == 4 else 'reversals'] += 1\n        elif rank == 7:\n")]


def joined():
    text = open(standin_world.__file__, encoding='utf-8').read()
    for old, new in READ:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    mod = type(sys)('standin_world_joined')
    mod.__file__ = standin_world.__file__
    exec(compile(text, mod.__file__, 'exec'), mod.__dict__)
    mod.Model, mod.PART, mod.REVERSE, mod.messages = joined_a.Model, joined_a.PART, joined_a.REVERSE, parts_world.messages
    return mod


generate = joined().generate
standin_parts = {**standin_world.standin, **parts_world.PARTS, **dict(R=7, part_split=400, open=250, reversal=200)}
def properties(recs, par):
    """-> (the records that break W21, W23 or W24, the number of approvals with a flag)"""
    judge = type(parts_world.wrong)(parts_world.wrong.__code__, {**vars(parts_world), 'Model': joined_a.Model})
    bad, flagged = judge(recs, par)
    return bad + [(i, 'W21') for i in standin_world.w21({'timer': par['STANDIN_TIMER_MS']}, recs)], flagged


FLOOR = {1: 'advised before its first part, two steps or more post to it, no flag',
         2: 'one step takes the advice and the first part, and leaves it open',
         3: 'a step before the advice finds a partial reversal, and the hold is the rest after it',
         4: 'expires with something posted and no flag',
         5: 'a part posted before the advice on the day of the request, and the network refuses a later request of that day for its sum or number',
         '6a': 'ends with flags 1', '6b': 'ends with flags 5'}


def floor(p, made=None):
    """-> (counts, {situation of FLOOR: approvals by the network}, {flags at the end: approvals by the network})"""
    recs, par, n = made or generate(p)
    m, found, day = joined_a.Model(**par), {k: set() for k in FLOOR}, 86_400 * 10**9
    asked, steps, late, early, was = {}, collections.Counter(), {}, collections.defaultdict(set), {}
    refused = collections.Counter()
    for r in recs:
        kind, h, t = u(r, 20, 2) if r[22] == 1 else 0, u(r, 68, 4), u(r, 8, 8)
        if kind == 2:
            au = m.auth((h - m.P0) // m.N)
            total, count = au.standin_sum, au.standin_count
        got = m.push(r)
        if kind == 2 and got == 'code 6':
            asked[h] = t // day
        if kind == 2 and got == 'code 7':
            refused['requests'] += 1
            x, a = u(r, 24, 8), (h - m.P0) // m.N
            if x <= m.MAX and (total + x > m.DAY_SUM or count == m.DAY_COUNT):
                refused['for the sum or the number of the day'] += 1
                found[5] |= early[a, t // day]
        if r[22] == 0xFC:
            for h, d in asked.items():
                q, old = m.slot(h), was.get(h, (0, 0, 0))
                if q.posted > old[2]:
                    steps[h] += 1
                    if not old[2] and q.legs & 4:
                        late[h] = old[1] & 4                # advised by a step before the one that posts the first part
                        if not old[1] & 4 and q.state == 1:
                            found[2].add(h)
                    if not q.legs & 4 and t // day == d:    # the step at midnight ends the day
                        early[(h - m.P0) // m.N, d].add(h)
                if q.state == 1 and old[0] == 0 and old[1] & 32 and not old[1] & 4 and q.hold == q.request_amount - q.reversed_amount < q.request_amount:
                    found[3].add(h)
                was[h] = q.state, q.legs, q.posted
    flags = collections.Counter()
    for h in asked:
        q = m.slot(h)
        flags[q.flags] += 1
        found[1] |= {h} if late.get(h) and steps[h] > 1 and not q.flags else set()
        found[4] |= {h} if q.state == 4 and q.posted and not q.flags else set()
        found['6a'] |= {h} if q.flags == 1 else set()
        found['6b'] |= {h} if q.flags == 5 else set()
    out = {'records': len(recs), **dict(sorted(n.items())), 'approvals by the network': len(asked), 'refusals by the network': refused['requests'],
           'refusals by the network for the sum or the number of the day': refused['for the sum or the number of the day']}
    return out, {k: len(v) for k, v in found.items()}, dict(sorted(flags.items()))


def main():
    sw, pw = standin_world, parts_world
    none = {**sw.standin, **pw.PARTS, 'R': 7, 'part_split': 0, 'reversal': 0}
    six = generate(none)[0] == sw.generate(sw.standin)[0]   # WORLD-613
    quiet = generate({**sw.STANDIN, 'outage_permille': 0, 'slow_permille': 0, **pw.parts})[0]
    cut = [joined_a.seal(r[:80] + bytes(4) + r[84:]) if r[22] == 1 and r[20] in (2, 3) else r for r in quiet]
    seven = cut == pw.generate(pw.parts)[0]
    print('without parts and reversals the stream of `standin`:', six, '\nwithout silence the stream of `parts` but for the answer times:', seven)
    made = generate(standin_parts)
    out, found, flags = floor(standin_parts, made)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}, {FLOOR[k]}: {v}' for k, v in found.items()),
          f'approvals by the network by flags at the end: {flags}', sep='\n')
    bad, flagged = properties(*made[:2])
    others = flagged - sum(v for f, v in flags.items() if f)
    print('breaks W21, W23 or W24 at', bad, '\nother approvals with a flag:', others)
    print('sha256', hashlib.sha256(b''.join(made[0])).hexdigest())
    return six and seven and not bad and not others and set(flags) <= {0, 1, 5} and all(found.values())


if __name__ == '__main__':
    sys.exit(not main())
