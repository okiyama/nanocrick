"""Runs the two joined models of rules versions 1 to 7 against each other, the worked examples and the vectors. Standard library only.

python3 joined_check.py ruled      a part and a reversal before the advice, examples P24 and B19 of approval-parts-examples.md
python3 joined_check.py examples   every example of approval-parts-, stand-in-, year-change- and mid-year-rule-examples.md on both models
python3 joined_check.py raised     raises every number in the result tables of P24 and B19 by one, one at a time, and fails when a model
                                   does not notice one; ../approval-parts/parts_check.py raised does it for the other examples
python3 joined_check.py meet [N [FIRST]]  N streams of joined_streams.py: the addressed slot after every data record and the whole table
                                   after every control record, egress and dead letters at the end; every invariant at every CHECKPOINT;
                                   on both models a restart at every barrier, each life from the bytes of a table alone; what the
                                   streams hold, and fails when they lack one of the meetings that NEEDED names
python3 joined_check.py wrong [N]  the wrong programs of proof-design.md section 17.7 for P24 and B19, and three more: which example each
                                   breaks, in how many of N streams its outcome differs, and which invariants reject its tables there
python3 joined_check.py planted    one wrong field in a table with an approval by the network; one invariant has to name it, and no other
python3 joined_check.py versions [N]  each joined model beside its author's: versions 4 and 5, version 6, changed years, and version 7
                                   where every issuer is in time (all but AUTH.network_next); and LIFE-039, version 6 beside version 7
python3 joined_check.py write, vectors   writes ../approval-parts/vectors.json from the examples and seeded streams of version 7's author;
                                   both models against it
"""
import collections
import json
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('approval-parts', 'year-change', 'stand-in', 'mid-year-rule', 'approval-life')]
import check as life
import change_check as year
import joined_a
import joined_b
import joined_examples as ex
import joined_invariants as inv
import joined_streams as streams
import limit_check as five
import parts_check
import parts_streams
import standin_check as six
from joined_a import u

NAMES, STANDIN = year.NAMES, ex.STANDIN
params = lambda d: joined_b.Params(**{NAMES[k]: v for k, v in d.items()})
new_a = lambda d: joined_a.Model(**d)
new_b = lambda d: joined_b.Year(params(d))
BOTH = ('joined_a', new_a), ('joined_b', new_b)
table, lives, accepted = life.table, year.lives, year.accepted
VECTORS = os.path.join(HERE, '..', 'approval-parts', 'vectors.json')


# -- the worked examples: joined_examples.py ----------------------------------------------------------------------------
def ruled():
    ok = True
    for name, make in BOTH:
        for sec in ex.ruled():
            n, err = ex.parts.example(sec, make)
            ok &= not err
            print(name, sec.split('\n')[0], n, 'values', err[:6] or 'equal')
    return ok


