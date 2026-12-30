"""The world generator of world-design.md at rules version 19 (its section 17) in Python, with model A in place of the oracle, to
choose and check the values of the named set `acquirers` before any code is written.

    python3 acquirers_world.py          the stream beside that of version 9; the acquirer floor; the property W25
    python3 acquirers_world.py judged   version 19 beside version 9 on the set; the invariants at every barrier
    python3 acquirers_world.py attacks  the mutation kinds 80 to 89 on it

The generator draws nothing for a bank, so the stream is the one of ../refunds/refunds_world.py with a number put into its records."""
import collections
import hashlib
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_world as nine
import acquirers_check as check
from acquirers_a import AT, Model, crc, u, via

KINDS = 2, 3, 4, 8, 11
acquirer_set = dict(nine.refund_set, R=19, acquirers=3)


def generate(p):
    recs, par, count = nine.generate(dict(p, R=9))
    return [via(r, Q=p['acquirers'], merchant=u(r, 72, 4)) if r[22] == 1 and r[20] in KINDS else r for r in recs], dict(par, R=19, Q=p['acquirers']), count


def played(recs, par):
    m, nets, banks, days = Model(**par), collections.Counter(), {}, collections.defaultdict(set)
    for r in recs:
        m.push(r)
        if r[22] == 0xFC:
            for h, s in m.slots.items():
                if m.kind(h) == 'APPROVAL' and s.posted != banks.get(h, 0):
                    days[h].add(u(r, 8, 8) // (86_400 * 10**9))
                    banks[h] = s.posted
        if r[22] == 0xFF:
            for q in range(1, m.Q + 1):
                nets['an acquirer whose last closed day has a net below 0'] += m.acquirer(q).last_net < 0
                nets['an acquirer whose position is not the net of its last day'] += m.acquirer(q).position != m.acquirer(q).last_net
    return m, nets, days


def wrong(recs, par):
    """The positions at which W25 is broken."""
    return [i for i, r in enumerate(recs) if r[22] == 1 and r[20] in KINDS and u(r, AT, 2) != 1 + u(r, 72, 4) % par['Q']]


def approvals(m):
    return {h: s for h, s in m.slots.items() if m.kind(h) == 'APPROVAL'}


def floor(recs, par):
    m, f, days = played(recs, par)
    for q in range(1, m.Q + 1):
        f[f'approvals owed to acquirer {q}'] = sum(s.acquirer == q for s in approvals(m).values())
        f[f'refunds booked to acquirer {q}'] = sum(m.bank_of(r.merchant) == q for a in range(m.A) for r in m.credited(a))
    f['approvals posted on two days'] = sum(len(d) > 1 for d in days.values())
    f['approvals owed to the unassigned bank'] = sum(s.acquirer == m.Q + 1 for s in approvals(m).values())
    f['refunds marked'] = sum(r.wrong_bank for a in range(m.A) for r in m.credited(a))
    f['requests with code 4'] = sum(s.response == 4 for s in approvals(m).values())
    return m, f


def put(r, *edits):
    r = bytearray(r)
    for off, n, v in edits:
        r[off:off + n] = v.to_bytes(n, 'little')
    r[40:44] = bytes(4)
    r[40:44] = crc(bytes(r)).to_bytes(4, 'little')
    return bytes(r)


def mutated(recs, par, kind, i, merchants, v=0):
    """Mutation kind 80 to 89 on the record at i, with the draw v -> records, or None when the record is no target."""
    m, recs, r = Model(**par), list(recs), recs[i]
    cat, mer = r[20], u(r, 72, 4)
    right = m.bank_of(mer)
    v %= m.Q + 1
    astray = put(r, (AT, 2, v if v < right else v + 1))
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    if kind in (80, 81, 88):
        if cat != 2:
            return None
        assert recs[i + 1][20] == 3
        if kind == 80: recs[i] = astray
        if kind in (80, 81): recs[i + 1] = put(recs[i + 1], (AT, 2, v if v < right else v + 1))
        if kind == 88:
            if not any(s[22] == 1 and s[20] == 4 and u(s, 68, 4) == u(r, 68, 4) for s in recs):
                return None
            del recs[i + 1]
        return recs
    if cat != {82: 4, 83: 4, 84: 4, 85: 8, 86: 11, 87: 11, 89: 11}[kind]:
        return None
    if kind in (82, 85, 86): recs[i] = astray
    if kind == 83:
        recs.insert(after, r)
        recs[i] = astray
    if kind == 84:
        other = (mer + 1) % merchants
        if m.bank_of(other) == right:
            return None
        recs[i] = put(r, (72, 4, other), (AT, 2, m.bank_of(other)))
    if kind == 87: recs.insert(after, astray)
    if kind == 89: recs[i] = put(r, (16, 4, m.Y0 + v % (m.I + m.Q + 1)))
    return recs


def taken(recs, par):
    m = Model(**par)
    for r in recs:
        m.push(r)
    return m


def attacks(p, tries=3):
    recs, par, _ = generate(p)
    m0 = taken(recs, par)
    img = lambda m: {h: bytes(s.b) for h, s in m.slots.items() if any(s.b)}
    for kind in range(80, 90):
        seen, n = collections.Counter(), 0
        want = 2 if kind in (80, 81, 88) else {85: 8, 86: 11, 87: 11, 89: 11}.get(kind, 4)
        for i in [i for i, r in enumerate(recs) if r[22] == 1 and r[20] == want][5::11]:
            out = mutated(recs, par, kind, i, p['M'], v=n)
            if out is None:
                continue
            m = taken(out, par)
            a, b = img(m0), img(m)
            seen['W25 broken' if wrong(out, par) else 'W25 holds'] += 1
            seen['table as the base'] += a == b
            seen['dead letters'] += len(m.dlq)
            seen['more code 4'] += sum(s.response == 4 for s in approvals(m).values()) - sum(s.response == 4 for s in approvals(m0).values())
            seen['more marked'] += sum(r.wrong_bank for c in range(m.A) for r in m.credited(c))
            seen['unassigned position'] += m.acquirer(m.Q + 1).position > 0
            seen['approvals owed to the unassigned bank'] += sum(s.acquirer == m.Q + 1 for s in approvals(m).values())
            seen['posted for the approval as in the base'] += (lambda h: not h or m.slot(h).posted == m0.slot(h).posted)(u(recs[i], 68, 4))
            seen['slots that differ: ' + ' '.join(sorted({m.kind(h) for h in a.keys() | b.keys() if a.get(h) != b.get(h)}))] += 1
            n += 1
            if n == tries:
                break
        print('kind', kind, n, 'targets', dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(acquirer_set))
    recs, par, count = generate(acquirer_set)
    if sys.argv[1:] == ['judged']:
        beside, bad = check.beside_nine(par, recs), check.judged(par, recs)
        print('version 19 beside version 9:', beside, ' invariants violated:', bad or 'none')
        sys.exit(bool(bad))
    old = nine.generate(dict(acquirer_set, R=9))[0]
    bare = lambda r: r[:40] + bytes(4) + r[44:AT] + bytes(2) + r[AT + 2:]
    print('the stream of version 9 but for the bank and the CRC:', [bare(r) for r in recs] == [bare(r) for r in old], len(recs), 'records')
    m, f = floor(recs, par)
    print(*(f'{k}: {v}' for k, v in count.items()), *(f'floor {k}: {v}' for k, v in sorted(f.items())), sep='\n')
    print('W25 broken:', wrong(recs, par)[:5], ' dead letters', len(m.dlq))
    print('positions', [m.issuer(i).position for i in range(1, m.I + 1)], [m.acquirer(q).position for q in range(1, m.Q + 2)])
    print('sha256', hashlib.sha256(b''.join(recs)).hexdigest())
