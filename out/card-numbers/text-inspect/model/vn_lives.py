"""The author's own misreadings, streams and invariants, but judged with what his judge leaves out: a kill after every accepted CHECKPOINT (the next life finds the
file as the next barrier will leave it and half an entry behind that).  And three checks that I propose:
P1 no accepted creation has a number of a wrong form, and none is a dead letter with reason 11 whose number and other conditions (judged by model A) are right; P2 a dead letter that the host refused is the record as it came;
P3 a start counts: entries (length / 32) = accounts with status 1 + credential words that are not 0."""
import sys, collections
K = '/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/tree/gym/card-year/third-model/card-numbers/'; sys.path[:0] = [K]
import numbers_check as c, numbers_a, numbers_invariants as inv
from numbers_a import u, make_number
def judged(d, recs, make):
    m, bad, h, earlier = c.new_a(d), set(), inv.History(), None
    good = c.d_ok(recs); whole = c.run(make, d, recs)[1]; stops = {s: i for i, s in enumerate(good)}; o = make(d)
    for i, r in enumerate(recs):
        ended = m.ended; km = len(m.dlq); m.push(r); k = len(o.dlq); host = m.host(r) if r[22] == 1 and not ended else 0; o.push(r); dead = o.dlq[-1] if len(o.dlq) > k else None
        h.feed(i, r, dead, ended); kind = u(r, 20, 2)
        if r[22] == 1 and not ended and host and dead and dead[:45] + dead[48:] != r[:45] + r[48:]: bad.add('P2')
        if r[22] == 1 and not ended and not host and kind in (1, 12):
            s, v = u(r, 16, 4), u(r, 32, 8); cl = v // 10**14 % 10
            form = 1 <= s <= m.A and cl in ((0,) if kind == 1 else (1, 2, 3)) and v == make_number(cl, 1 + (s - 1) % m.I, v // 10 % 10**8)
            if (dead is None and not form) or (dead is not None and u(dead, 46, 2) == 11 and form and len(m.dlq) == km): bad.add('P1')
        if i in stops:
            t, keep = c.table(o), {k: bytes(s.b) for k, s in m.slots.items()}
            for k in range(m.slot_count): m.slot(k).b[:] = t[64 * k:64 * k + 64]
            disk = o.disk[:o.committed]; bad.update(x.split()[0] for x in inv.check(m, disk, i, h, o.egress, earlier)); earlier = disk
            n = sum((m.auth(a).status == 1) + sum(getattr(m.auth(a), w) != 0 for w in ('token_1', 'token_2', 'card_word')) for a in range(m.A))
            if n * 32 != len(disk): bad.add('P3')
            for k, s in m.slots.items(): s.b[:] = keep.get(k, bytes(64))
            j = stops[i] + 1; nxt = whole[good[j]] if j < len(good) else disk
            eg, dl = o.egress, o.dlq; o = make(d); o.load(t, u(r, 0, 8), nxt + b'\7' * 17, len(disk), i + 1); o.egress, o.dlq = eg, dl
    return bad
cases = [c.kills.aimed(), c.kills.forms(), *((d, r[:250]) for d, r in map(c.streams.make, range(10)))]; cases = [x for x in cases if x[0]['R'] == 21]
print('right program', [sorted(judged(d, r, c.new_b)) for d, r in cases], flush=True)
right = [c.outcome(c.new_b, d, r) for d, r in cases]
S = ("own slot", 'damaged request', 'judged on the record', 'check digit', 'version 12 computes', 'is a token', 'file is not cut', 'last entry', 'empty list', 'free after', 'binds it after', 'short file', 'missing file', 'checksum is not', 'last four bytes')
for what, *pairs in c.W:
    if not any(s in what for s in S): continue
    make = lambda d, mod=c.planted_module(pairs): c.new_b(d, mod); seen = collections.Counter(); n = 0
    for x, w in zip(cases, right):
        if c.outcome(make, *x) == w: continue
        n += 1
        try: seen.update(judged(*x, make) or ['silent'])
        except c.STOPS: seen['stops'] += 1
        except Exception as e: seen[type(e).__name__] += 1
    print(what, '-', n, 'streams:', dict(seen), flush=True)