def examples():
    ok = True
    for name, make in BOTH:
        for file, res in ex.played(make).items():
            for n, _, err in res:
                if err:
                    ok = False
                    print(name, file, n, err[:6])
            print(name, file, 'equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res), flush=True)
    return ok


def raised():
    ok = True
    for name, make in BOTH:
        n, silent = ex.parts.raised(make)
        ok &= n > 0 and not silent
        print(name, n, 'numbers of', ' and '.join(ex.RULED), 'raised by one,', len(silent), 'not noticed', silent[:10])
    return ok


# -- streams in which approvals by the network meet parts and reversals ---------------------------------------------------
def judged(d, recs, onto=None, regular=False):
    """{violated line: index of the first barrier that shows it}. onto: the table and the egress of this model are judged, with joined
    model A's bookkeeping."""
    m, old, bad = new_a(d), [], {}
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
            for v in inv.check(m, old[-3:], h, regular):
                bad.setdefault(v.split()[0], i)
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


NEEDED = (                                                  # what a set of streams has to hold, so that an empty one does not pass
    'network approvals', 'network: never advised', 'network: the advice twice',
    'network, a part before the advice', 'network, a part before the advice: that was not the final one',
    'network, a part before the advice: the advice comes later',
    'network, a part before the advice: a clean midnight CHECKPOINT comes first',
    'network, a part before the advice: a further part is posted (flags 5)',
    'network, a reversal before the advice', 'network, a reversal before the advice: of the whole amount',
    'network, a reversal before the advice: the advice comes later',
    'network, a reversal before the advice: a clean midnight CHECKPOINT comes first',
    'network: a part in the window of the advice', 'network: a reversal in the window of the advice',
    'network: a part after the advice', 'network: a reversal after the advice',
    'network: ends EXPIRED', 'network: ends REVERSED', 'network: ends with OVER_CLEARED', 'network: a part after the expiry',
    'a number of a part twice', 'a part for a purchase whose request never comes', 'the first part before its request',
    'CHECKPOINTs inside a day', 'a midnight TICK')


def tally(d, recs):
    """What a stream holds of the meetings, seen on joined model A."""
    m, n = new_a(d), collections.Counter()
    net, asked, advice, claims, back, was = {}, set(), {}, {}, {}, {}
    posted, waits, seen, step = {}, {}, set(), 0            # seen: at a clean CHECKPOINT of a midnight, not yet advised
    for r in recs:
        sent, closed = len(m.egress), m.slot(0).days_closed
        did = m.push(r)
        h, cat = u(r, 16, 4), u(r, 20, 2)
        if did == 'tick':
            step += 1
            midnight = m.slot(0).days_closed != closed
            n['a midnight TICK'] += midnight
            for k in range(m.P0, m.slot_count):
                q = m.slot(k)
                if q.response == 6 and q.legs & 5 == 1:
                    if was.get(k, 0) == 0 and q.state == 2:
                        posted[k] = q.legs & 8
                    if q.state == 0 and q.legs & 32:
                        waits[k] = q.reversed_amount >= q.request_amount
                was[k] = q.state
        elif did == 'checkpoint':
            clock = m.slot(0).last_settle_ns
            n['CHECKPOINTs'] += 1
            n['CHECKPOINTs inside a day'] += clock % (86_400 * 10**9) != 0
            n['CHECKPOINTs that are not clean'] += not m.clean
            if clock and clock % (86_400 * 10**9) == 0 and m.clean:
                seen |= {(k, 'a part') for k in posted if not m.slot(k).legs & 4}
                seen |= {(k, 'a reversal') for k in waits if not m.slot(k).legs & 4 and not m.slot(k).state}
        elif r[22] == 1 and not did.startswith('dead') and did != 'after-end':
            if cat == 2:
                asked.add(u(r, 68, 4))
                if len(m.egress) > sent:
                    net[u(r, 68, 4)] = u(r, 80, 4) > m.TIMER
            elif cat == 7:
                n['network: the advice twice'] += h in advice and net.get(h, False)
                advice.setdefault(h, step)
            elif cat == 4:
                if did == 'ignored':
                    n['a number of a part twice'] += 1
                else:
                    claims.setdefault(h, []).append((step, m.slot(h).legs & 1, m.slot(h).state))
            elif cat == 8:
                back.setdefault(h, []).append(step)
    n['network approvals'] = sum(net.values())
    n['issuer approvals'] = len(net) - n['network approvals']
    for _, what in seen:
        n[f'network, {what} before the advice: a clean midnight CHECKPOINT comes first'] += 1
    for k in posted:
        n['network, a part before the advice'] += 1
        n['network, a part before the advice: that was not the final one'] += not posted[k]
        n['network, a part before the advice: the advice comes later'] += k in advice
        n['network, a part before the advice: a further part is posted (flags 5)'] += m.slot(k).flags == 5
    for k in waits:
        n['network, a reversal before the advice'] += 1
        n['network, a reversal before the advice: of the whole amount'] += waits[k]
        n['network, a reversal before the advice: the advice comes later'] += k in advice
        n['network, a reversal before the advice: and a part is posted before it as well'] += k in posted
    for k, late in net.items():
        q = m.slot(k)
        kind = 'network' if late else 'issuer'
        n[f'{kind}: ends {("PENDING", "OPEN", "CLEARED", "DECLINED", "EXPIRED", "REVERSED")[q.state]}'] += 1
        n[f'{kind}: ends with OVER_CLEARED'] += q.flags >> 1 & 1
        n[f'{kind}: a part after the expiry'] += any(s == 4 for *_, s in claims.get(k, []))
        if late:
            at = advice.get(k)
            n['network: never advised'] += at is None
            n['network: never advised, and a part or a reversal'] += at is None and (k in claims or k in back)
            for what, steps in (('a part', [s for s, *_ in claims.get(k, [])]), ('a reversal', back.get(k, []))):
                n[f'network: {what} in the window of the advice'] += at in steps
                n[f'network: {what} after the advice'] += at is not None and any(s > at for s in steps)
    for k, got in claims.items():
        n['a part for a purchase whose request never comes'] += k not in asked and not m.slot(k).legs & 1
        n['the first part before its request'] += not got[0][1] and m.slot(k).legs & 1
    n['records'], n['dead letters'] = len(recs), len(m.dlq)
    return +n


def meet(n, first=0):
    diffs, bad, seen, holds = [], [], collections.Counter(), collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        at = life.differ(new_a(d), new_b(d), recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, *v) for v in judged(d, recs, regular=streams.is_regular(seed)).items()]
        stops = accepted(recs)
        whole = lives(new_a, d, recs)
        for name, make in BOTH:
            if lives(make, d, recs, stops) != whole:
                bad.append((seed, name, 'a restart at every barrier'))
        got = tally(d, recs)
        seen.update(got)
        holds.update(got.keys())
        if (seed + 1 - first) % 20 == 0:
            print(seed + 1 - first, len(diffs), len(bad), diffs[:3], bad[:3], flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v} (in {holds[k]} streams)' for k, v in sorted(seen.items())), sep='\n')
    lacking = [k for k in NEEDED if not seen[k]]
    print('meetings that no stream holds:', lacking or 'none')
    return not diffs and not bad and not lacking


