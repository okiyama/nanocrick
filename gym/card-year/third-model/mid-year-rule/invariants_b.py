"""V26 to V30 (INV-039 to INV-043)."""
from model_b import Card, u


def v26_28(card, table=None):
    t = Card.__new__(Card)
    t.__dict__.update(card.__dict__)
    if table is not None:
        t.table = bytearray(table)
    bad = set()
    if t.R < 4:
        return bad
    for a in range(t.A):
        s = t.auth(a)
        lim, cnt, nxt = t.g(s, 40, 2), t.g(s, 42, 2), t.g(s, 44, 2)
        if lim == 0 and (cnt or nxt):
            bad.add('V26')
        if not (cnt <= lim and cnt <= nxt and nxt <= t.g(s, 4, 2)):
            bad.add('V27')
        wb, log = t.g(s, 2, 2), t.g(s, 16, 8)
        ns = [n for n in range(t.N) if t.g(t.appr(a, n), 49, 1) == 5]
        ns += [wb + i for i in range(16) if (log >> 4 * i) & 15 == 5]
        for n in ns:
            if not (lim and t.g(s, 0, 1) == 1 and n < nxt):
                bad.add('V28')
    return bad


def check_stream(params, records):
    """V26 to V30 at every barrier of the stream."""
    card = Card(**params)
    bad = set()
    state = {a: dict(limit=0, high=-1, count=0) for a in range(card.A)}
    earlier = []
    for r in records:
        closed = [card.g(card.ledger(a), 24, 2) for a in range(card.A)]
        out = card.push(r)
        if out[0] == 'effective':
            for a in range(card.A):
                if card.g(card.ledger(a), 24, 2) != closed[a]:
                    state[a]['count'] = 0
        elif r[22] == 1 and out[0] != 'dlq' and card.R >= 4:
            a = u(r, 16, 4) - 1
            if u(r, 20, 2) == 6:
                state[a]['limit'] = state[a]['limit'] or u(r, 24, 8)
            elif u(r, 20, 2) == 2 and state[a]['limit']:
                n = (u(r, 68, 4) - card.appr(0, 0)) % card.N
                if n > state[a]['high']:
                    state[a]['high'] = n
                    state[a]['count'] += 1
        elif out[0] == 'barrier' and card.R >= 4:
            bad |= v26_28(card)
            for a in range(card.A):
                s, L = card.auth(a), card.ledger(a)
                now = (card.g(s, 40, 2), card.g(s, 42, 2), card.g(s, 44, 2), card.g(L, 24, 2))
                for before in earlier:
                    b = before[a]
                    if (b[0] and now[0] != b[0]) or now[2] < b[2] or (now[3] == b[3] and now[1] < b[1]):
                        bad.add('V29')
                st = state[a]
                if now[:3] != (st['limit'], min(st['limit'], st['count']), st['high'] + 1):
                    bad.add('V30')
            earlier.append([(card.g(card.auth(a), 40, 2), card.g(card.auth(a), 42, 2),
                             card.g(card.auth(a), 44, 2), card.g(card.ledger(a), 24, 2)) for a in range(card.A)])
    return bad
