"""Compares changes_a and changes_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 changes_check.py compare [N [FIRST]]  N mixed, N // 4 regular and N // 4 streams of cuts: the addressed slot after every data record, the
                                 table after every control record, the outputs at the end; the invariants at every CHECKPOINT;
                                 a restart after every barrier, and after one (four of them sampled), from the bytes of the table
                                 alone; version 7 beside version 24, equal wherever the premise of CHANGE-044 holds; the streams
                                 counted by what is hard in them
python3 changes_check.py order [N]  CHANGE-045: the changes of N streams at other places in the stream; wherever no change is refused,
                                 both models leave the same limits at the last barrier
python3 changes_check.py misreadings [N]  wrong readings planted in changes_b.py: in how many of the first streams of N each
                                 shows, up to 8, which invariants reject the wrong tables there, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 changes_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/account-changes-examples.md
python3 changes_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 changes_check.py payouts [N]  payouts made in streams with cuts: both models give the same, and none uses a limit that ended
                                 before its hold was approved
python3 changes_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 changes_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import multiprocessing
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_check as seven                                 # the comparison tools of versions 4, 5 and 7
import changes_a
import changes_b
import changes_examples as ex
import changes_invariants as inv
import changes_streams
from changes_a import Change, u

life, five = seven.life, seven.five
NAMES = {**life.NAMES, 'Q': 'q'}
params = lambda d, mod=changes_b: mod.Params(**{NAMES[k]: v for k, v in d.items()})
new_a = lambda d, mod=changes_a: mod.Model(**d)
new_b = lambda d, mod=changes_b: mod.Card(params(d, mod))
table, lives = five.table, seven.lives
ex.models(changes_b, lambda d: changes_b.slots_of(params(d)) is not None)


def judged(d, recs, onto=None):
    """Violated lines at every barrier. onto: the table of this model is judged, with model A's bookkeeping."""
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
            bad.update(v.split()[0] for v in inv.check(m, old[-3:], h))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


