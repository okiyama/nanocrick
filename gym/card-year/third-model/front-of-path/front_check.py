"""Compares front_a and front_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 front_check.py compare [N [FIRST]]  N streams of front_streams.py: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end; the invariants of every version
                                 at every CHECKPOINT; on both models a restart at every barrier, each life from the bytes of a
                                 table alone; FRONT-003 and FRONT-004 (versions 6, 5 and 10 on one course of events); and the
                                 stream without its refused legs, played by version 6, which has to leave the same at every
                                 barrier; it counts whose answer the refusals would have changed, had they left anything
python3 front_check.py hash      both programs for the evidence value against RFC 4231 and against each other
python3 front_check.py misreadings [N [FIRST LAST]]  wrong readings planted in front_b.py and evidence_b.py, those from FIRST to
                                 before LAST when given: in how many of N streams each differs, which invariants reject the wrong tables of the first 8, and which worked examples it
                                 breaks; fails when one shows on no stream or breaks no example
python3 front_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/front-of-path-examples.md
python3 front_check.py raised    raises every number of the examples' results by one and deletes every row, one at a time
python3 front_check.py mutants   the rows of the table of mutants (proof-design.md section 20.7)
python3 front_check.py planted   images with one field another, and what a checker reports (proof-design.md section 20.4)
python3 front_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import re
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('stand-in', 'mid-year-rule', 'approval-life')]
import check as life                                        # the comparison tools of version 4
import limit_check as five                                  # of version 5
import standin_check as six                                 # and of version 6
import evidence_a
import evidence_b
import front_a
import front_b
import front_examples as ex
import front_invariants as inv
import front_streams as streams
from front_a import crc, u

NAMES = six.NAMES
new_a = lambda d, mod=front_a: mod.Model(**d)
new_b = lambda d, mod=front_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table, played, d_ok, lives, state = life.table, five.played, five.d_ok, five.lives, six.state
FRONT = slice(84, 96)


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


def accepted(d, recs):
    """The positions of the authorization legs that the run accepts, with the result of each."""
    m, out = new_a(d), {}
    for i, r in enumerate(recs):
        got = m.push(r)
        if r[22] == 1 and u(r, 20, 2) in (2, 3) and not got.startswith(('dead', 'after')):
            out[i] = front_a.result(r)
    return out


def bare(recs, legs):
    return [streams.put(r, 84, bytes(12)) if i in legs else r for i, r in enumerate(recs)]


def hidden(tab, d, m, network_next=False):
    """A table without `presentation`, and without `network_next` when asked."""
    t = bytearray(tab)
    for h in range(m.P0, m.slot_count):
        t[64 * h + 1] = 0
    for h in range(1, m.A + 1) if network_next else ():
        t[64 * h + 36:64 * h + 38] = bytes(2)
    return bytes(t)


def cut(egress):
    b = bytearray(egress)
    for i in range(0, len(b), 128):
        b[i + 40:i + 44], b[i + 84:i + 96] = bytes(4), bytes(12)
    return bytes(b)


def older(seed, d, recs, seen, bad):
    """FRONT-003 and FRONT-004: the stream with an honest presentation on every leg, and the same without any."""
    g = random.Random(seed)
    legs, honest = accepted(d, recs), []
    choice = {}
    for i, r in enumerate(recs):
        if i in legs:
            choice.setdefault(u(r, 68, 4), g.choice(streams.HONEST))
            honest.append(streams.honest(g, r, *choice[u(r, 68, 4)]))
        elif not (r[22] == 1 and u(r, 20, 2) in (2, 3)):    # a malformed leg stays out: version 6 might take it
            honest.append(r)
    legs = accepted(d, honest)
    assert set(legs.values()) <= {1, 2}
    m = new_a(d)
    ten, less = state(played(new_a, d, honest)[0]), state(played(new_a, {**d, 'R': 6}, bare(honest, legs))[0])
    same = (hidden(ten[0], d, m), cut(ten[1]), ten[2]) == (less[0], cut(less[1]), less[2])
    seen['streams at versions 6 and 10, equal but for the presentation'] += same
    if not same:
        bad.append((seed, 'FRONT-003'))
    prompt = [streams.put(r, 80, bytes(4)) if i in legs else r for i, r in enumerate(honest)]
    prompt = [r for r in prompt if not streams.is_(r, 7)]   # the answer time is not in the message: the values still fit
    legs = accepted(d, prompt)
    ten, less = state(played(new_a, d, prompt)[0]), state(played(new_a, {**d, 'R': 5}, bare(prompt, legs))[0])
    same = set(legs.values()) <= {1, 2} and (hidden(ten[0], d, m, True), cut(ten[1]), ten[2]) == (less[0], cut(less[1]), less[2])
    seen['streams at versions 5 and 10, equal but for the presentation and network_next'] += same
    if not same:
        bad.append((seed, 'FRONT-004'))


def silenced(d, recs, make=new_a):
    """FRONT-038, said without a line of version 10: the refused and the malformed legs are taken out, the presentations of the others
    cleared, and version 6 plays what is left. Whether a leg is one of these is the invariants' reading, not that of a model.
    The slot that a record names and the AUTH slot of its account are compared after every record, so that nothing a refused leg
    leaves can be cleared by a settlement step before anybody looks.
    -> the records after which the two differ, but for the presentations and the dead letters that were taken out."""
    m, x, say, bad, gone = make(d), new_a({**d, 'R': 6}), inv.History(new_a(d)).byte, [], []
    ended = False
    mask = lambda b, h: b[:1] + bytes(h >= x.P0) + b[1 + (h >= x.P0):]
    for i, r in enumerate(recs):
        ours = r[22] == 1 and u(r, 20, 2) in (2, 3)
        k = len(m.dlq)
        m.push(r)
        dead, ended = len(m.dlq) > k, ended or r[22] == 0xFE and len(m.dlq) == k
        if ours and dead and m.dlq[k][45:48] == b'\0\x0b\0' and (not front_a.formed(r) or say(r) >> 5 == 3):
            gone.append(k)
        else:
            if ours and not dead and not ended and say(r) >> 5 == 3:
                bad.append(i)                               # let in although it is refused
            x.push(streams.put(r, 84, bytes(12)) if ours and not dead else r)
        if r[22] != 1:
            bad += [i] * (hidden(table(m), d, x) != table(x))
        elif any(mask(ex.old.raw(m, h), h) != ex.old.raw(x, h) for h in {u(r, 16, 4), u(r, 64, 4)} if h < x.slot_count):
            bad.append(i)
    left = [r for k, r in enumerate(m.dlq) if k not in set(gone)]
    if hidden(table(m), d, x) != table(x) or cut(b''.join(m.egress)) != cut(b''.join(x.egress)) or len(left) != len(x.dlq) or any(p[:40] != q[:40] for p, q in zip(left, x.dlq)):
        bad.append('end')
    return bad


def count_refusals(d, recs, seen):
    """What the refusals change: the same stream without the check, and under the rule that a refused request is answered with 8 and counted."""
    m, blind, old = new_a(d), new_b(d, planted_module(NO_CHECK)), new_b(d, planted_module(ANSWERED))
    for r in recs:
        k = [len(x.egress) for x in (m, blind, old)]
        did = m.push(r)
        blind.push(r)
        old.push(r)
        if r[22] != 1 or u(r, 20, 2) != 2 or u(r, 40, 4) != crc(r) or u(r, 68, 4) < m.P0:
            continue
        when, took = 'late' if u(r, 80, 4) > d['STANDIN_TIMER_MS'] else 'in time', [len(x.egress) > j for x, j in zip((m, blind, old), k)]
        if did == 'dead 11' and front_a.formed(r) and front_a.result(r) == 3:
            seen['refused ' + when] += 1
            seen['refused %s that would have been approved' % when] += took[1]
        seen['approved %s, and declined or ignored if refused requests were answered and counted' % when] += took[0] and not took[2]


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
                seen[f'result {s.presentation >> 5} stored'] += s.presentation > 0
        for make in (new_a, new_b):                         # a restart at every barrier
            stops = d_ok(recs)
            if lives(make, d, recs, [(d['R'], e) for e in stops] + [(d['R'], None)]) != lives(make, d, recs, [(d['R'], None)]):
                bad.append((seed, 'restart at every barrier'))
            seen['restarts'] += len(stops)
        if d['R'] == 10:
            older(seed, d, recs, seen, bad)
            if silenced(d, recs):
                bad.append((seed, 'FRONT-038'))
            count_refusals(d, recs, seen)
        if (seed + 1 - first) % 250 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


def rfc4231():
    """RFC 4231, cases 1 to 7 (the fifth is cut to 128 bits there): (key, message, result)."""
    a20, a131 = b'\xaa' * 20, b'\xaa' * 131
    long = (b'This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed '
            b'before being used by the HMAC algorithm.')
    cases = [(b'\x0b' * 20, b'Hi There', 'b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7'),
             (b'Jefe', b'what do ya want for nothing?', '5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843'),
             (a20, b'\xdd' * 50, '773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe'),
             (bytes(range(1, 26)), b'\xcd' * 50, '82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b'),
             (b'\x0c' * 20, b'Test With Truncation', 'a3b6167473100ee06e0c796c2955552b'),
             (a131, b'Test Using Larger Than Block-Size Key - Hash Key First', '60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54'),
             (a131, long, '9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2')]
    return cases


def hashes():
    import hashlib
    import hmac
    bad = 0
    for k, (key, msg, want) in enumerate(rfc4231(), 1):
        got = evidence_b.hmac256(msg, evidence_b.keyed(key)).hex(), hmac.new(key, msg, hashlib.sha256).hexdigest()
        bad += any(not g.startswith(want) for g in got)
    g = random.Random(4231)
    for n in range(300):
        msg, key = g.randbytes(n), g.randbytes(g.randrange(200))
        bad += evidence_b.sha256(msg) != hashlib.sha256(msg).digest()
        bad += evidence_b.hmac256(msg, evidence_b.keyed(key)) != hmac.new(key, msg, hashlib.sha256).digest()
    for _ in range(2000):
        r = g.randbytes(84) + bytes([g.randrange(1, 7), g.randrange(6)]) + g.randbytes(42)
        bad += evidence_a.value(r) != evidence_b.value(r)
    evidence_b.blocks = 0
    evidence_b.value(r)
    one = evidence_b.blocks
    evidence_b.hmac256(bytes(40), evidence_b.keyed(evidence_b.KEY))
    print('7 vectors of RFC 4231, 300 messages, 2,000 records;', bad, 'differences;', one, 'blocks for a value,', evidence_b.blocks - one, 'with the key')
    return not bad and (one, evidence_b.blocks - one) == (2, 4)


# -- the worked examples: front_examples.py -----------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('front_a', new_a), ('front_b', new_b)):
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


# -- misreadings: pairs of text and text put in its place, in front_b.py or, after 'evidence:', in evidence_b.py ----------
E = 'evidence:'
DUE = '        good = due == BARE and not given or due == VALUE and given and rec[88:96] == evidence_b.value(rec)\n'
RIGHT = 'rec[88:96] == evidence_b.value(rec)'
KEEP = '        return mode + 8 * online + 32 * (due if good else 3)\n'
FORM = 'if mode - 1 not in range(6) or evidence not in range(6) or word >> 16 & 65_535 or value and evidence % 2 == 0:'
DOOR = '            return self.byte < 96                           # the door\n'
STORE = '        if self.R == 10 and not self.g(h, 0, 1) & 1:\n            self.s(h, 1, 1, self.byte)\n'
MSG = 'msg[12:24] = rec[64:76]'
NO_CHECK = [(DOOR, '            return True\n')]
RECORD_LEG = '    def record(self, h, ts, val, merchant, mcc):\n'
DECIDE = '''    def decide(self, rec, a, n, x, issuer):
        if self.R < 10 or self.byte < 96:
            return super().decide(rec, a, n, x, issuer)
        h = self.auth(a)
        place, late = n - self.g(h, 2, 2), int.from_bytes(rec[80:84], "little") > self.p.standin_timer_ms
        if issuer != 1 + a % self.p.issuers or not late and not self.g(h, 0, 1):
            return super().decide(rec, a, n, x, issuer)
        self.refused(h, n)
        if place < 0 or place < 16 and self.g(h, 16, 8) >> 4 * place & 15:
            return
        for off, size in ((4, 2), (36, 2)):
            self.s(h, off, size, max(self.g(h, off, size), n + 1))
        if place < 16:
            self.add(h, 16, 8, 8 << 4 * place)

'''
ANSWERED = [(DOOR, '            return True\n'), (RECORD_LEG, DECIDE + RECORD_LEG)]


def leaves(what):
    """A refused leg that is a dead letter and leaves something all the same: `what`, with the AUTH slot h, the number n and the approval slot q."""
    return (DOOR, '            if self.byte >= 96:\n                q = int.from_bytes(rec[68:72], "little")\n'
            '                a, n = divmod(q - self.ap0, self.p.n)\n                h, late = 1 + a, int.from_bytes(orig[80:84], "little") > self.p.standin_timer_ms\n'
            '                fresh = 0 <= n - self.g(h, 2, 2) < 16 and not self.g(h, 16, 8) >> 4 * (n - self.g(h, 2, 2)) & 15\n'
            '                if %s\n            return self.byte < 96\n' % what), ('            rec = rec[:84] + bytes(12) + rec[96:]\n', '            orig = rec\n            rec = rec[:84] + bytes(12) + rec[96:]\n')


LATE = 'int.from_bytes(orig[80:84], "little") > self.p.standin_timer_ms'
ORIG = ('            rec = rec[:84] + bytes(12) + rec[96:]\n', '            orig = rec\n            rec = rec[:84] + bytes(12) + rec[96:]\n')
W = [
    ('every value is right', (RIGHT, 'True')),
    ('the first four bytes are compared', (RIGHT, 'rec[88:92] == evidence_b.value(rec)[:4]')),
    ('the last bit is not compared', (RIGHT, 'rec[88:95] == evidence_b.value(rec)[:7] and not (rec[95] ^ evidence_b.value(rec)[7]) & 127')),
    ('the value is the end of the hash', (E, 'return hmac256(msg, STATES)[:8]', 'return hmac256(msg, STATES)[24:]')),
    ('the value stands in the record the other way round', (E, 'return hmac256(msg, STATES)[:8]', 'return hmac256(msg, STATES)[7::-1]')),
    ('the label is always CARD', (E, "b'ONLINE' if rec[84] == 6 else ", '')),
    ('the label is of no matter', (RIGHT, 'rec[88:96] in (evidence_b.value(rec), evidence_b.other(rec))'),
     (E, 'def value(rec):\n', "def other(rec):\n    return value(rec, b'CARD\\0\\0' if rec[84] == 6 else b'ONLINE')\n\n\ndef value(rec, label=None):\n"),
     (E, "msg[0:6] = b'ONLINE'", "msg[0:6] = label if label else b'ONLINE'")),
    ('the mode is not in the message', (E, 'msg[8:12] = rec[84:88] ', 'msg[9:12] = rec[85:88] ')),
    ('the authentication is not in the message', (E, 'msg[8:12] = rec[84:88] ', 'msg[8] = rec[84] ')),
    ('the account is not in the message', (E, MSG, 'msg[16:24] = rec[68:76]')),
    ('the request number is not in the message', (E, MSG, 'msg[12:16], msg[20:24] = rec[64:68], rec[72:76]')),
    ('the merchant is not in the message', (E, MSG, 'msg[12:20] = rec[64:72]')),
    ('the amount is not in the message', (E, 'msg[24:40] = rec[24:40]', 'msg[32:40] = rec[32:40]')),
    ('account and approval slot are exchanged', (E, MSG, 'msg[12:24] = rec[68:72] + rec[64:68] + rec[72:76]')),
    ('the amount has its first byte last', (E, 'msg[24:40] = rec[24:40]', 'msg[24:40] = rec[24:32][::-1] + rec[32:40]')),
    ('the category is in the message', (E, 'msg[24:40] = rec[24:40]', 'msg[24:40] = rec[24:38] + rec[76:78]')),
    ('secondary_value is left off the end', (E, 'msg = bytearray(40)', 'msg = bytearray(32)'), (E, 'msg[24:40] = rec[24:40]', 'msg[24:32] = rec[24:32]')),
    ('the key is hashed first', (E, 'STATES = keyed(KEY)', 'STATES = keyed(sha256(KEY))')),
    ('a wrong value is a claim', (KEEP, '        return mode + 8 * online + 32 * (due if good else 2 if given and due == VALUE else 3)\n')),
    ('a missing value is a claim', (KEEP, '        return mode + 8 * online + 32 * (due if good else 2 if not given and due == VALUE else 3)\n')),
    ('a swipe with a value is a claim', (KEEP, '        return mode + 8 * online + 32 * (due if good else 2 if due == BARE else 3)\n')),
    ('a value of zero counts as absent', ('rec[85] % 2\n', 'rec[85] % 2 and any(rec[88:96])\n')),
    ('a request without proof is refused', (KEEP, '        return mode + 8 * online + 32 * (due if good and due == VALUE else 3)\n')),
    ('an authentication without a result is refused', (' (6, 1): BARE,', '')),
    ('a chip with an online authentication is proven', ('(2, 0): VALUE,', '(2, 0): VALUE, (1, 2): VALUE,')),
    ('a mode of 0 is a claim', ('mode - 1 not in range(6)', 'mode not in range(7)'), ('(3, 0): BARE,', '(3, 0): BARE, (0, 0): BARE,')),
    ('the two kept bytes are not read', (' or word >> 16 & 65_535', '')),
    ('a value without its bit is not read', (' or value and evidence % 2 == 0', '')),
    ('the bytes behind the value are not read', ('rec = rec[:84] + bytes(12) + rec[96:]', 'rec = rec[:84] + bytes(44)')),
    ('version 6 reads the presentation', ('if self.R == 10 and cat in (2, 3):', 'if self.R >= 6 and cat in (2, 3) and rec[84]:')),
    ('a refused request is answered with 8 and counted', *ANSWERED),
    ('only a request in time is checked', ORIG, (DOOR, '            return self.byte < 96 or ' + LATE + '\n')),
    ('only a late request is checked', ORIG, (DOOR, '            return self.byte < 96 or not ' + LATE + '\n')),
    ('only the decision leg is checked', (DOOR, '            return self.byte < 96 or cat == 3\n')),
    ('only the record leg is checked', (DOOR, '            return self.byte < 96 or cat == 2\n')),
    ('a leg without a route is not checked', (DOOR, '            return self.byte < 96 or int.from_bytes(rec[78:80], "little") != 1 + (int.from_bytes(rec[64:68], "little") - 1) % self.p.issuers\n')),
    ('an account that is not open is not checked', (DOOR, '            return self.byte < 96 or not self.g(int.from_bytes(rec[64:68], "little"), 0, 1)\n')),
    ('a refused leg is dropped without a trace', (DOOR, '            if self.byte >= 96:\n                self.dead = lambda *_: self.__dict__.pop("dead")\n' + DOOR)),
    ('a refused request raises network_next', *leaves('cat == 2: self.s(h, 36, 2, max(self.g(h, 36, 2), n + 1))')),
    ('a refused request raises window_next', *leaves('cat == 2: self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))')),
    ('a refused request takes a log entry', *leaves('cat == 2 and fresh: self.add(h, 16, 8, 8 << 4 * (n - self.g(h, 2, 2)))')),
    ('a refused request is counted by the request limit', *leaves('cat == 2: self.refused(h, n)')),
    ('a refused late request is counted by the network', *leaves('cat == 2 and late: self.add(h, 32, 4, val); self.add(h, 38, 1, 1)')),
    ('beyond the log a refused late request is counted by the network', *leaves('cat == 2 and late and n - self.g(h, 2, 2) > 15: self.add(h, 32, 4, val); self.add(h, 38, 1, 1)')),
    ('a refused request is held in the window', *leaves('cat == 2: self.add(h, 28, 4, val)')),
    ('a refused request takes the approval', *leaves('cat == 3 and not self.g(q, 0, 1) & 1: self.s(q, 0, 1, self.g(q, 0, 1) | 1); self.s(q, 49, 1, 8)')),
    ('a refused record leg withdraws the approval', *leaves('cat == 3 and self.g(q, 48, 1) == 1: self.s(q, 48, 1, 3)')),
    ('a refused request is emitted', *leaves('cat == 2: self.egress.append(bytes(orig[:22] + bytes([2]) + orig[23:]))')),
    ('the approval keeps no result', (STORE, STORE.replace('self.byte)', 'self.byte % 32)'))),
    ('bit 7 says that a value was there', ('            self.byte = self.seen(rec)\n', '            self.byte, self.given = self.seen(rec), rec[85] % 2\n'),
     (STORE, STORE.replace('self.byte)', 'self.byte + 128 * self.given)'))),
    ('authentication and result change places', (STORE, STORE.replace('self.byte)', 'self.byte % 8 + (self.byte >> 5 << 3) + (self.byte >> 3 & 3) * 32)'))),
    ('a second record leg is stored', (STORE, STORE.replace(' and not self.g(h, 0, 1) & 1', ''))),
]


def planted_module(pairs, cache={}):
    key = repr(pairs)
    if key in cache:
        return cache[key]
    mods = {}
    for name, real in (('evidence_b', evidence_b), ('front_b', front_b)):
        src = open(real.__file__, encoding='utf-8').read()
        for p in pairs:
            if (p[0] == E) != (name == 'evidence_b'):
                continue
            a, b = p[-2:]
            assert src.count(a) == 1, (a, src.count(a))
            src = src.replace(a, b)
        mod = type(sys)('planted_' + name)
        mod.__file__ = real.__file__
        sys.modules['planted_' + name] = mod
        if name == 'front_b':
            src = src.replace('import evidence_b\n', '')
            mod.evidence_b = mods['evidence_b']
        exec(compile(src, 'planted_' + name, 'exec'), mod.__dict__)
        mods[name] = mod
    cache[key] = mods['front_b']
    return cache[key]


STOPS = (OverflowError, struct.error, AssertionError, ValueError, AttributeError)


def misreadings(n, first=0, last=None):
    cases = [streams.make(s) for s in range(n)]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed, silent = 0, []
    for what, *pairs in W[first:last]:
        make = lambda d, mod=planted_module(pairs): new_b(d, mod)

        def wrong(d, recs):                                 # a planted model that stops is a difference too
            try:
                return state(played(make, d, recs)[0])
            except STOPS:
                return None
        hit = [(s, c) for s, (c, r) in enumerate(zip(cases, right)) if wrong(*c) != r]
        found = collections.Counter()
        for s, c in hit[:8]:
            if wrong(*c):
                bad = judged(*c, onto=make, regular=s % 4 == 3)
                found.update(bad)
        shown = [s.split('.')[0] for s in ex.sections() if broken(s, make)]
        apart = sum(bool(silenced(*c, make)) for s, c in hit[:8] if c[0]['R'] == 10 and wrong(*c))
        missed += not hit or not shown
        one = {v for v in found if v not in ('VF2', 'VF3', 'VF4', 'VS6', 'VL5', 'INV-017', 'INV-033', 'STANDIN-083')}
        silent += [what] * (not one)
        print(f"{len(hit):5} of {n}  {what}  (invariants, first {min(8, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; without its refused legs: {apart}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W[first:last]) - missed, 'of', len(W[first:last]), 'misreadings shown by a stream and by an example')
    print(len(silent), 'that no invariant shows which reads one table alone:', *silent, sep='\n    ')
    return not missed


def titled(w):
    w = re.sub(r'(\w+_\w+)', r'`\1`', w)
    return w if w[0] == '`' else w[0].upper() + w[1:]


def as_front_case(sec):
    """(parameters, records) of an example with the CHECKPOINTs of PROOF-1703: after each TICK, at each row of state and at the end."""
    d, evs = ex.events(sec)
    recs = []
    for t, _, kind, b in evs:
        if kind == 'kill':                                  # what follows is said twice
            break
        recs += [b] * bool(b)
        if kind in ('tick', 'state') and recs[-1][22] != 0xFF:
            recs.append(front_a.CHECKPOINT(9_000 + len(recs), t))
    return d, recs if recs[-1][22] == 0xFF else recs + [front_a.CHECKPOINT(99_999, u(recs[-1], 8, 8))]


def mutants():
    """The rows of the table of mutants in proof-design.md section 20.7: each misreading, the example it breaks that the fewest
    others break, and whether the invariants say nothing about the wrong tables of that example, with its ingress at hand."""
    secs = {s.split('.')[0]: s for s in ex.sections()}
    makes = [(what, lambda d, mod=planted_module(pairs): new_b(d, mod)) for what, *pairs in W]
    by = {what: [n for n, s in secs.items() if broken(s, make)] for what, make in makes}
    load = collections.Counter(n for v in by.values() for n in v)
    for what, make in makes:
        plain = [n for n in by[what] if n not in ex.SPECIAL and n not in ('F28', 'F29')] or by[what]
        n = min(plain, key=lambda e: (load[e], e))
        silent = False
        if n not in ex.SPECIAL:
            d, recs = as_front_case(secs[n])
            silent = not judged(d, recs, onto=make)
        yield what, n, silent


def broken(sec, make):
    return ex.wrong(sec, make)


# -- images that a checker of the invariants is given (proof-design.md section 20) ----------------------------------------
PLANTED = [  # example, (slot, byte, size, planted), what else the checker has, reported
    ('F27', (7, 1, 1, 33), '', 'VF1'),                      # no record leg yet
    ('F05', (7, 1, 1, 0), '', 'VF1'),
    ('F05', (7, 1, 1, 35), '', 'VF1'),                      # a swipe that is proven
    ('F05', (7, 1, 1, 195), '', 'VF1'),                     # bit 7
    ('F05', (7, 1, 1, 71), '', 'VF1'),                      # mode 7
    ('F05', (7, 1, 1, 99), '', 'VF1'),                      # a refused leg that was stored
    ('F05', (7, 1, 1, 68), 'the ingress', 'VF3'),           # keyed, not swiped
    ('F11', (7, 49, 1, 8), 'the ingress', 'VF2'),           # a refused request that was answered
    ('F05', (1, 36, 2, 3), 'the ingress', 'VF4, VS1'),      # network_next as if request 2 had counted
    ('F05', (7, 1, 1, 68), '', None),                       # one table says nothing here
    ('F11', (7, 49, 1, 8), '', None),
]


def planted():
    bad = 0
    for name, (slot, off, size, v), known, want in PLANTED:
        d, recs = ex.stream(ex.named(name))
        if name != 'F27':
            recs = recs + [front_a.CHECKPOINT(1, u(recs[-1], 8, 8))]
        m = new_a(d)
        h = inv.History(m)
        for r in recs:
            h.feed(r, m.push(r))
            if r[22] == 0xFF:
                break
        kw = dict(history=h if known == 'the ingress' else None)
        clean = inv.check(m, (), **kw)
        was = u(m.slot(slot).b, off, size)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, (), **kw)})
        ok = not clean and was != v and got == (want.split(', ') if want else [])
        bad += not ok
        print('' if ok else 'WRONG', name, 'slot', slot, 'byte', off, 'right', was, 'planted', v, 'with', known or 'the table alone', '- reported', got, 'wanted', want)
    return not bad


# -- vectors -------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: every played example, one stream with each of the 64 bits of a value changed, seeded ones."""
    for sec in ex.sections():
        if sec.split('.')[0] not in ex.SPECIAL:
            yield sec.split('.')[0], *ex.stream(sec)
    d = {**ex.BASE, 'N': 80}
    t = front_a.ts('2028-01-01T09:30')
    P0 = new_a(d).P0
    recs = [front_a.OPENACC(1, 100_000, 15, t - 10 * ex.H)]
    for k in range(65):
        app = P0 + k
        good = front_a.shown(front_a.DECIDE(1, app, 100, t, merchant=77, mcc=5411, issuer=1), 1 + k % 2)
        v = int.from_bytes(good[88:96], 'little') ^ (1 << k if k < 64 else 0)
        for r in (good, front_a.RECORD(1, app, 100, t, merchant=77, mcc=5411, issuer=1)):
            recs.append(streams.put(streams.put(r, 84, good[84:86]), 88, v.to_bytes(8, 'little')))
        if k % 16 == 15:
            recs.append(front_a.TICK(t + (k // 16 + 1) * ex.H))
    yield 'each bit of the value', d, recs + [front_a.TICK(t + 6 * ex.H)]
    for seed in range(10**6):
        d, recs = streams.make(seed)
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
            'values: [message of 40 bytes, HMAC-SHA-256 under EVIDENCE_KEY]; the evidence value is the first 8 bytes. '
            'Made before the versions were joined, by models that have nothing of versions 7 to 9. The tables, egress records and '
            'dead letters are not true of a program that holds every version up to 10, and no test takes them as expected values '
            'before the file is made again with a model of all of them. The values under "values" hold as they are. Synthetic data.')
    g, vals = random.Random(10), []
    for k in range(60):
        r = bytearray(front_a.DECIDE(1 + g.randrange(50), g.randrange(1, 2**32), g.choice((1, 99_999_999, g.randrange(1, 10**8))), 0, merchant=g.randrange(2**32)))
        r[84], r[85] = 1 + k % 6, (1, 5)[k % 6 == 5]
        msg = evidence_a.message(r[84], r[85], u(r, 64, 4), u(r, 68, 4), u(r, 72, 4), u(r, 24, 8), second=g.choice((0, 0, 2**64 - 1, g.randrange(2**64))))
        vals.append([msg.hex(), evidence_b.hmac256(msg, evidence_b.STATES).hex()])
        assert vals[-1][1].startswith(evidence_a.tag(msg).hex())
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"evidence_key": "' + evidence_a.KEY.hex() + '",\n"values": [\n'
                + ',\n'.join(json.dumps(v) for v in vals) + '\n],\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(vals), 'values,', len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    whole = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))
    bad, seen = [], collections.Counter()
    import hashlib
    import hmac
    for msg, mac in whole['values']:
        m, key = bytes.fromhex(msg), bytes.fromhex(whole['evidence_key'])
        if {hmac.new(key, m, hashlib.sha256).hexdigest(), evidence_b.hmac256(m, evidence_b.keyed(key)).hex()} != {mac}:
            bad.append(msg)
    for v in whole['vectors']:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            if packed(v['name'], d, recs, make) != v:
                bad.append(v['name'])
        m = played(new_a, d, recs)[0]
        got = [m.approval(a, n) for a in range(m.A) for n in range(m.N)]
        seen.update([f"version {d['R']}"] + [f'with a result {k}' for k in (1, 2) if any(q.presentation >> 5 == k for q in got)]
                    + ['with a refused leg'] * any(e[46] == 11 and e[45] == 0 and streams.is_(e, 2, 3) and front_a.formed(e) and front_a.result(e) == 3 for e in m.dlq))
    print(len(whole['values']), 'values,', len(whole['vectors']), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'hash': hashes, 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted,
          'mutants': lambda: [print('| %s | %s |' % (titled(w), n + '. The invariant checker misses it' * m)) for w, n, m in mutants()] and True, 'write': lambda: write(*(arg or [100])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