# -- wrong programs on model B ----------------------------------------------------------------------------------------------
def waiting(c, h):
    """An approval by the network with its record leg, PENDING and not advised, as the step finds it."""
    return c.R >= 7 and c.g(h, 49, 1) == 6 and not c.g(h, 48, 1) and c.g(h, 0, 1) & 5 == 1


class OpensAtPart(joined_b.Card):
    def settle(self, a, h, now, closes_day):
        opens = waiting(self, h) and self.g(h, 16, 4)
        if opens:
            self.bits(h, 4)
        super().settle(a, h, now, closes_day)
        if opens:
            self.s(h, 0, 1, self.g(h, 0, 1) & ~4)


class PostsAndWaits(joined_b.Card):
    def settle(self, a, h, now, closes_day):
        waits = waiting(self, h)
        super().settle(a, h, now, closes_day)
        if waits and self.g(h, 48, 1) == 2:
            self.s(h, 48, 1, 0)
            self.s(h, 50, 1, 0)
            self.s(h, 60, 4, 0)


class ReversedAtOnce(joined_b.Card):
    def settle(self, a, h, now, closes_day):
        ends = waiting(self, h) and not self.g(h, 16, 4) and self.g(h, 28, 4) >= self.g(h, 4, 4)
        super().settle(a, h, now, closes_day)
        if ends:
            self.s(h, 48, 1, 5)
            self.s(h, 60, 4, now)


class HoldsWithTheAdvice(joined_b.Card):
    def settle(self, a, h, now, closes_day):
        if self.R >= 7 and self.g(h, 49, 1) == 6 and self.g(h, 48, 1) == 2 and self.g(h, 50, 1) == 1 and self.g(h, 0, 1) & 13 == 5:
            self.s(h, 48, 1, 0)
            self.s(h, 50, 1, 0)
        super().settle(a, h, now, closes_day)


class PartWaits(joined_b.Card):
    def settle(self, a, h, now, closes_day):
        if not waiting(self, h):
            super().settle(a, h, now, closes_day)


class GivesTheCountBack(joined_b.Card):
    def record(self, h, ts, val, merchant, mcc):
        before = self.g(h, 28, 4)
        super().record(h, ts, val, merchant, mcc)
        au, i = 1 + (h - self.ap0) // self.p.n, (h - self.ap0) % self.p.n
        i -= self.g(au, 2, 2)
        yes = self.g(h, 49, 1) == 6 or 0 <= i < 16 and self.g(au, 16, 8) >> 4 * i & 15 == 6
        asked = self.g(h, 4, 4)
        if self.held and self.held[2] == 8 and yes and before < asked <= self.g(h, 28, 4) and self.g(au, 38, 1) and self.g(au, 32, 4) >= asked:
            self.add(au, 32, 4, -asked)
            self.add(au, 38, 1, -1)


WRONG = [  # the first three are rows of proof-design.md section 17.7
    ('a part before the advice opens the approval and holds the rest', OpensAtPart, 'P24'),
    ('a part before the advice is posted and leaves the approval PENDING', PostsAndWaits, 'P24'),
    ('a reversal before the advice ends the approval as REVERSED at once', ReversedAtOnce, 'B19'),
    ('the advice after the part makes a hold for the rest', HoldsWithTheAdvice, 'P24'),
    ('a part waits for the advice', PartWaits, 'P24'),
    ('a full reversal gives the network its count and its sum back', GivesTheCountBack, 'B19')]