def premise(d, recs):
    """CHANGE-044: no data record names a CHANGE slot, and version 24 accepts no LIMIT_SET of 65,535."""
    m = new_a(d)
    for r in recs:
        did = m.push(r)
        if r[22] == 1 and did != 'after-end' and (m.G0 <= u(r, 16, 4) < m.slot_count or u(r, 20, 2) == 6 and u(r, 24, 8) == 65_535 and not did.startswith('dead')):
            return False
    return True


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *changes_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *changes_streams.regular(seed)
    for seed in range(first, first + n // 4):
        yield f'cuts {seed}', *changes_streams.cuts(seed)


def look(seen, d, recs):
    """Counts what is hard in a stream of version 24, on model A."""
    m, bound = new_a(d), {}
    last = {}
    for r in recs:
        cat = u(r, 20, 2) if r[22] == 1 else 0
        if cat == 2 and 1 <= u(r, 64, 4) <= m.A:
            a, x = u(r, 64, 4) - 1, u(r, 24, 8)
            s = m.auth(a)
            waiting = any(m.change(a, j).legs & 1 and not m.change(a, j).state for j in range(m.Q))
            n, eg, left, seen_to = len(m.egress), m.egress, s.open_to_buy - s.holds_window, s.window_next
            limit, old = s.request_limit, last.get(a)
        did = m.push(r)
        if cat == 21 and not did.startswith('dead'):
            seen['numbered changes'] += 1
            seen['records for a place that has one'] += did == 'ignored' or m.slot(u(r, 16, 4)).b[0] == 3
        if cat == 2 and did.startswith('code'):
            code = int(did[5:])
            if code in (1, 2) and old is not None:
                seen['approved, and declined under the credit limit before'] += code == 1 and x > left + old
                seen['declined, and approved under the credit limit before'] += code == 2 and x <= left + old
            seen['decided while a change waits'] += waiting
            seen['approved without a limit, overtaken by a higher number'] += code == 1 and limit == 65_535 and (u(r, 68, 4) - m.P0) % m.N < seen_to
            seen['declined with the count above the limit'] += code == 5 and s.cycle_requests > s.request_limit
        if did == 'tick':
            for a in range(m.A):
                new = [m.change(a, j) for j in range(m.Q) if bytes(m.change(a, j).b[48:49]) != bound.get((a, j), b'\0')]
                bound.update({(a, j): bytes(m.change(a, j).b[48:49]) for j in range(m.Q)})
                for p in new:
                    seen['state %d, kind %d' % (p.state, p.kind)] += 1
                    if p.state == 1 and p.kind == 1:
                        last[a] = p.old_value - p.value     # what the limit before leaves more
                        led = m.ledger(a)
                        seen['cuts below what is owed and held'] += p.value < p.old_value and m.auth(a).open_to_buy < 0
                        seen['cuts of an account in credit with a hold'] += p.value < p.old_value and led.posted_balance < 0 < p.held_before
    for a in range(m.A):
        seen['accounts whose last place is used'] += m.Q > 0 and m.change(a, m.Q - 1).legs > 0
        seen['accounts not open with a change waiting'] += m.auth(a).status == 0 and any(m.change(a, j).legs for j in range(m.Q))


def payouts(n, first=0):
    """Payouts in streams with cuts. After a step now and then, both models are asked what a payout of the whole credit of each account
    would be, and it is made: the balance rises. Held to: both models say the same; the payout limit is never below the limit in force
    nor above the greatest one; a payout leaves the holds approved since any cut, with the balance, within the greatest limit since;
    a change that lowers the limit never lowers what would be paid; without an applied change the payout limit is the limit in force."""
    seen, bad = collections.Counter(), []
    for name, d, recs in [(f'cuts {k}', *changes_streams.cuts(k)) for k in range(first, first + n)] + list(pool(n // 2, first)):
        if d['R'] < 24:
            continue
        rng, a, b = random.Random(name), new_a(d), new_b(d)
        step, just = a.changes, {}

        def changes(k, day):                                # what would be paid before the changes of the step and after them
            before = a.asked(k)[3]
            step(k, day)
            limits = [p for p in (a.change(k, j) for j in range(a.Q)) if p.state == 1 and p.kind == 1]
            just[k] = before, a.asked(k)[3], limits
        a.changes = changes
        cut = {}
        for i, r in enumerate(recs):
            old = {k: a.auth(k).credit_limit for k in range(a.A)}
            did = a.push(r)
            b.push(r)
            if did != 'tick':
                continue
            for k, (before, now, applied) in just.items():
                au, led = a.auth(k), a.ledger(k)
                x, y = a.asked(k), b.asked(k)
                if x != y:
                    bad.append((name, i, 'models', x, y))
                if au.credit_limit < old[k]:
                    seen['cuts'] += 1
                    seen['cuts of an account in credit with holds'] += led.posted_balance < 0 < led.confirmed_holds
                    if now < before:
                        bad.append((name, i, 'a cut lowers the payout', before, now))
                all_ = [au.credit_limit] + [p.old_value for p in applied]
                if not au.credit_limit <= x[0] <= max(all_) or not applied and x[0] != au.credit_limit:
                    bad.append((name, i, 'payout limit', x, all_))
                if x[3] and rng.random() < .3:
                    seen['payouts'] += 1
                    seen['cents paid'] += x[3]
                    seen['payouts beyond the limit in force'] += x[3] > max(0, au.credit_limit - led.posted_balance - led.confirmed_holds)
                    seen['payouts that leave a part of the credit'] += x[3] < x[1]
                    led.posted_balance += x[3]
                    au.open_to_buy -= x[3]
                    h = b.ledger(k)
                    b.add(h, 0, 8, x[3])
                    b.add(b.auth(k), 8, 8, -x[3])
                    for j, p in enumerate(applied):
                        new = sum(a.approval(k, q).hold for q in range(p.next_request, a.N))
                        if p.held_before >= sum(a.approval(k, q).hold for q in range(min(a.N, p.next_request))):
                            seen['cuts and raises that a payout was held against'] += 1
                            if led.posted_balance + new > max([au.credit_limit] + [z.old_value for z in applied[j + 1:]]):
                                bad.append((name, i, 'a new hold uses an old limit'))
                    if led.posted_balance > 0:
                        bad.append((name, i, 'a payout leaves a debt'))
            just.clear()
        if table(a) != table(b):
            bad.append((name, 'the tables at the end'))
        seen['streams'] += 1
    print(len(bad), 'faults', bad[:6], *(f'{k}: {v:,}' for k, v in sorted(seen.items())), sep='\n')
    return not bad


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] < 24:
            continue
        look(seen, d, recs)
        for make in (new_a, new_b):
            at = five.d_ok(recs)
            whole = lives(make, d, recs, at)                # a restart after every barrier
            m, barriers = make(d), {}
            for i, r in enumerate(recs):
                m.push(r)
                if i in whole[0]:
                    barriers[i] = table(m), len(m.egress), len(m.dlq)
            if ({i: b[0] for i, b in barriers.items()}, table(m), b''.join(m.egress), b''.join(m.dlq)) != whole:
                bad.append((name, 'restart after every barrier'))
            for i in at if len(at) <= 4 else rng.sample(at, 4):     # one restart, and the rest in one life
                seen['restarts'] += 1
                n = make(d)
                n.load(barriers[i][0], u(recs[i], 0, 8))
                for r in recs[i + 1:]:
                    n.push(r)
                if (table(n), n.egress, n.dlq) != (table(m), m.egress[barriers[i][1]:], m.dlq[barriers[i][2]:]):
                    bad.append((name, 'restart', i))
        within, same = premise(d, recs), True
        for make in (new_a, new_b):
            old, new = make({**d, 'R': 7}), make(d)
            for i, r in enumerate(recs):
                old.push(r), new.push(r)
                if r[22] == 0xFF or r[22] == 0xFC or i == len(recs) - 1:
                    t, k = table(new), len(table(old))
                    same &= (table(old), old.egress, old.dlq) == (t[:k], new.egress, new.dlq) and not any(t[k:])
            if within and not same:
                bad.append((name, 'CHANGE-044'))
        seen['pairs of version 7 and version 24, premise ' + ('holds' if within else 'fails') + (', equal' if same else ', not equal')] += 1
        if total % 250 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def examples():
    ok = True
    for name, make in (('changes_a', new_a), ('changes_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def order(n):
    """The accepted changes of a stream, one content for each place, dealt out again five times over the stream."""
    seen, bad = collections.Counter(), []
    for seed in range(n):
        d, recs = changes_streams.make(seed)
        ends = five.d_ok(recs)
        if d['R'] < 24 or not ends:
            continue
        m, sent, rest = new_a(d), {}, []
        for i, r in enumerate(recs[:ends[-1] + 1]):
            did = m.push(r)
            if r[22] == 1 and u(r, 20, 2) == 21 and not did.startswith('dead'):
                sent.setdefault(u(r, 16, 4), []).append((i, r))
            else:
                rest.append((i, r))
        if not m.clean or not sent:
            seen['no clean barrier at the end, or no change'] += 1
            continue
        same = [e for v in sent.values() for e in v if e[1][68] == v[0][1][68] and e[1][24:32] == v[0][1][24:32]]
        last_tick = max(i for i, r in rest if r[22] == 0xFC and m.START_NS <= u(r, 8, 8) <= m.END_NS)
        rng, found = random.Random(seed), []
        for far in (0, 3, 30, 300, 10**6):
            put = [(max(-1, min(last_tick - 1, i + rng.randint(-far, far))) + .5, k, r) for k, (i, r) in enumerate(same)]
            if far == 0:
                put = [(min(i, last_tick - .5), k, r) for k, (i, r) in enumerate(same)]
            stream = [e[2] for e in sorted([(i, 0, r) for i, r in rest] + put, key=lambda e: e[:2])]
            for make in (new_a, new_b):
                m = make(d)
                for r in stream:
                    m.push(r)
                t, g = table(m), new_a(d)
                states = [t[64 * h + 48] for h in range(g.G0, g.slot_count)]
                if 3 in states:
                    seen['orders with a refused change'] += 1
                    continue
                found.append([t[64 * a + 24:64 * a + 28] + t[64 * a + 40:64 * a + 42] for a in range(1, g.A + 1)])
                seen['orders compared'] += 1
                seen['of these with an overtaken change'] += 2 in states
        seen['streams with two orders or more'] += len(found) > 2
        if any(f != found[0] for f in found):
            bad.append(seed)
    print(len(bad), 'streams whose limits follow the order', bad[:10])
    print(*(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not bad


def raised():
    n, silent = ex.raised(new_b)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
LATE = "                late = empty > 2\n"
PASS = "                if not late:\n                    empty = 0\n                    best[self.g(h, 1, 1)] = h\n"
EMPTY = "            if not self.g(h, 0, 1):\n                empty += h > taken\n"
NEW = "            elif not self.g(h, 48, 1):\n"
OVER = "            if h < holder.get(kind, 0):\n                continue\n"
LOOP = "        for kind, h in best.items():\n"
APPLY = "            self.s(au, at, width, new)\n"
OLD = "            old, new = self.g(au, at, width), self.g(h, 4, 4)\n"
HELD = "            if kind == 1:\n                self.t[64 * h + 40:64 * h + 48] = self.t[64 * led + 8:64 * led + 16]\n"
NEXT = "                self.t[64 * h + 60:64 * h + 62] = self.t[64 * au + 4:64 * au + 6]\n"
OLDER = "            old = sum(self.g(base + n, 52, 4) for n in range(min(self.p.n, self.g(h, 60, 2))))\n"
BEST = "            best = min(best, top + min(old, self.g(h, 40, 8)))\n"
TOP = "            top = max(top, self.g(h, 56, 4))\n"
ENDS = "            top = max(top, self.g(h, 56, 4))\n        return min(best, top)\n"
LEFT = "                self.add(au, 8, 8, new - old)\n"
AGAIN = "            self.s(h, 0, 1, 3)\n"
TOLD = "        elif told != struct.pack(\"<BxxxI\", self.g(h, 1, 1), self.g(h, 4, 4)):\n"
FIRST = "        if legs == 0:\n"
RANGE = "{1: (0, 10**8), 2: (1, 65_536)}"
NONE = "        if limit in (0, 65_535):\n"
STEP = "        if self.R >= 24 and self.g(0, 16, 4) != settled:\n"
ISOPEN = "                if self.g(self.auth(a), 0, 1):\n                    self.settle_changes(a, (S - 1) // DAY_NS)\n"
TICKS = "        settled = self.g(0, 16, 4)\n"
STORE = "(1, rec[68], value, (struct"
SOUND = "    def sound(self, rec):\n"
STATE = "struct.pack(\"<B3xI\", 3 if late else 2, day)"
W = [  # what is misread, then pairs of text of changes_b.py and text put in its place
    ("the change that comes last holds", (OVER, "")),
    ("a change waits for all before it", (NEW, "            elif not self.g(h, 48, 1) and not empty:\n")),
    ("two empty places are too many", (LATE, LATE.replace("> 2", "> 1"))),
    ("three empty places are allowed", (LATE, LATE.replace("> 2", "> 3"))),
    ("no change is refused", (LATE, "                late = False\n")),
    ("a change with three empty places before it waits", (NEW, "            elif not self.g(h, 48, 1) and empty < 3:\n")),
    ("a refused change is applied when its gap is filled", (NEW, "            elif self.g(h, 48, 1) in (0, 3):\n")),
    ("the place of a refused change is empty", (EMPTY, EMPTY.replace("not self.g(h, 0, 1)", "not self.g(h, 0, 1) or self.g(h, 48, 1) == 3"))),
    ("a refused change counts as the highest number", (EMPTY, EMPTY + "            elif self.g(h, 48, 1) == 3:\n                empty = 0\n")),
    ("places before the first change do not count", (EMPTY, "            if not self.g(h, 0, 1):\n                empty += h > taken and (taken >= first or len(best) > 0)\n")),
    ("all empty places below count, not those since the last change taken", (PASS, PASS.replace("empty = 0", "empty += 0")), (EMPTY, EMPTY.replace("h > taken", "1"))),
    ("overtaken by a change of the other kind", (OVER, "            if h < max(holder.values(), default=0):\n                continue\n")),
    ("in one step only the highest of both kinds is applied", (LOOP, "        for kind, h in [e for e in best.items() if e[1] == max(best.values())]:\n")),
    ("every change of a step is applied in turn", (PASS, PASS.replace("best[self.g(h, 1, 1)]", "best[h]")), (LOOP, "        for kind, h in [(self.g(h, 1, 1), h) for h in best]:\n")),
    ("a second record for a place replaces the first", (AGAIN, AGAIN + "            self.s(h, 1, 1, rec[68])\n            self.s(h, 4, 4, value)\n")),
    ("a second record replaces the first while it waits", (AGAIN, AGAIN + "            if not self.g(h, 48, 1):\n                self.s(h, 1, 1, rec[68])\n                self.s(h, 4, 4, value)\n")),
    ("a contradiction leaves no mark", (AGAIN, "            pass\n")),
    ("a plain repeat leaves the mark", (TOLD, "        else:\n")),
    ("only another value is a contradiction", (TOLD, "        elif value != self.g(h, 4, 4):\n")),
    ("only another kind is a contradiction", (TOLD, "        elif rec[68] != self.g(h, 1, 1):\n")),
    ("a repeat renews the stored second", (TOLD, "        elif told == struct.pack(\"<BxxxI\", self.g(h, 1, 1), self.g(h, 4, 4)):\n            self.s(h, 12, 4, (struct.unpack_from(\"<Q\", rec, 8)[0] - self.open_ns) // NS)\n        else:\n")),
    ("a credit limit holds at once", (FIRST, "        au = self.auth((h - self.ch0) // self.p.q)\n        if legs == 0 and rec[68] == 1 and self.g(au, 0, 1):\n            self.add(au, 8, 8, value - self.g(au, 24, 4))\n            self.s(au, 24, 4, value)\n" + FIRST)),
    ("a request limit holds at once", (FIRST, "        au = self.auth((h - self.ch0) // self.p.q)\n        if legs == 0 and rec[68] == 2 and self.g(au, 0, 1):\n            self.s(au, 40, 2, value)\n" + FIRST)),
    ("the new limit is in the open-to-buy one step later", (LEFT, "                pass\n")),
    ("changes hold from the next midnight on", (STEP, STEP[:-2] + " and S % DAY_NS == 0:\n")),
    ("an ignored TICK puts changes into force", (STEP, "        if self.R >= 24:\n")),
    ("a credit limit of 0 is refused", (RANGE, RANGE.replace("(0, 10**8)", "(1, 10**8)"))),
    ("a credit limit of 100,000,000 is accepted", (RANGE, RANGE.replace("10**8", "10**8 + 1"))),
    ("a request limit of 0 is accepted", (RANGE, RANGE.replace("(1, 65_536)", "(0, 65_536)"))),
    ("a request limit of 65,536 is accepted", (RANGE, RANGE.replace("65_536", "65_537"))),
    ("a removed limit is stored as 0", (APPLY, APPLY.replace("new)", "0 if kind == 2 and new == 65_535 else new)"))),
    ("65,535 is a limit like any other", (NONE, "        if limit == 0:\n")),
    ("65,535 means no limit only when a numbered change wrote it", (NONE, "        a = h - 1\n        if limit == 0 or limit == 65_535 and any(self.g(k, 48, 1) == 1 and self.g(k, 1, 1) == 2 for k in range(self.ch0 + a * self.p.q, self.ch0 + (a + 1) * self.p.q)):\n")),
    ("65,535 means no limit in version 7 too", ("        if self.R < 24:\n            return super().refused(h, n)\n", "        if self.R < 5:\n            return super().refused(h, n)\n")),
    ("requests are counted while there is no limit", (NONE, "        if limit == 65_535:\n            self.s(h, 42, 2, count + (n >= seen))\n            self.s(h, 44, 2, max(seen, n + 1))\n            return False\n        if limit == 0:\n")),
    ("a new request limit starts the count again", (APPLY, APPLY + "            if kind == 2:\n                self.s(au, 42, 2, 0)\n")),
    ("a removal clears the count and the highest number", (APPLY, APPLY + "            if kind == 2 and new == 65_535:\n                self.s(au, 42, 4, 0)\n")),
    ("a lowered limit lowers the count", (APPLY, APPLY + "            if kind == 2:\n                self.s(au, 42, 2, min(new, self.g(au, 42, 2)))\n")),
    ("a limit is used up when the count is equal to it", ("            if count < limit:  ", "            if count != limit:  ")),
    ("a LIMIT_SET replaces a numbered limit", ("        k = len(self.dlq)\n        super().push(rec)\n", "        k = len(self.dlq)\n        super().push(rec)\n        if self.R >= 24 and len(self.dlq) == k and not self.ended and rec[22] == 1 and rec[20:22] == b\"\\6\\0\":\n            self.s(rec[16], 40, 2, int.from_bytes(rec[24:26], \"little\"))\n")),
    ("a cut waits until debt and holds fit", (OLD, OLD + "            if kind == 1 and new < self.g(led, 0, 8, True) + self.g(led, 8, 8):\n                self.s(h, 48, 8, 0)\n                continue\n")),
    ("a cut below debt and holds costs a fee", (LEFT, LEFT + "                if new < old and self.g(au, 8, 8, True) < 0:\n                    self.add(led, 0, 8, 2_500)\n                    self.add(au, 8, 8, -2_500)\n")),
    ("a limit is not lowered below the debt", (OLD, OLD + "            new = max(new, self.g(led, 0, 8, True)) if kind == 1 else new\n")),
    ("a change is applied to an account that is not open", (ISOPEN, "                self.settle_changes(a, (S - 1) // DAY_NS)\n")),
    ("a change for an account that is not open is lost", (FIRST, "        if legs == 0 and not self.g(self.auth((h - self.ch0) // self.p.q), 0, 1):\n            return\n" + FIRST)),
    ("a repeated opening brings its limit back", (SOUND, "    def account_open(self, h, val, cycle_day):\n        if self.R >= 24 and self.g(h, 0, 1):\n            self.add(h, 8, 8, val - self.g(h, 24, 4))\n            self.s(h, 24, 4, val)\n        super().account_open(h, val, cycle_day)\n\n" + SOUND)),
    ("the stored day is that of the TICK", (ISOPEN, ISOPEN.replace("(S - 1)", "S"))),
    ("the stored day is that of the message", (STATE, STATE.replace("day)", "self.p.start_day - 1 + self.g(h, 12, 4) // 86_400)"))),
    ("the holds stored are those before the step", (TICKS, TICKS + "        self.was = {a: self.g(self.ledger(a), 8, 8) for a in range(self.p.a)}\n"), (HELD, "            if kind == 1:\n                self.s(h, 40, 8, self.was[a])\n")),
    ("the holds are stored for a cut only", (HELD, "            if kind == 1:\n                self.s(h, 40, 8, self.g(led, 8, 8) if new < old else 0)\n")),
    ("the holds are stored for a request limit too", (HELD, "            self.t[64 * h + 40:64 * h + 48] = self.t[64 * led + 8:64 * led + 16]\n            if kind == 1:\n")),
    ("the stored second counts from the first day of the range", ("value, (struct.unpack_from(\"<Q\", rec, 8)[0] - self.open_ns) // NS", "value, (struct.unpack_from(\"<Q\", rec, 8)[0] - self.open_ns - DAY_NS) // NS % 2**32")),
    ("the requests of the window of a change count as new", (TICKS, TICKS + "        self.was = {a: self.g(self.auth(a), 2, 2) for a in range(self.p.a)}\n"), (NEXT, "                self.s(h, 60, 2, self.was[a])\n")),
    ("the next request is stored for a cut only", (NEXT, "                self.s(h, 60, 2, self.g(au, 4, 2) if new < old else 0)\n")),
    ("the next request is stored for a request limit too", (LOOP, LOOP + "            self.s(h, 60, 2, self.g(self.auth(a), 4, 2))\n")),
    ("a payout reads the limit in force alone", (ENDS, ENDS.replace("min(best, top)", "self.g(self.auth(a), 24, 4)"))),
    ("a payout goes by the sums of the holds, whatever their age", (OLDER, "            old = self.g(self.ledger(a), 8, 8)\n")),
    ("the first request after a cut counts as an old one", (OLDER, OLDER.replace("self.g(h, 60, 2)", "self.g(h, 60, 2) + 1"))),
    ("a payout does not read the holds at the cut", (BEST, BEST.replace("min(old, self.g(h, 40, 8))", "old"))),
    ("a payout takes each change by itself", ("        best, top = 2**63, self.g(self.auth(a), 24, 4)\n", "        top = self.g(self.auth(a), 24, 4)\n        best = now = top\n"), (BEST, "            best = max(best, min(self.g(h, 56, 4), now + min(old, self.g(h, 40, 8))))\n"), (ENDS, "        return best\n")),
    ("a payout is not held to the greatest limit", (ENDS, ENDS.replace("min(best, top)", "best if best < 2**63 else top"))),
    ("a raise after a cut gives a payout nothing", (TOP, "            top = max(top, self.g(h, 56, 4)) if h == min([k for k in range(first, h + 1) if self.t[64 * k + 1] == self.t[64 * k + 48] == 1]) else self.g(self.auth(a), 24, 4)\n")),
    ("a place is not checked against the account", ("not a * self.p.q <= inside < (a + 1) * self.p.q", "not 0 <= inside")),
    ("a kind that does not exist is a request limit", (".get(kind, (0, 0))", ".get(kind, (1, 65_536))"), ("1, rec[68], value, (", "1, 1 if rec[68] == 1 else 2, value, (")),
    ("the rest of the payload is not read", (" or any(rec[69:])", "")),
]


def plant(pairs):
    src = open(changes_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted24')
    mod.__file__ = changes_b.__file__
    sys.modules['planted24'] = mod
    exec(compile(src, 'planted24', 'exec'), mod.__dict__)
    return mod


def trace(m, recs):
    """What life.differ compares, for one model, and what a payout would find: a hash after each record, and one of the outputs."""
    accounts = m.A if hasattr(m, 'A') else m.p.a
    for r in recs:
        m.push(r)
        h = u(r, 16, 4)
        yield hash((table(m), *(m.asked(a) for a in range(accounts)))) if r[22] != 1 else hash(life.slot(m, h)) if h < m.slot_count else 0
    yield hash((table(m), tuple(m.egress), tuple(m.dlq)))


def shows(k, make):
    d, recs = CASES[k]
    if k not in TRACE:
        TRACE[k] = list(trace(new_a(d), recs))
    m = make(d)
    m.slot_count = new_a(d).slot_count
    return any(x != y for x, y in zip(TRACE[k], trace(m, recs)))


def misread(k):
    """The misreading W[k]: on how many of the first CASES it shows, up to HITS hits; which invariants see it there; which examples
    it breaks."""
    mod = plant(W[k][1:])
    make = lambda d: new_b(d, mod)
    hit, tried = [], 0
    for c in range(len(CASES)):
        tried += 1
        if shows(c, make):
            hit.append(CASES[c])
            if len(hit) == HITS:
                break
    return len(hit), tried, collections.Counter(v for c in hit for v in judged(*c, onto=make)), [s.split(':')[0] for s in ex.sections() if ex.example(s, make)[1]]


CASES, HITS, TRACE = [], 8, {}


def misreadings(n):
    CASES[:] = [c[1:] for c in pool(n)]
    TRACE.update({k: list(trace(new_a(d), recs)) for k, (d, recs) in enumerate(CASES)})
    missed, silent = 0, []
    with multiprocessing.Pool(2) as two:
        for (what, *_), (hit, tried, found, shown) in zip(W, two.imap(misread, range(len(W)))):
            missed += not hit or not shown
            if not found:
                silent.append(what)
            print(f"{hit:3} of the first {tried:3}  {what}  (invariants: "
                  f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, 'of', len(W), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                # the table of planted changes of the proof leaf (proof-design.md 18.4):
    ('N2', 5, None, False, {(15, 56, 4): 100_000}, 'VG1'),  # example, epoch, earlier epoch, with ingress, (slot, offset, length): value
    ('N2', 5, None, False, {(15, 48, 1): 0, (15, 52, 4): 0}, 'VG2'),
    ('N9', 8, None, False, {(20, 56, 4): 90_000}, 'VG3'),
    ('N9', 5, None, False, {(19, 48, 1): 1, (19, 56, 4): 90_000, (19, 60, 2): 1, (1, 24, 4): 80_000, (1, 8, 8): 20_000}, 'VG4'),
    ('N9', 7, 6, False, {(19, 52, 4): 21_189}, 'VG5'),
    ('N1', 3, 2, False, {(1, 24, 4): 90_000, (1, 8, 8): 30_000}, 'VG6'),
    ('N6', 7, None, True, {(16, 0, 1): 1}, 'VG7'),
    ('R1', 12, None, False, {(1, 42, 2): 11}, 'VL2'),
    ('R3', 5, 4, False, {(1, 42, 2): 0}, 'VL4'),
    ('R3', 6, None, True, {(1, 44, 2): 6}, 'VL5'),
    ('N1', 5, None, False, {(15, 49, 1): 1}, 'INV-013'),
    ('L24', 7, None, False, {(15, 60, 2): 3}, 'VG1'),
    ('L27', 7, None, False, {(16, 60, 2): 0}, 'VG3'),
    ('L24', 7, None, True, {(15, 60, 2): 2}, 'VG7')]


def planted():
    ok = True
    for name, epoch, before, ingress, edits, want in PLANTED:
        d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
        m, old, n = new_a(d), [], 0
        h = inv.History(m)
        for r, *_ in evs:
            h.feed(r, m.push(r))
            n += r[22] == 0xFF
            if r[22] == 0xFF and n == before:
                old = [inv.snap(m)]
            if n == epoch:
                break
        right = inv.check(m, old, h)
        for (slot, off, size), v in edits.items():
            m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        ok &= not right and got == [want]
        print(name, 'epoch', epoch, edits, 'right:', right or 'silent', 'planted:', *got, '' if got == [want] else 'WANTED ' + want)
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def payout(make, d, recs):
    """What a payout would find in each account after the last record."""
    m = make(d)
    for r in recs:
        m.push(r)
    return [list(m.asked(a)) for a in range(d['A'])]


def write(n):
    out = []

    def add(name, d, recs):
        runs = [ex.five.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0] == runs[1], name
        asked = [payout(make, d, recs) for make in (new_a, new_b)]
        assert asked[0] == asked[1], name
        out.append({**five.pack(runs[0], recs, d, name), 'payout': asked[0]})
    for sec in ex.sections():
        got = ex.records(sec)
        if got and len({v for v, _ in got[2]}) < 2:         # a vector is one run without a change of version
            add(sec.split(':')[0], got[0], [e[0] for e in got[1]])
    seed = 0
    while len(out) < n:
        kind = {8: 'cuts', 9: 'regular'}.get(seed % 10, 'mixed')
        d, recs = getattr(changes_streams, 'make' if kind == 'mixed' else kind)(seed)
        add(f'{kind} {seed}', d, recs[:300])
        seed += 1
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. payout: for each account the payout limit (CHANGE-070), the credit, the room and what a payout of the whole "
            "credit would be. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            run = ex.five.play(make, d, recs, [(d['R'], None)])
            if {**v, **five.pack(run, recs, d, v['name']), 'payout': payout(make, d, recs)} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'order': lambda: order(*(arg or [300])), 'raised': raised, 'planted': planted, 'payouts': lambda: payouts(*(arg or [300])), 'write': lambda: write(*(arg or [170])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
