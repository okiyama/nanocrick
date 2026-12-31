"""Compares tokens_a and tokens_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 tokens_check.py compare [N [FIRST]]  N streams of tokens_streams.py: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end; the invariants of every version
                                 at every CHECKPOINT; on both models a restart at every barrier, each life from the bytes of a
                                 table alone; TOKEN-004 (versions 10 and 12 on one stream without a number); and the same stream
                                 without its numbers, played by version 10, in which every request that was refused for its
                                 number has a wrong issuer instead: it has to leave the same tables but for the codes; and the
                                 stream without the legs that fail the keyed check, which has to leave the same tables and egress
python3 tokens_check.py misreadings [N [FIRST LAST]]  wrong readings planted in tokens_b.py and evidence_b.py, those from FIRST to
                                 before LAST when given: in how many of N streams each differs, which invariants reject the wrong
                                 tables of the first 8, and which worked examples it breaks; fails when one shows on no stream or
                                 breaks no example
python3 tokens_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/tokens-examples.md
python3 tokens_check.py raised    raises every number of the examples' results by one and deletes every row, one at a time
python3 tokens_check.py mutants   the rows of the table of mutants (proof-design.md section 22)
python3 tokens_check.py planted   images with one field another, and what a checker reports (proof-design.md section 22)
python3 tokens_check.py singles   the single steps (proof-design.md section 22): an operator that does not ask for the kind of its slot
                                 is seen on every kind of slot that is not AUTH, and by which record over which content
python3 tokens_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import front_check as ten                                   # the comparison tools of version 10 and of the versions before
import tokens_a
import tokens_b
import tokens_examples as ex
import tokens_invariants as inv
import tokens_streams as streams
from tokens_a import u

life, five, NAMES = ten.life, ten.five, ten.NAMES
table, played, d_ok, lives, state = life.table, five.played, five.d_ok, five.lives, ten.state
new_a = lambda d, mod=tokens_a: mod.Model(**d)
new_b = lambda d, mod=tokens_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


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


def unnumbered(d, recs, move):
    """The stream as version 10 can read it: no CREDENTIAL, no number, each leg with the result that it had -> (records, what each
    decision of version 12 was: position -> (did, class)). move: a request whose refusal is about its number goes to a wrong issuer.
    Beyond the log no answer tells why, so the records say whether a token was good; when it was, the network counts the request as
    version 10 does, and it keeps its issuer."""
    m, out, dids = new_a(d), [], {}
    h = inv.History(m)
    for r in recs:
        kind, c = u(r, 20, 2) if r[22] == 1 else 0, m.cls(r)
        late = u(r, 80, 4) > m.TIMER
        got = m.push(r)
        h.feed(r, got)
        if kind == 12:
            continue
        good = False
        if kind == 2 and got == 'unlogged' and 0 < c < 3 and inv.bare(r) in h.good:
            step = m.slot(0).last_settle_ns
            good = not step or h.issued[(u(r, 68, 4) - m.P0) // m.N, c][66] >= m.month(step // tokens_a.DAY_NS)
        if kind in (2, 3) and got.startswith('dead') and tokens_a.crc(r) == u(r, 40, 4):
            r = streams.put(r, 127, b'\1')                  # malformed at 12 stays malformed at 10
        elif kind in (2, 3) and not got.startswith(('dead', 'after')) and c:
            res = tokens_a.result(r)
            r = streams.put(r, 32, bytes(8))
            if r[85] & 1 and (r[84], r[85] >> 1) in ((1, 0), (2, 0), (6, 2)):
                r = streams.put(r, 88, tokens_a.shown(r, r[84], r[85] >> 1)[88:96])
            assert tokens_a.result(r) == res
        if kind == 2:
            about = got in ('code 9', 'code 10') or c == 3 and late and got in ('code 7', 'unlogged')
            dids[len(out)] = got, c, late, about
            if move and (about or got == 'unlogged' and c and not good):
                r = streams.put(r, 78, b'\xff\xff')
        out.append(r)
    return out, dids


def cut(egress):
    b = bytearray(ten.cut(egress))
    for i in range(0, len(b), 128):
        b[i + 32:i + 40] = bytes(8)
    return bytes(b)


def swept(m, recs_moved):
    """The table with 4 as the code of every request of `recs_moved`, and without words."""
    for a in range(m.A):
        s = m.auth(a)
        s.b[48:64] = bytes(16)
        for i in range(16):
            n = s.window_base + i
            if n < m.N and m.P0 + a * m.N + n in recs_moved and s.decision_log >> 4 * i & 15:
                s.decision_log = s.decision_log & ~(15 << 4 * i) | 4 << 4 * i
        for n in range(m.N):
            q = m.approval(a, n)
            if m.P0 + a * m.N + n in recs_moved and q.response not in (0, 15):
                q.response = 4
    return table(m)


def elsewhere(d, recs, seen):
    """What a refusal about a number leaves behind, said once more by version 10; and what the refusals change."""
    ten_d = {**d, 'R': 10}
    out, dids = unnumbered(d, recs, True)
    moved = {u(out[i], 68, 4) for i, (_, _, _, about) in dids.items() if about}
    x, y = played(new_a, ten_d, out)[0], played(new_a, d, recs)[0]
    same = swept(x, moved) == swept(y, moved) and cut(b''.join(x.egress)) == cut(b''.join(y.egress))
    plain, dids = unnumbered(d, recs, False)
    x = new_a(ten_d)
    for i, r in enumerate(plain):
        k = len(x.egress)
        x.push(r)
        if i in dids:
            got, c, late, about = dids[i]
            if c and got.startswith('code'):
                name = '%s, %s, %s' % (got, 'virtual card' if c == 3 else 'token', 'late' if late else 'in time')
                seen[name] += 1
                if about:
                    seen[name + ', approved without its number'] += len(x.egress) > k
    return same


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
        for make in (new_a, new_b):                         # a restart at every barrier
            stops = d_ok(recs)
            if lives(make, d, recs, [(d['R'], e) for e in stops] + [(d['R'], None)]) != lives(make, d, recs, [(d['R'], None)]):
                bad.append((seed, 'restart at every barrier'))
            seen['restarts'] += len(stops)
        if d['R'] == 12:
            if not elsewhere(d, recs, seen):
                bad.append((seed, 'a refused number leaves more, or less, than a request without a route'))
            keyed = [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (2, 3) and tokens_a.result(r) == tokens_a.REFUSED)]
            x = played(new_a, d, keyed)[0]
            if table(x) != table(a) or x.egress != a.egress:
                bad.append((seed, 'a leg that fails the keyed check leaves something'))
            seen['legs that fail the keyed check'] += len(recs) - len(keyed)
            for z in range(a.A):                            # model A as life.differ left it: at the end of the stream
                for name in ('token_1', 'token_2', 'card_word'):
                    kind, st, *_ = tokens_a.parts(getattr(a.auth(z), name))
                    seen[f'kind {kind} state {st} at the end'] += st > 0
            d10, plain = streams.ten.make(seed)
            if d10['R'] == 10:
                if state(played(new_a, d10, plain)[0]) != state(played(new_a, {**d10, 'R': 12}, plain)[0]):
                    bad.append((seed, 'TOKEN-004'))
                seen['streams equal at versions 10 and 12'] += 1
        if (seed + 1 - first) % 250 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


# -- the worked examples: tokens_examples.py ----------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('tokens_a', new_a), ('tokens_b', new_b)):
        res = [(s.split('.')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:6])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def raised():
    n, silent, gone, kept = ex.raised(new_a)
    print(n, 'numbers and words changed;', len(silent), 'not noticed', silent[:10])
    print(gone, 'rows deleted;', len(kept), 'not noticed', kept[:10])
    return not silent and not kept


# -- misreadings: pairs of text and text put in its place, in tokens_b.py or, after 'evidence:' or 'front:', in version 10's ----
E, F = 'evidence:', 'front:'
FORM = 'if not got or got[0] not in PLACE or a < 0 or got[1] - 1 + got[2] * self.p.issuers != a or got[1] > self.p.issuers:'
FREE = '        elif not now & 24:\n'
OVER = '            self.s(h, PLACE[cls], 4, now & ~24 | 16)\n'
GOOD = '        if not good:\n            self.refused(h, n)\n            return self.say(h, n, 9)\n'
TOKEN = 'good = live and MODE[kind] == mode and (kind != 2 or here)'
LATE = '        if self.cls == 3 and late:\n'
DOOR = '            return ok and self.byte < 96                    # a wrong value: the leg does not arrive\n'
EARLY = '''            if cat == 2 and self.byte >= 96 and got[0] < 3 and self.g(self.auth(a), PLACE[got[0]], 4) >> 3 & 3 != 1:
                import evidence_b
                return super().app_ok(rec[:88] + evidence_b.value(rec) + rec[96:], ts, dom_id, cat, val, 0, flags)
'''
SEVEN = '            return self.say(h, n, 7)\n'
CONTROL = 'if self.cls == 3 and not late and self.g(h, 0, 1) and (x > self.g(h, LEFT, 4) or kind in BOUND and not here):'
TEN = '            return self.say(h, n, 5 if over else 10)\n'
PAID = '        if self.cls == 3 and len(self.egress) > before:\n'
FALL = '            self.add(h, LEFT, 4, -x)\n'
USED = '            if kind in ONCE:\n'
TURN = '                    if S >= over.days * DAY_NS:\n                        self.s(self.auth(a), off, 4, w + 8)\n'
STEP = '        super().tick(S)\n'
W = [
    ('the check digit is of no matter', ('if v // 10**15 != 9 or digit_sum(v) % 10:', 'if v // 10**15 != 9:')),
    ('the first digit is of no matter', ('if v // 10**15 != 9 or digit_sum(v) % 10:', 'if digit_sum(v) % 10:')),
    ('the check digit counts from the other end', ('total, twice = 0, False', 'total, twice = 0, True')),
    ('the card\'s own number may stand on a leg', ('got[0] not in PLACE or', '(got[0] not in PLACE and (got[0] or cat == 12)) or')),
    ('a number of another account is good', (FORM, 'if not got or got[0] not in PLACE or a < 0:')),
    ('version 10 reads numbers', ("self.p, self.numbers, self.cls = p, v == 12, 0", "self.p, self.numbers, self.cls = p, v in (10, 12), 0")),
    ('a second issue replaces the first', (FREE, '        elif not now & 16:\n')),
    ('an issue revives an ended number', (FREE, '        elif now >> 3 & 3 != 1:\n')),
    ('an end before the issue does nothing', (OVER, '            if now:\n    ' + OVER)),
    ('an end forgets what the number was', (OVER, '            self.s(h, PLACE[cls], 4, 16)\n')),
    ('an end takes the amount left', (OVER, OVER + '            if cls == 3:\n                self.s(h, LEFT, 4, 0)\n')),
    ('an account that is not open has no numbers', (FREE, '        elif not now & 24 and self.g(h, 0, 1):\n')),
    ('an issue whose month is over does nothing', (FREE, '        elif not now & 24 and (self.issue >> 5 & 127) * 31 + 31 >= ts // DAY_NS - self.p.start_day:\n')),
    ('the amount of a token is of no matter', ('(0 < val < EIGHT if got[0] == 3 else val == EIGHT - 1))', '0 < val < EIGHT)')),
    ('the amount of an end is of no matter', ('merchant == 0 and val == EIGHT - 1', 'merchant == 0 and 0 < val < EIGHT')),
    ('every kind fits every class', ('((4, 5, 6, 7) if got[0] == 3 else (1, 2, 3))', 'range(1, 8)')),
    ('a merchant on any kind', ('(kind in BOUND or not merchant)', 'True')),
    ('the greatest merchant is one too low', ('merchant < 1 << 20', 'merchant < (1 << 20) - 1')),
    ('a token is good at every entry mode', (TOKEN, 'good = live and (kind != 2 or here)')),
    ('a wallet is good at a chip reader too', (TOKEN, 'good = live and (MODE[kind] == mode or kind == mode == 1) and (kind != 2 or here)')),
    ('a stored token is good at every merchant', (TOKEN, 'good = live and MODE[kind] == mode')),
    ('twenty bits of the merchant are compared', ('here = merchant == int.from_bytes(rec[72:76], "little")', 'here = merchant == int.from_bytes(rec[72:76], "little") % (1 << 20)')),
    ('a virtual card can be read by a terminal', ('live and mode > 3', 'live')),
    ('a virtual card is good online only', ('live and mode > 3', 'live and mode > 5')),
    ('the network leaves a bad token to the late issuer', (TOKEN, TOKEN.replace('= live', '= late or live'))),
    ('a bad token gets the code of the network\'s limits when late', (GOOD, GOOD.replace('n, 9', 'n, 7 if late else 9'))),
    ('the open account comes before the number', ('        if not good:\n', '        if not good and (late or self.g(h, 0, 1)):\n')),
    ('a request with a number needs no value', (F, ten.RIGHT, '(rec[88:96] == evidence_b.value(rec) or rec[32:40] != bytes(8))')),
    ('a number that is not good is answered before the value is tested', (DOOR, EARLY + DOOR)),
    ('the number comes before the route', ('if not self.cls or issuer != 1 + a % self.p.issuers:', 'if not self.cls:')),
    ('the network answers for a virtual card', (LATE, '        if False:\n')),
    ('the network has a code of its own for a virtual card', (SEVEN, SEVEN.replace('7', '10'))),
    ('the network says that the issuer is out of reach', (SEVEN, SEVEN.replace('7', '9'))),
    ('the network sees that a virtual card has ended', ('good = late or live', 'good = live')),
    ('the last cent cannot be spent', ('(x > self.g(h, LEFT, 4)', '(x >= self.g(h, LEFT, 4)')),
    ('the limit holds for each request alone', (FALL, '')),
    ('the amount falls in the settlement step', (FALL, '            self.due = getattr(self, "due", []) + [(h, x)]\n'),
     (STEP, STEP + '        for h, x in getattr(self, "due", []):\n            self.s(h, LEFT, 4, max(0, self.g(h, LEFT, 4) - x))\n        self.due = []\n')),
    ('a declined request uses the card up', (PAID, '        if self.cls == 3:\n')),
    ('a repeat uses the card up again', (PAID, '        i = n - self.g(h, 2, 2)\n        if self.cls == 3 and 0 <= i < 16 and self.g(h, 16, 8) >> 4 * i & 15 == 1:\n'), (FALL, '            self.s(h, LEFT, 4, max(0, self.g(h, LEFT, 4) - x))\n')),
    ('a request beyond the log uses the card up', (PAID, '        if self.cls == 3 and (len(self.egress) > before or n - self.g(h, 2, 2) > 15):\n')),
    ('a single use ends with the first request, not the first approval', (TEN, '            if kind in ONCE:\n                self.s(h, PLACE[3], 4, self.g(h, PLACE[3], 4) & ~24 | 16)\n' + TEN)),
    ('a single use does not end', (USED, '            if False:\n')),
    ('a single use at one merchant does not end', ('ONCE = (5, 7)', 'ONCE = (5,)')),
    ('a single use takes the amount left', (USED, '            if kind in ONCE:\n                self.s(h, LEFT, 4, 0)\n' + USED)),
    ('a card without money ends', (USED, '            if kind in ONCE or not self.g(h, LEFT, 4):\n')),
    ('the merchant lock is forgotten', ('kind in BOUND and not here', 'False')),
    ('the merchant lock does not hold for a single use', ('kind in BOUND and not here', 'kind == 6 and not here')),
    ('another merchant is a number that is not good', (TEN, '            return self.say(h, n, 5 if over else 10 if x > self.g(h, LEFT, 4) else 9)\n')),
    ('the controls come before the open account', (CONTROL, CONTROL.replace('self.g(h, 0, 1) and ', ''))),
    ('the controls come before the request limit', (TEN, TEN.replace('5 if over else 10', '10'))),
    ('the funds come before the controls', (TEN, TEN.replace('else 10', 'else 2 if x > self.g(h, 8, 8, True) - self.g(h, 28, 4) else 10'))),
    ('a bad number is not counted by the request limit', (GOOD, GOOD.replace('            self.refused(h, n)\n', ''))),
    ('a virtual card that the network declines is not counted by the request limit', ('            self.refused(h, n)\n' + SEVEN, SEVEN)),
    ('window_next stays at a bad number', ('for off in (4, 36):', 'for off in (36,):')),
    ('network_next stays at a bad number', ('for off in (4, 36):', 'for off in (4,):')),
    ('a bad number takes no log entry', ('            self.add(h, 16, 8, code << 4 * place)\n', '            pass\n')),
    ('a bad token uses the limits of the network', (GOOD, GOOD.replace('            return', '            if late and self.cls < 3 and self.g(h, 38, 1) < 255:\n                self.add(h, 38, 1, 1)\n            return'))),
    ('a lower charge gives the card the rest back', (FALL, FALL + '            self.by = {**getattr(self, "by", {}), rec[68:72]: (h, x)}\n'),
     ('            return super().clearing(h, ts, val)\n', '            q, x = getattr(self, "by", {}).pop(self.door[68:72], (0, 0))\n            if x > val:\n                self.add(q, LEFT, 4, x - val)\n            return super().clearing(h, ts, val)\n')),
    ('a hold that ends gives the card its amount back', (FALL, FALL + '            self.by = {**getattr(self, "by", {}), n + 1 + 2 * self.p.a + 0 * h: 0, rec[68:72]: (h, x)}\n'),
     (STEP, STEP + '        for k, v in list(getattr(self, "by", {}).items()):\n            if isinstance(k, bytes) and self.g(int.from_bytes(k, "little"), 48, 1) == 4:\n                self.add(v[0], LEFT, 4, v[1])\n                del self.by[k]\n')),
    ('the number ends when its last month begins', ('(w >> 5 & 127) + 1, 12)', '(w >> 5 & 127), 12)')),
    ('months are counted from the first day of the run', ('over = datetime.date(first.year + y, m + 1, 1)', 'over = datetime.date(first.year + y, m + 1, min(first.day, 28))')),
    ('the number ends only in the step at the turn of the month', (TURN, TURN.replace('>=', '=='))),
    ('an ignored TICK ends numbers too', ('if not self.numbers or self.g(0, 16, 4) == settled:', 'if not self.numbers:')),
    ('a virtual card has no last month', ('for off in PLACE.values():', 'for off in (48, 52):')),
    ('the last month takes the amount left', (TURN, TURN + '                        if off == 60:\n                            self.s(self.auth(a), LEFT, 4, 0)\n')),
    ('the date of a request ends the number', (TOKEN, TOKEN + ' and int.from_bytes(rec[8:16], "little") // DAY_NS - self.p.start_day < 31 * (1 + (self.g(h, PLACE[self.cls], 4) >> 5 & 127))')),
    ('the pipeline puts the card in the token\'s place', (PAID, '        if len(self.egress) > before:\n            out = bytearray(self.egress[-1])\n            out[32:40] = bytes(8)\n            out[40:44] = crc_of(out).to_bytes(4, "little")\n            self.egress[-1] = bytes(out)\n' + PAID)),
    ('the number is not in the message', (E, 'msg[24:40] = rec[24:40]', 'msg[24:32] = rec[24:32]')),
    ('a value made for the card is good for its token', (F, ten.RIGHT, 'rec[88:96] in (evidence_b.value(rec), evidence_b.value(rec[:32] + bytes(8) + rec[40:]))')),
]


def planted_module(pairs, cache={}):
    key = repr(pairs)
    if key in cache:
        return cache[key]
    base = ten.planted_module([(E, *p[1:]) if p[0] == E else p[1:] for p in pairs if p[0] in (E, F)])
    src = open(tokens_b.__file__, encoding='utf-8').read()
    for a, b in (p for p in pairs if p[0] not in (E, F)):
        assert src.count(a) == 1, (a, src.count(a))
        src = src.replace(a, b)
    mod = type(sys)('planted_tokens_b')
    mod.__file__ = tokens_b.__file__
    sys.modules['planted_tokens_b'] = mod
    src = src.replace('import front_b as front\nfrom front_b import DAY_NS', 'from front_b import DAY_NS')
    mod.front = base
    exec(compile(src, 'planted_tokens_b', 'exec'), mod.__dict__)
    cache[key] = mod
    return mod


STOPS = (OverflowError, struct.error, AssertionError, ValueError, AttributeError, KeyError)
WHOLE = ('VT2', 'VT3', 'VT4', 'VT7', 'VF3', 'VF4', 'VS6', 'VL5', 'INV-017', 'INV-033', 'STANDIN-083')  # need the ingress, or the egress


def wrong(make, d, recs, right):                            # a planted model that stops is a difference too
    try:
        return state(played(make, d, recs)[0]) != right
    except STOPS:
        return True


def misreadings(n, first=0, last=None):
    cases = [streams.make(s) for s in range(n)]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed, silent = 0, []
    for what, *pairs in W[first:last]:
        make = lambda d, mod=planted_module(pairs): new_b(d, mod)
        hit = [(s, c) for s, (c, r) in enumerate(zip(cases, right)) if wrong(make, *c, r)]
        found = collections.Counter()
        for s, c in hit[:8]:
            try:
                found.update(judged(*c, onto=make, regular=s % 4 == 3))
            except STOPS:
                found['stops'] += 1
        shown = [s.split('.')[0] for s in ex.sections() if ex.wrong(s, make)]
        missed += not hit or not shown
        silent += [what] * (not found)
        one = [k for k in found if k not in WHOLE]
        print(f"{len(hit):5} of {n}  {what}  (invariants, first {min(8, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}{'' if one or not found else ' [none from images alone]'}; "
              f"examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W[first:last]) - missed, 'of', len(W[first:last]), 'misreadings shown by a stream and by an example')
    print(len(silent), 'that no invariant shows:', *silent, sep='\n    ')
    return not missed


def mutants():
    """The rows of the table of mutants in proof-design.md: each misreading, the example it breaks that the fewest others break, and
    whether the invariants say nothing about the wrong tables of that example, with its ingress at hand."""
    secs = {s.split('.')[0]: s for s in ex.sections()}
    makes = [(what, lambda d, mod=planted_module(pairs): new_b(d, mod)) for what, *pairs in W]
    by = {what: [n for n, s in secs.items() if ex.wrong(s, make)] for what, make in makes}
    load = collections.Counter(n for v in by.values() for n in v)
    for what, make in makes:
        plain = [n for n in by[what] if n not in ex.SPECIAL] or by[what]
        n = min(plain, key=lambda e: (load[e], e))
        silent = False
        if n not in ex.SPECIAL:
            d, recs = ex.stream(secs[n])
            t = u(recs[-1], 8, 8)
            recs = [r for i, r in enumerate(recs) for r in (r, *[tokens_a.CHECKPOINT(9_000 + i, u(r, 8, 8))] * (r[22] == 0xFC))] + [tokens_a.CHECKPOINT(99_999, t)]
            try:
                silent = not judged(d, recs, onto=make)
            except STOPS:
                pass
        yield what, n, silent


# -- images that a checker of the invariants is given (proof-design.md section 22) ------------------------------------------
PLANTED = [  # example, (slot, byte, size, planted), what else the checker has, reported
    ('T01', (1, 48, 4, 0x61), '', 'VT1'),                   # a kind without a state
    ('T01', (1, 48, 4, 0x7C), '', 'VT1'),                   # a virtual card in a token's place, state 3
    ('T10', (1, 60, 4, 0x4D06C), '', 'VT1'),                # a merchant that this kind does not have
    ('T10', (1, 56, 4, 100_000_000), '', 'VT1'),
    ('T06', (1, 48, 4, 0x71), 'the ingress', 'VT2'),        # ended by nobody
    ('T10', (1, 56, 4, 1), 'the ingress', 'VT3'),           # one cent too many
    ('T12', (1, 60, 4, 0x6D), 'the ingress', 'VT3'),        # used, and active
    ('T10', (1, 56, 4, 1), '', None),                       # one table says nothing here
    ('T12', (1, 60, 4, 0x6D), '', None),
    ('T06', (1, 48, 4, 0x71), '', None),
    ('T15', (1, 60, 4, 0x4E06E), '', None),
    ('T33', (1, 60, 4, 0x4C), '', 'VT5'),                   # active, and its month is over
    ('T15', (1, 60, 4, 0x4E06E), 'the ingress', 'VT2'),     # locked to merchant 78
]


def planted():
    bad = 0
    for name, (slot, off, size, v), known, want in PLANTED:
        d, recs = ex.stream(ex.named(name))
        recs = recs + [tokens_a.CHECKPOINT(1, u(recs[-1], 8, 8))]
        m = new_a(d)
        h = inv.History(m)
        for r in recs:
            h.feed(r, m.push(r))
        kw = dict(history=h if known == 'the ingress' else None)
        clean = inv.check(m, (), **kw)
        was = u(m.slot(slot).b, off, size)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, (), **kw)})
        ok = not clean and was != v and got == ([want] if want else [])
        bad += not ok
        print('' if ok else 'WRONG', name, 'slot', slot, 'byte', off, 'right', hex(was), 'planted', hex(v), 'with', known or 'the table alone', '- reported', got, 'wanted', want, clean)
    return not bad


# -- single steps: one record, one operator, one slot (proof-design.md section 22.3) ------------------------------------------
def misrouted(rec):
    r = bytearray(rec)
    r[78:80] = (9).to_bytes(2, 'little')
    return tokens_a.seal(bytes(r))


def singles():
    m = new_a({**ex.BASE, 'R': 12})
    t, late = m.START_NS + 10 * streams.H, {'answer_ms': tokens_a.NEVER}
    buy = lambda **kw: tokens_a.shown(tokens_a.carrying(tokens_a.DECIDE(1, m.P0, 100, t, issuer=1, **kw), 3), 6, 2)
    plain = [tokens_a.OPENACC(1, 5_000, 15, t), tokens_a.DECIDE(1, m.P0, 100, t, issuer=1), tokens_a.RECORD(1, m.P0, 100, t, issuer=1),
             tokens_a.CLEAR(1, m.P0, 100, t, issuer=1), tokens_a.PAY(1, m.A, 0, 700, t), tokens_a.LIMIT(1, 3, t), tokens_a.ADVICE(1, m.P0, 100, t, issuer=1)]
    records = {**{'kind %d' % (1 + i): r for i, r in enumerate(plain)},
               **{'issue of class %d' % c: tokens_a.CREDENTIAL(1, c, t, 4 if c == 3 else 1, 3, 0, 10_000 if c == 3 else tokens_a.MOST) for c in (1, 2, 3)},
               **{'end of class %d' % c: tokens_a.CREDENTIAL(1, c, t) for c in (1, 2, 3)}, 'purchase': buy(), 'late purchase': buy(**late)}
    # op_scratch left at zero: byte 1 makes the issuer do as for a wrong route, byte 2 as for a request above its limit
    unnoted = {'purchase, note 1 zero': bytes(misrouted(buy())), 'purchase, note 2 zero': buy()}
    records.update(unnoted)
    empty = struct.pack('<BBHIqQIII', 1, 15, 0, 0, 10**6, 0, 10**6, 0, 0).ljust(64, b'\0')
    contents = {'full': bytes(range(1, 65)), 'open without numbers': empty,
                'open with numbers': empty[:48] + struct.pack('<4I', tokens_a.word(1, 1, 3), tokens_a.word(1, 1, 3), 10_000, tokens_a.word(4, 1, 3))}
    own, seen = {'card.network': range(48, 56), 'card.issuer': range(56, 64)}, collections.defaultdict(list)
    for (what, r), (how, b) in ((x, y) for x in records.items() for y in contents.items()):
        kind = u(r, 20, 2)
        if kind in (2, 12):                                 # what the rules do to an AUTH slot, done to these 64 bytes whatever slot they are
            m.slot(1).b[:] = b
            if what == 'purchase, note 2 zero':
                m.slot(1).b[40:44] = struct.pack('<HH', 1, 1)
            m.egress.clear()
            (m.credential if kind == 12 else m.auth_decide)(r)
            for name, at in own.items():
                if any(m.slot(1).b[i] != b[i] for i in at):
                    seen[name].append((what, how))
    for name in own:
        print(name, 'without the question is seen by:', *('%s over "%s"' % x for x in seen[name]), sep='\n    ')
    first = {n: {w for w, h in seen[n] if h == 'full'} for n in own}
    print('over the first content alone:', {n: sorted(v) for n, v in first.items()})
    return {n: {w for w, _ in v} for n, v in seen.items()} == {'card.network': {'issue of class 1', 'issue of class 2', 'end of class 1', 'end of class 2'},
                                                               'card.issuer': {'issue of class 3', 'end of class 3', 'purchase'}}


# -- vectors -------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: every played example, then seeded ones."""
    for sec in ex.sections():
        if sec.split('.')[0] not in ex.SPECIAL:
            yield sec.split('.')[0], *ex.stream(sec)
    for seed in range(10**6):
        d, recs = streams.make(seed)
        if d['R'] == 12:
            yield f'seed {seed}', d, recs[:250]