def program(card):
    kind = type('Year', (joined_b.Year,), {'card': card})
    return lambda d: kind(params(d))


def wrong(n):
    cases, ok = [streams.make(s) for s in range(n)], True
    right = [lives(new_a, d, recs)[:4] for d, recs in cases]
    for what, card, name in WRONG:
        make, found, unseen, shown = program(card), collections.Counter(), 0, 0
        for seed, ((d, recs), r) in enumerate(zip(cases, right)):
            if lives(make, d, recs)[:4] != r:
                shown += 1
                got = judged(d, recs, onto=make, regular=streams.is_regular(seed))
                found.update(got.keys())
                unseen += not got
        here = {s.split(':')[0]: s for s in ex.ruled()}
        breaks = [k for k, s in here.items() if ex.broken(s, make)]
        par, evs, _ = ex.parts.records(here[name])
        mine = judged(par, [e[0] for e in evs], onto=make, regular=True)
        ok &= name in breaks and shown > 0
        print(f'{what}: breaks {" ".join(breaks) or "no example"}; differs in {shown} of {n} streams, an invariant reports {shown - unseen} of them: '
              f'{", ".join(f"{k} {v}" for k, v in found.most_common()) or "none"}; on {name}: {", ".join(sorted(mine)) or "silent"}', flush=True)
    return ok


# -- planted images -----------------------------------------------------------------------------------------------------------
def over(final=0):
    """A purchase of 100 that the network approves, cleared with 150 before its advice, up to the midnight CHECKPOINT."""
    d = dict(ex.parts.BASE)
    m = new_a(d)
    H = 3_600 * 10**9
    leg = lambda make, t, x, **k: make(1, m.P0, x, m.START_NS + t * H, **k)
    return d, [joined_a.OPENACC(1, 50_000, 28, m.START_NS - H), joined_a.TICK(m.START_NS), leg(joined_a.DECIDE, 1, 100, answer_ms=joined_a.NEVER),
               leg(joined_a.RECORD, 1, 100, answer_ms=joined_a.NEVER), leg(joined_a.PART, 2, 150, more=final), joined_a.TICK(m.START_NS + 24 * H),
               joined_a.CHECKPOINT(1)]


OPENED = {(7, 48, 1): 1, (7, 50, 1): 0, (7, 52, 4): 18_000, (3, 8, 8): 18_000, (1, 8, 8): 20_000}
PLANTED = [                                                 # example, epoch, (slot, offset, length): value, the line that has to be named
    ('P24', 3, OPENED, 'V8'),                               # open with the rest held, and nobody told the issuer
    ('P24', 3, {(7, 48, 1): 0, (7, 50, 1): 0}, 'V9'),
    ('B19', 2, {(7, 48, 1): 5}, 'VP2'),
    ('B19', 2, {(7, 48, 1): 4}, 'V28'),
    ('B19', 3, {(7, 48, 1): 0}, 'V16'),
    ('B19', 3, {(7, 0, 1): 33}, 'VP2'),
    ('P24', 3, {(7, 0, 1): 67}, 'LIFE-056'),
    ('over', 1, {(7, 50, 1): 2}, 'V11')]


def planted():
    ok = True
    for name, epoch, edits, want in PLANTED:
        if name == 'over':
            d, recs = over()
        else:
            d, evs, _ = ex.parts.records(next(s for s in ex.ruled() if s.startswith(name)))
            recs = [e[0] for e in evs]
        m = new_a(d)
        for r in recs:
            m.push(r)
            if r[22] == 0xFF and u(r, 0, 8) == epoch:
                break
        right = inv.check(m)
        for (slot, off, size), v in edits.items():
            m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({v.split()[0] for v in inv.check(m)})
        ok &= not right and got == [want]
        print(name, 'epoch', epoch, edits, 'right:', right or 'silent', 'planted:', *got, 'wanted:', want)
    return ok


# -- each joined model beside its author's -----------------------------------------------------------------------------------
def blind(t, d):
    """A table without AUTH.network_next."""
    t = bytearray(t)
    for h in range(1, d['A'] + 1):
        t[64 * h + 36:64 * h + 38] = bytes(2)
    return bytes(t)


def like_six(t, first):
    """A table without `parts` and without bit 3 of `legs`, the two that LIFE-039 leaves open."""
    t = bytearray(t)
    for at in range(64 * first, len(t), 64):
        t[at] &= ~8
        t[at + 24:at + 28] = bytes(4)
    return bytes(t)


