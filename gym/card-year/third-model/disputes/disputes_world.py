"""The world generator of world-design.md at rules version 11 (its section 19) in Python, with model A in place of the oracle, to
choose and check the values of the named set `disputes` before any code is written.

    python3 -B disputes_world.py          version 11 without claims beside version 8 (the set `interest`); the disputes floor of
                                          `disputes`; that its stream is well formed (DISP-111, DISP-112)
    python3 -B disputes_world.py attacks  the mutation kinds 106 to 115 on it

It writes ingress bytes only, no manifest. What versions 1 to 8 bring is taken from ../interest/interest_world.py and
../approval-parts/parts_world.py, in which four places are changed: a part can be claimed, a payment can go missing, an account
that pays in full leaves out what is in dispute, and claims and verdicts are records of their own."""
import collections
import hashlib
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import disputes_a as da
import interest_world as iw
from interest_world import DAY, D, parts_world, put
from parts_a import seal, u

DISPUTES = dict(D=8, claimed=20, missing=2, verdicts=(4, 1, 3, 1, 1))
quiet = {**iw.bearing, **DISPUTES, 'R': 11, 'claimed': 0, 'missing': 0}
disputed = {**iw.bearing, **DISPUTES, 'R': 11, 'D': 40, 'claimed': 60, 'missing': 60, 'verdicts': (4, 2, 3, 1, 2)}


def changed():
    src = open(parts_world.__file__, encoding='utf-8').read().split("if __name__ == '__main__':")[0]
    for old, new in (
            ("push(OPENACC(1 + a, limit, cycle[a], ", "push(OPENRATE(1 + a, limit, cycle[a], rate(p, a), "),
            ("        x = {'full': b, ", "        b -= open_amounts(m, a) if how == 'full' else 0\n        x = {'full': b, "),
            ("        if x <= 0:\n", "        if how == 'full' and b > 0:\n            x = answer(p, a, closing, b, min(b, mi))\n        if x <= 0:\n"),
            ("        for i, v in enumerate([x // 2", "        r2 = D(s, 21, a, closing)\n        if r2.chance(p['missing']):\n"
             "            q = t + (1 + r2.below(10)) * DAY\n            if q < end:\n"
             "                heapq.heappush(heap, (q, 8, a, 4, 0, 0, x, t // DAY))\n            return\n        for i, v in enumerate([x // 2"),
            ("            count['clearings' if rank == 4 else 'reversals'] += 1\n",
             "            count['clearings' if rank == 4 else 'reversals'] += 1\n            r = D(s, 19, a, app - m.P0 - a * N, part)\n"
             "            if rank == 4 and r.chance(p['claimed']):\n                why, z, q = (1, 3)[r.below(2)], r.below(4), t + (1 + r.below(60)) * DAY\n"
             "                z = 1 + r.below(y) if z == 0 else y\n                if q < end:\n"
             "                    heapq.heappush(heap, (q, 8, a, why, app, part, z, t // DAY))\n"),
            ("        else:\n            push(LIMIT(", "        elif rank == 8:\n            _, _, a, why, app, part, x, seen = e\n            k = asked[a]\n"
             "            asked[a] += 1\n            assert k < p['D'], 'disputes_per_account'\n"
             "            g = sum(w.dom(q) == cycle[a] for q in range(p['start'], seen))\n"
             "            push(CLAIMED(1 + a, m.Q0 + a * p['D'] + k, app, x, seen, t * 10**6, why, part, g, seq=number()))\n            count['claims'] += 1\n"
             "            r = D(s, 20, a, k)\n            way, last = r.weighted(p['verdicts']), da.Model.resolve_by(t // DAY, cycle[a])\n"
             "            q = (last + 1) * DAY - r.below(2) if r.chance(p['edge']) else t + r.below(last - t // DAY + 1) * DAY\n"
             "            z = 1 + r.below(x)\n            if way < 4 and q < end:\n"
             "                heapq.heappush(heap, (q, 9, a, k, way, z if way == 1 else x))\n        elif rank == 9:\n            _, _, a, k, way, x = e\n"
             "            push(FOUND(1 + a, m.Q0 + a * p['D'] + k, (1, 1, 2, 3)[way], x, t * 10**6, seq=number()))\n            count['verdicts'] += 1\n"
             "        else:\n            push(LIMIT("),
            ("    m = Model(A=A, START_DAY=p['start']", "    asked = [0] * A\n    m = Model(D=p['D'], A=A, START_DAY=p['start']"),
            ("    par = dict(A=A, ", "    par = dict(D=p['D'], A=A, ")):
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    mod = type(sys)('world11')
    mod.__file__ = parts_world.__file__
    mod.__dict__.update(rate=iw.rate, answer=iw.answer, OPENRATE=da.OPENRATE, CLAIMED=da.CLAIMED, FOUND=da.FOUND, da=da, open_amounts=open_amounts)
    src = src.replace("import limit_world as w\n", "import limit_world as w\nfrom disputes_a import Model as Eleven\n")
    src = src.replace("    asked = [0] * A\n    m = Model(", "    asked = [0] * A\n    m = Eleven(")
    exec(compile(src, 'world11', 'exec'), mod.__dict__)
    return mod.generate