def packed(name, d, recs, make):
    return five.pack((None, *state(played(make, d, recs)[0])), recs, d, name)


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        got = [packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
            'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. '
            'numbers: [account, class, I, number]. '
            'Made before the versions were joined, by models that have nothing of versions 7 to 9. The tables, egress records and '
            'dead letters are not true of a program that holds every version up to 12, and no test takes them as expected values '
            'before the file is made again with a model of all of them. The numbers under "numbers" hold as they are. Synthetic '
            'data.')
    g, nums = random.Random(12), []
    for k in range(60):
        I = g.choice((1, 2, 4, 97, 65_535))
        a = g.choice((0, I - 1, I, g.randrange(10**6), g.randrange(min(2**30, 10**8 * I))))
        v = tokens_a.number(a, k % 4, I)
        got = tokens_b.read(v)
        assert got == (k % 4, 1 + a % I, a // I)
        nums.append([a, k % 4, I, v])
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"numbers": [\n' + ',\n'.join(json.dumps(v) for v in nums)
                + '\n],\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(nums), 'numbers,', len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    whole = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))
    bad = [v for v in whole['numbers'] if tokens_a.number(*v[:3]) != v[3] or tokens_b.read(v[3]) != (v[1], 1 + v[0] % v[2], v[0] // v[2])]
    for v in whole['vectors']:
        recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]
        for make in (new_a, new_b):
            if packed(v['name'], v['params'], recs, make) != v:
                bad.append(v['name'])
    print(len(whole['numbers']), 'numbers,', len(whole['vectors']), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted, 'singles': singles,
          'mutants': lambda: [print('| %s | %s |' % (ten.titled(w), n + '. The invariant checker misses it' * m)) for w, n, m in mutants()] and True,
          'write': lambda: write(*(arg or [100])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