def beside(x, y, recs, view):
    """Whether two models have the same outputs and, seen through view, the same table after every control record."""
    for r in recs:
        x.push(r), y.push(r)
        if r[22] != 1 and view(table(x)) != view(table(y)):
            return False
    return (view(table(x)), x.egress, x.dlq) == (view(table(y)), y.egress, y.dlq)


def in_time(recs):
    """A stream of version 7 without what only stand-in knows: no ADVICE and no request with an answer time."""
    return [r for r in recs if not (r[22] == 1 and (u(r, 20, 2) == 7 or u(r, 20, 2) in (2, 3) and any(r[80:84])))]


def versions(n):
    bad, seen = [], collections.Counter()
    same = lambda t: t
    for seed in range(n):
        for what, (d, recs), old in (('versions 1 to 5', five.limit_streams.make(seed), (five.new_a, five.new_b)),
                                     ('version 6', six.streams.make(seed), (six.new_a, six.new_b)),
                                     ('changed years', year.streams.make(seed), (year.new_a, year.new_b)),
                                     ('version 7, every issuer in time', parts_streams.make(seed), (parts_check.new_a, parts_check.new_b))):
            seven = what.startswith('version 7')
            recs = in_time(recs) if seven else recs
            seen[what] += 1
            for (name, make), theirs in zip(BOTH, old):
                if not beside(make(d), theirs(d), recs, (lambda t: blind(t, d)) if seven else same):
                    bad.append((what, seed, name))
        d, recs = six.streams.make(seed)                    # LIFE-039
        d = {**d, 'R': 7}
        m, within = new_a(d), True
        for r in recs:
            within &= m.push(r) not in ('applied', 'ignored') or r[22] != 1 or u(r, 20, 2) != 8 and (u(r, 20, 2) != 4 or not any(r[80:82]))
        if within:
            seen['LIFE-039, version 6 beside version 7'] += 1
            seen['LIFE-039, with an approval by the network'] += any(m.slot(h).response == 6 for h in range(m.P0, m.slot_count))
            for name, make in BOTH:
                if not beside(make({**d, 'R': 6}), make(d), recs, lambda t: like_six(t, m.P0)):
                    bad.append(('LIFE-039', seed, name))
        else:
            seen['outside the premise of LIFE-039, not compared'] += 1
    print(*(f'{k}: {v} streams' for k, v in seen.items()), sep='\n')
    print(len(bad), 'differences', bad[:10])
    return not bad


# -- vectors -------------------------------------------------------------------------------------------------------------------
def pool():
    """The examples of version 7 that are streams, then 114 seeded streams and ten at the edges of the range, cut to 300 records."""
    for sec in ex.parts.sections():
        got = ex.parts.records(sec)
        if got:
            yield sec.split(':')[0], got[0], [e[0] for e in got[1]]
    for seed in range(114):
        kind, made = ('regular', parts_streams.regular) if seed % 10 == 9 else ('mixed', parts_streams.make)
        d, recs = made(seed)
        yield f'{kind} {seed}', {**d, **STANDIN}, recs[:300]
    for seed in range(10):
        d, recs = parts_streams.edges(seed)
        yield f'edges {seed}', {**d, **STANDIN}, recs[:300]


def packed(name, d, recs, make):
    return five.pack(ex.parts.five.play(make, d, recs, [(d['R'], None)]), recs, d, name)


HEAD = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
        'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole '
        'records. Synthetic data. In P24 and B19 the network answers for a late issuer.')


def write():
    out = []
    for name, d, recs in pool():
        got = [packed(name, d, recs, make) for _, make in BOTH]
        assert got[0] == got[1], name
        out.append(got[0])
    with open(VECTORS, 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(HEAD) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(VECTORS, encoding='utf-8'))['vectors']
    bad, seen = [], collections.Counter()
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        bad += [(v['name'], name) for name, make in BOTH if packed(v['name'], d, recs, make) != v]
        first = joined_a.Model(**d).P0
        seen[f"version {d['R']}"] += 1
        seen['with an approval by the network'] += any(int(k) >= first and s[98:100] == '06' for k, s in v['slots'].items())
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad and len(vs) > 0


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['meet'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'ruled': ruled, 'examples': examples, 'raised': raised, 'meet': lambda: meet(*(arg or [200])), 'wrong': lambda: wrong(*(arg or [200])),
          'planted': planted, 'versions': lambda: versions(*(arg or [100])), 'write': write, 'vectors': vectors}[cmd]()
    sys.exit(not ok)