def open_amounts(m, a):                                     # in dispute on the last statement
    v = m.ledger(a).cycles_closed
    return sum(d.disputed for d in m.disputes(a) if d.state == da.OPENED and d.shown_on < v)


generate = changed()


def held(recs, par):
    """What a well-formed stream may not have, by the property it breaks: W3, W4, W29, W30."""
    m, bad, parts, claims, last = da.Model(**par), [], {}, {}, 0
    found = {}
    for i, r in enumerate(recs):
        kind = u(r, 20, 2) if r[22] == 1 else 0
        a, t = u(r, 64, 4) - 1, u(r, 8, 8)
        if kind == 4:
            parts.setdefault((u(r, 68, 4), r[80]), (u(r, 24, 8), t // DAY_NS))
        dead = len(m.dlq)
        m.push(r)
        if kind in (9, 10) and len(m.dlq) > dead:
            bad.append((i, 'W3'))
            continue
        if kind == 9:
            h, x, why, part, g, seen = u(r, 16, 4), u(r, 24, 8), r[72], r[73], r[74], u(r, 76, 4)
            if h in claims:
                bad.append((i, 'W4'))
                continue
            claims[h] = (i, t, x)
            y, day = parts.get((u(r, 68, 4), part), (0, 0)) if why != 4 else (99_999_999, seen)
            days = [q for q in range(par['START_DAY'], seen) if da.dom(q) == m.auth(a).cycle_day]
            if x > y or seen != day or g != len(days) or t // DAY_NS < seen:
                bad.append((i, 'W29'))
        if kind == 10:
            h = u(r, 16, 4)
            if h in found:
                bad.append((i, 'W4'))
            elif h not in claims or t < claims[h][1]:
                bad.append((i, 'W30'))
            found[h] = 1
    for h in claims:
        d = m.slot(h)
        if d.state > 6 or d.state and d.disputed != d.claim_amount:
            bad.append((claims[h][0], 'W29'))
    return bad, m


DAY_NS = da.DAY_NS


def floor(p):
    recs, par, count = generate(p)
    bad, m = held(recs, par)
    out, f = dict(count, records=len(recs), broken=bad[:5], most=max(len(m.disputes(a)) for a in range(m.A))), collections.Counter()
    feb = iw.day('2028-02-29') - par['START_DAY']
    for a in range(m.A):
        ds, v = m.disputes(a), m.ledger(a).cycles_closed
        st = [m.statement(a, c) for c in range(v)]
        by = collections.Counter(d.approval_slot for d in ds if d.approval_slot)
        for d in ds:
            f[f'1 state {d.state}'] += 1
            f['2 a late fee comes back'] += d.fee_credited > 0
            f['3 interest comes back'] += d.interest_credited > 0
            f['4 credited after two statements or more'] += d.credited > 0 and d.closed_cycle >= d.shown_on + 2
            f['5 denied, with grace at the notice'] += d.state == 4 and d.marks & 1
            f['6 a payment not credited, found so'] += d.reason == 4 and d.credited > 0
            f['7 a part that is not the first'] += d.part > 0
            f['8 two disputes of one purchase'] += by[d.approval_slot] > 1
            f['9 29 February between notice and last day'] += d.opened_on < feb <= d.resolve_on
            f['10 a verdict after the last day'] += d.state == 5 and d.verdict > 0
            f['11 a verdict on the last day'] += d.state in (2, 3, 4, 6) and par['START_DAY'] - 1 + d.verdict_s // 86_400 == par['START_DAY'] + d.resolve_on
        for c in range(1, v):
            b = da.Book(m, a)
            f['12 grace kept although an amount was withheld'] += bool(b.counts(c - 1)) and st[c].payments < st[c - 1].new_balance and not st[c].flags & 2
        f['13 an account in credit after a dispute'] += any(d.credited for d in ds) and m.ledger(a).posted_balance < 0
        f['14 a statement with IN_DISPUTE'] += sum(s.flags >> 2 & 1 for s in st)
    return out, f


def mutated(recs, par, kind, i):
    """Mutation kind 106 to 115 on the record at i -> records, or None when the record is no target."""
    recs, r, m = list(recs), recs[i], da.Model(**par)
    cat = u(r, 20, 2)
    if cat != (10 if kind in (113, 114, 115) else 9):
        return None
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    if kind == 106: recs.insert(after, r)
    if kind == 107: recs.insert(after, put(r, (24, 8, u(r, 24, 8) % 99_999_999 + 1)))
    if kind == 108: recs[i] = put(r, (16, 4, m.slot_count - 1 + 1 if u(r, 64, 4) == m.A else u(r, 16, 4) + m.D))
    if kind == 109: recs[i] = put(r, (72, 1, 2))
    if kind == 110:
        if r[72] == 4:
            return None
        recs[i] = put(r, (73, 1, 31))
    if kind == 111: recs[i] = put(r, (76, 4, u(r, 76, 4) + 1))
    if kind == 112:
        if r[72] == 4:
            return None
        recs[i] = put(r, (24, 8, 99_999_999))
    if kind == 113: recs.insert(after, put(r, (72, 1, r[72] % 3 + 1)))
    if kind == 114:
        j = next(j for j in range(len(recs)) if recs[j][22] == 1 and recs[j][20] == 9 and u(recs[j], 16, 4) == u(r, 16, 4))
        recs.insert(j, recs.pop(i))
    if kind == 115: del recs[i]
    return recs


def attacks(p, tries=5, kinds=range(106, 116)):
    recs, par, _ = generate(p)

    def played(recs):
        m = da.Model(**par)
        for r in recs:
            m.push(r)
        return m, [m.table()]
    m0, t0 = played(recs)
    for kind in kinds:
        seen, n = collections.Counter(), 0
        for i in range(len(recs)):
            out = mutated(recs, par, kind, i) if recs[i][22] == 1 else None
            if out is None or n == tries:
                continue
            n += 1
            bad, m = held(out, par)                         # the model after the last record
            seen['breaks ' + '+'.join(sorted({v for _, v in bad})) if bad else 'holds'] += 1
            a, b = m.table(), t0[-1]
            seen['last table as the base'] += a == b
            apart = [x for x in range(len(a)) if a[x] != b[x]] if a != b and len(a) == len(b) else []
            seen['but for legs of one slot'] += len(apart) == 1 and apart[0] == 64 * u(recs[i], 16, 4)
            seen['dead letters'] += len(m.dlq)
            d0, d = m0.slot(u(recs[i], 16, 4)), m.slot(u(recs[i], 16, 4))
            seen[f'state {d0.state} -> {d.state}, legs {d.legs}'] += 1
        print('kind', kind, n, 'targets', dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:2] == ['attacks']:                        # attacks [TRIES [KIND ...]]
        arg = [int(x) for x in sys.argv[2:]]
        sys.exit(attacks(disputed, *arg[:1], *([arg[1:]] if arg[1:] else [])))
    a, b = generate(quiet)[0], iw.generate(iw.bearing)[0]
    print('interest at version 11 without claims as at version 8:', a == b, len(a), 'records', flush=True)
    out, found = floor(disputed)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items(), key=lambda e: (int(e[0].split()[0]), e[0]))), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(disputed)[0])).hexdigest())
