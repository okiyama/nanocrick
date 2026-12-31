"""Compares numbers_a and numbers_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 numbers_check.py compare [N [FIRST]]  N streams of numbers_streams.py: the addressed slot after every data record, the table
                                 after every control record, numbers.bin at every barrier, egress and dead letters at the end; VN1
                                 to VN6 at every CHECKPOINT; the twin stream (card-numbers-design.md section 7.1) under version 12
                                 with that version's own model A and invariants; and on both models a restart at every barrier,
                                 from a table and a file alone, once with the file as it was then and once with a longer one
python3 numbers_check.py misreadings [N [FIRST LAST]]  wrong readings planted in numbers_b.py, those from FIRST to before LAST when
                                 given: in how many of N streams each differs, which invariants reject what it leaves on the first
                                 4, and which worked examples it breaks; fails when one shows on no stream or breaks no example
python3 numbers_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/card-numbers-examples.md
python3 numbers_check.py raised    raises every number of the examples' results by one and deletes every row, one at a time
python3 numbers_check.py twelve    the examples of version 12 with drawn numbers: which come out otherwise, and how
python3 numbers_check.py bits      each bit of a committed file changed, one at a time: both models refuse every one
python3 numbers_check.py mutants   the rows of the table of mutants (proof-design.md section 31)
python3 numbers_check.py planted   files and images with one thing another, and what a checker reports (proof-design.md section 31)
python3 numbers_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import tokens_check as twelve                               # the comparison tools of version 12 and of the versions before
import evidence_a
import numbers_a
import numbers_b
import numbers_examples as ex
import numbers_invariants as inv
import numbers_kills as kills
import numbers_streams as streams
from numbers_a import seal, u

life, five, NAMES = twelve.life, twelve.five, twelve.NAMES
table, d_ok = life.table, five.d_ok
new_a = lambda d, mod=numbers_a: mod.Model(**d)
new_b = lambda d, mod=numbers_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


def state(m):
    return table(m), b''.join(m.egress), b''.join(m.dlq)


def run(make, d, recs):
    """-> state at the end, {barrier: committed file}"""
    m, files = make(d), {}
    good = set(d_ok(recs))
    for i, r in enumerate(recs):
        m.push(r)
        if i in good:
            files[i] = m.disk[:m.committed]
    return state(m), files


def lives(make, d, recs, longer):
    """The stream with a kill after every accepted CHECKPOINT. longer: each restart finds the file as the next barrier will leave it,
    and half an entry behind that."""
    whole = run(make, d, recs)[1]
    stops, i, last, egress, dlq, files = d_ok(recs), 0, None, [], [], {}
    for k, stop in enumerate(stops + [None]):
        m = make(d)
        if last:
            disk = (whole[stop] if stop is not None else whole[stops[-1]]) + b'\7' * 17 if longer else last[2]
            m.load(last[0], last[1], disk, len(last[2]), i)
        m.egress, m.dlq = egress, dlq
        while i < len(recs):
            m.push(recs[i])
            i += 1
            if i - 1 == stop:
                files[stop] = m.disk[:m.committed]
                last = table(m), u(recs[stop], 0, 8), files[stop]
                break
    return state(m), files


def harmed(make, d, recs):
    """What a start says to the file of the last barrier when something has happened to it: one word for each harm."""
    m, at = make(d), None
    for i, r in enumerate(recs):
        before = getattr(m, 'epoch', None), getattr(m, 'ckpt', None)
        m.push(r)
        if (getattr(m, 'epoch', None), getattr(m, 'ckpt', None)) != before:
            at = table(m), u(r, 0, 8), m.disk[:m.committed], i + 1
    if not at or len(at[2]) < 64:
        return ()
    t, epoch, good, index = at
    n, last = len(good), len(good) - 32
    bent = lambda i, x: good[:i] + bytes([good[i] ^ x]) + good[i + 1:]
    harms = [good, good + b'\1', good[:-1], good[:-32], b'', None, bent(0, 1), bent(n // 64 * 32 + 10, 128), bent(last + 13, 1), bent(last + 16, 1), bent(last + 24, 1),
             bent(last + 28, 1), bent(last + 31, 64), good[32:64] + good[:32] + good[64:],
             b''.join(numbers_a.entry(d['RUN_TAG'] ^ 1, k, *struct.unpack_from('<QIBB', good, 32 * k), u(good, 32 * k + 16, 8)) for k in range(n // 32))]
    said = []
    for disk in harms:
        try:
            make(d).load(t, epoch, disk, n, index)
            said.append('goes on')
        except Exception as e:
            said.append(type(e).__name__)
    try:
        make(d).load(t, epoch, good, n - 1, index)
        said.append('goes on')
    except Exception as e:
        said.append(type(e).__name__)
    return tuple(said)


def twin(d, recs):
    """The stream as version 12 can read it (card-numbers-design.md section 7.1), from what model A makes of each record. A request
    that finds no account, and a creation that is malformed for its number, are malformed there as well."""
    m, out = new_a(d), []
    for r in recs:
        n, kind = len(m.dlq), u(r, 20, 2) if r[22] == 1 else 0
        host = m.host(r) if r[22] == 1 and not m.ended else 0
        inside = r if m.ended or host else m.resolve(r)
        did = m.push(r)
        if kind not in (1, 2, 3, 12) or host or did == 'after-end':
            out.append(r)
            continue
        v, acc = u(inside, 32, 8), u(inside, 16 if kind in (1, 12) else 64, 4)
        c = v // 10**14 % 10
        if len(m.dlq) > n:
            t = inside[:127] + b'\1'
        else:
            t = inside[:32] + (numbers_a.number(acc - 1, c, m.I) if c else 0).to_bytes(8, 'little') + inside[40:]
            if kind in (2, 3) and inside[85] & 1:
                w = evidence_a.value(t)
                w = w if inside[88:96] == evidence_a.value(inside) else inside[88:96] if inside[88:96] != w else bytes([w[0] ^ 1]) + w[1:]
                t = t[:88] + w + t[96:]
        out.append(seal(t) if t[44] & 1 else t)
    return {**d, 'R': 12}, out


def sound(m, r):
    """Whether version 12 accepts this opening or CREDENTIAL once its own number stands in the place of the drawn one."""
    slot, v = u(r, 16, 4), u(r, 32, 8)
    if m.host(r) or not 1 <= slot <= m.A:
        return False
    if u(r, 20, 2) == 1:
        return bool(numbers_a.front_a.Model.application(m, r[:32] + bytes(8) + r[40:]))
    c = v // 10**14 % 10
    return 0 < c < 4 and bool(numbers_a.tokens.Model.credential_ok(m, r[:32] + numbers_a.number(slot - 1, c, m.I).to_bytes(8, 'little') + r[40:]))


def judged(d, recs, make=new_a):
    """Violated lines of VN1 to VN6, in one life and in as many as there are barriers: a restart can hide a fault as well as show one."""
    return in_lives(d, recs, make, False) | in_lives(d, recs, make, True)


def in_lives(d, recs, make, restarts):
    """The same at every barrier over what `make` leaves, with model A's bookkeeping beside it.  With `restarts` the run is killed after
    every accepted CHECKPOINT: the next life finds the file as the next barrier will leave it, and half an entry behind that."""
    m, bad, h, earlier, o = new_a(d), set(), inv.History(), None, make(d)
    good = d_ok(recs)
    whole = run(make, d, recs)[1]
    after = dict(zip(good, good[1:]))
    for i, r in enumerate(recs):
        ended, k = m.ended, len(o.dlq)
        mine = u(r, 20, 2) in (1, 12) and r[22] == 1 and not ended and sound(m, r)
        m.push(r)
        o.push(r)
        h.feed(i, r, o.dlq[-1] if len(o.dlq) > k else None, ended, mine)
        if i not in whole:
            continue
        t, keep, disk = table(o), {k: bytes(s.b) for k, s in m.slots.items()}, o.disk[:o.committed]
        for k in range(m.slot_count):
            m.slot(k).b[:] = t[64 * k:64 * k + 64]
        bad.update(x.split()[0] for x in inv.check(m, disk, i, h, o.egress, earlier))
        earlier = disk
        for k, s in m.slots.items():
            s.b[:] = keep.get(k, bytes(64))
        if not restarts:
            continue
        egress, dlq, o = o.egress, o.dlq, make(d)
        try:
            o.load(t, u(r, 0, 8), whole.get(after.get(i), disk) + b'\7' * 17, len(disk), i + 1)
        except Exception as e:
            if type(e).__name__ != 'Damaged':
                raise
            return bad                                      # a start that refuses leaves nothing to judge
        o.egress, o.dlq = egress, dlq
    return bad


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] < 21:                                     # the versions before are theirs, byte for byte
            if state(five.played(new_a, d, recs)[0]) != state(five.played(twelve.new_a, d, recs)[0]):
                bad.append((seed, 'a version below 21'))
            continue
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        x, y = run(new_a, d, recs), run(new_b, d, recs)
        said = harmed(new_a, d, recs)
        if said != harmed(new_b, d, recs) or said and said != ('goes on',) * 2 + ('Damaged',) * 14:
            diffs.append((seed, 'harm', said))
        seen['harmed files'] += len(said)
        if x != y:
            diffs.append((seed, 'files'))
        bad += [(seed, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(d_ok(recs))
        seen['entries'] += len(a.disk) // 32
        seen['entries without a number'] += sum(not e[3] for e in inv.entries(a.disk))
        for r in recs:
            seen['requests'] += r[22] == 1 and u(r, 20, 2) == 2
        for r in a.dlq:
            if u(r, 20, 2) == 2 and u(r, 46, 2) == 11:
                seen['requests that find no account' if u(r, 16, 4) == 0 else 'requests rejected with their account'] += 1
        for r in a.egress:
            seen['approved, class %d' % a.cls(r)] += 1
        for make, whole in ((new_a, x), (new_b, y)):
            for longer in (False, True):
                if lives(make, d, recs, longer) != whole:
                    bad.append((seed, 'restart at every barrier' + ', a longer file' * longer))
                seen['restarts'] += len(d_ok(recs))
        d12, old = twin(d, recs)
        z = five.played(twelve.new_a, d12, old)[0]
        cut = lambda e: b''.join(r[:32] + r[44:88] + r[96:] for r in e)
        if table(z) != x[0][0] or cut(z.egress) != cut(a.egress) or [r[45:48] for r in z.dlq] != [r[45:48] for r in a.dlq]:
            bad.append((seed, 'the twin stream at version 12'))
        bad += [(seed, 'twin ' + v) for v in twelve.judged(d12, old)]
        seen['twin streams at version 12'] += 1
        if (seed + 1 - first) % 50 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


# -- the worked examples: numbers_examples.py ----------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('numbers_a', new_a), ('numbers_b', new_b)):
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


def older():
    """The examples of version 12 whose outcome is another at version 21, by both models."""
    a, b = ex.twelve(new_a), ex.twelve(new_b)
    other = [n for n, err in a.items() if err]
    print(len(a), 'examples of version 12 played at version 21;', len(other), 'come out otherwise:', *other)
    return other if a == b else None


def bits():
    m, t = ex.fresh(new_a)
    m.push(numbers_a.CHECKPOINT(1, t))
    good, kept = m.disk, []
    for i in range(8 * len(good)):
        disk = bytearray(good)
        disk[i // 8] ^= 1 << i % 8
        for make in (new_a, new_b):
            try:
                make(ex.BASE).load(m.table(), 1, bytes(disk), len(good), 4)
                kept.append(i)
            except (numbers_a.Damaged, numbers_b.Damaged):
                pass
    print(8 * len(good), 'bits changed;', len(kept), 'not refused')
    return not kept


# -- misreadings: pairs of text and text put in its place, in numbers_b.py --------------------------------------------------
FIRST = '        return all((q[1], q[2]) != (self.past[i][1], self.past[i][2]) for q in self.past[:i])\n'
BINDS = '        return self.past[i][4] and self.first(i) and not any(q[3] == self.past[i][3] and self.binds(j) for j, q in enumerate(self.past[:i]))\n'
OWNER = '        return next((q[1] for i, q in enumerate(self.past) if q[3] == v and self.binds(i)), 0)\n'
NOT = '        if not slot or any(r[16:20]) or any(r[64:68]) or n >= self.p.n:\n            return with_crc(r[:16] + bytes(4) + r[20:]) if any(r[16:20]) else r\n'
KEEP = "            self.past.append((self.at, le(real[16:20]), v // 10**14 % 10, v, cat == 1 or real[64] == 1))\n"
SWAP = '        return with_crc(r[:16] + (slot if r[20] == 2 else app)'
FORM = 'if not got or got[0] not in due or not 1 <= slot <= self.p.a or got[1] != 1 + (slot - 1) % self.p.issuers:'
LOAD = '        self.disk = disk[:committed]\n        for k in range(0, committed, 32):\n'
SHORT = 'if committed % 32 or committed > 128 * self.p.a or disk is None or len(disk) < committed:'
SUM = "if any(e[28:]) or le(e[24:28]) != check(self.p.run_tag.to_bytes(8, 'little') + (k // 32).to_bytes(8, 'little') + e[:24]):"
READ = '            self.past.append((le(e[16:24]), le(e[8:12]), e[12], le(e[:8]), e[13] == 1))\n'
OUT = "            self.egress[-1] = with_crc(real[:22] + b'\\2' + real[23:])\n"
DEAD = '            self.dlq[-1] = real[:45] + self.dlq[-1][45:48] + real[48:]\n'
RIGHT = 'right = real[88:96] == value(real)'
FILE = '            if self.first(i):\n'
FOUND = '    def found(self, r):\n'
OPEN = '''    def seen(self, rec):
        """A refused leg goes through the door of version 10, with its byte."""
        got = super().seen(rec)
        late = le(rec[80:84]) > self.p.standin_timer_ms
        return type('Open', (int,), {'__lt__': lambda a, b: True})(got) if got >= 96 and (%s) else got

'''
EIGHT = '''    def say(self, h, n, code):
        return super().say(h, n, 8 if self.resolving and self.byte >> 5 == 3 else code)

'''
CAME = '        elif ours and cat in (1, 12):                       # it came through, so it settles its place unless that is settled\n'
KNOWN = '        if ours and cat in (2, 3) and rec[44] == 1:\n            real = rec = self.found(rec)\n'
W = [
    # who settles a place, and whose a number is
    ('a later issue replaces the first', (FIRST, FIRST.replace('self.past[:i]', 'self.past[i + 1:]'))),
    ('a place is never settled', (FIRST, '        return True\n')),
    ('a place is settled by a number and not by an end', (FIRST, FIRST.replace('for q in self.past[:i])', 'for q in self.past[:i] if q[4])'))),
    ('an account has one place', (FIRST, FIRST.replace('(q[1], q[2]) != (self.past[i][1], self.past[i][2])', 'q[1] != self.past[i][1]'))),
    ('an end binds its number', (KEEP, KEEP.replace('cat == 1 or real[64] == 1', 'True'))),
    ('an end takes the number out of the list', (OWNER, OWNER.replace('self.binds(i))', 'self.binds(i) and not any(p[1:3] == q[1:3] and not p[4] for p in self.past))'))),
    ('a number goes to the last account that had it', (BINDS, '        return self.past[i][4] and self.first(i) and not any(q[3] == self.past[i][3] and q[4] and self.first(j) for j, q in enumerate(self.past) if j > i)\n')),
    ('a number that is bound elsewhere does not settle the place', (FILE, '            if self.first(i) and (self.binds(i) or not self.past[i][4]):\n'),
     (FIRST, '        return all((q[1], q[2]) != (self.past[i][1], self.past[i][2]) or q[4] and self.first(j) and not self.binds(j) for j, q in enumerate(self.past[:i]))\n')),
    ('an opening does not bind its number', (KEEP, KEEP.replace('cat == 1 or real[64] == 1', 'cat == 12 and real[64] == 1'))),
    ('a rejected record settles its place', (DEAD + CAME, DEAD + CAME.replace('elif', 'if'))),
    ('a creation outside the year settles its place', (DEAD + CAME, DEAD + CAME.replace('elif ours', 'if ours').replace('(1, 12):', '(1, 12) and (len(self.dlq) == died or not self.open_ns <= le(real[8:16]) < self.end_ns):'))),
    ('the places of two accounts seven apart are one', (FIRST, FIRST.replace('q[1], q[2]', 'q[1] % 7, q[2]').replace('self.past[i][1], self', 'self.past[i][1] % 7, self'))),
    ('where there are more than nine accounts, an opening settles the place of the next', (FIRST, FIRST.replace('for q in', 'and not (self.p.a > 9 and q[2] == 0 and (q[1] + 1, 0) == (self.past[i][1], self.past[i][2])) for q in'))),
    ('an account that is not open has no numbers', (OWNER, OWNER.replace('self.binds(i))', 'self.binds(i) and any(p[1] == q[1] and p[2] == 0 for p in self.past))'))),
    # the swap
    ('a request may name its account beside the number', (NOT, NOT.replace(' or any(r[16:20]) or any(r[64:68])', ''))),
    ('the account slot of a request is not looked at', (NOT, NOT.replace(' or any(r[64:68])', ''))),
    ('an unknown number leads to the first account', (OWNER, OWNER.replace(', 0)', ', 1)'))),
    ('a request number equal to N has a place', (NOT, NOT.replace('>=', '>'))),
    ('the last request number has no place', (NOT, NOT.replace('n >= self.p.n', 'n >= self.p.n - 1'))),
    ('a request without an account keeps the slot that it named', (NOT, '        if not slot or any(r[16:20]) or any(r[64:68]) or n >= self.p.n:\n            return r\n')),
    ('the record leg goes to the account\'s own slot', (SWAP, '        return with_crc(r[:16] + slot')),
    ('two numbers are one when their low 32 bits agree', (OWNER, OWNER.replace('q[3] == v', '(q[3] ^ v) % 2**32 == 0'))),
    ('the CRC is not computed again', ('        return with_crc(r[:16] + (slot if r[20] == 2 else app).to_bytes(4, \'little\') + r[20:64] + slot.to_bytes(4, \'little\') + app.to_bytes(4, \'little\') + r[72:])',
                                       '        return r[:16] + (slot if r[20] == 2 else app).to_bytes(4, \'little\') + r[20:64] + slot.to_bytes(4, \'little\') + app.to_bytes(4, \'little\') + r[72:]')),
    ('a request without a CRC is resolved', ('rec[44] == 1:\n            real', 'rec[44] < 2:\n            real'), ('def with_crc(r):\n', 'def with_crc(r):\n    r = r[:44] + b"\\1" + r[45:]\n')),
    ('a damaged request is resolved', ('if ours and cat in (2, 3) and rec[44] == 1:', 'if rec[22] == 1 and cat in (2, 3) and rec[44] == 1 and le(rec[16:20]) < self.slots:')),
    ('the value is judged on the record as it came', (KNOWN, KNOWN.replace('real = rec = self.found(rec)', 'came, real = rec, self.found(rec)\n            rec = real')), (RIGHT, 'right = real[88:96] == value(self.came(real))'),
     ('    def found(self, r):', '    def came(self, r):\n        return r[:64] + bytes(4) + (le(r[68:72]) - self.ap0 & 0xFFFFFFFF if le(r[68:72]) < self.ap0 else (le(r[68:72]) - self.ap0) % self.p.n).to_bytes(4, "little") + r[72:]\n\n    def found(self, r):')),
    ('a request with a wrong value is answered with 8', (FOUND, OPEN % 'True' + EIGHT + FOUND)),
    ('a refused request is a dead letter only while the issuer answers', (FOUND, OPEN % 'late' + FOUND)),
    ('a refused request shows no account in its dead letter', (DEAD, DEAD + '            if any(real[16:20]) and cat in (2, 3) and self.byte >> 5 == 3:\n                self.dlq[-1] = self.dlq[-1][:16] + bytes(4) + self.dlq[-1][20:]\n')),
    # what goes out
    ('egress carries the request as it came', (OUT, "            self.egress[-1] = with_crc(bytes(self.door)[:16] + bytes(4) + real[20:22] + b'\\2' + real[23:64] + bytes(4) + real[68:])\n")),
    ('egress carries the account and no number', (OUT, "            self.egress[-1] = with_crc(real[:22] + b'\\2' + real[23:32] + bytes(8) + real[40:])\n")),
    ('a dead letter shows the record as it came', (KNOWN, '        came = rec\n' + KNOWN), (DEAD, DEAD.replace('real', 'came'))),
    ('a dead letter shows version 12\'s number', (DEAD, '            self.dlq[-1] = rec[:45] + self.dlq[-1][45:48] + rec[48:]\n')),
    # the form of a number
    ('the check digit is of no matter', ('got = r, le(r[16:20] if cat in (1, 12) else r[64:68]), read(le(r[32:40]))', 'got = r, le(r[16:20] if cat in (1, 12) else r[64:68]), loose(le(r[32:40]))'),
     ('def computed(', 'def loose(v):\n    return next((g for k in range(10) for g in (read(v - v % 10 + k),) if g), None)\n\n\ndef computed(')),
    ('the issuer of a number is of no matter', (FORM, FORM.replace(' or got[1] != 1 + (slot - 1) % self.p.issuers', ''))),
    ('the issuer in a number is read without its hundreds', (FORM, FORM.replace('got[1] != 1 + (slot - 1) % self.p.issuers', 'got[1] % 100 != (1 + (slot - 1) % self.p.issuers) % 100'))),
    ('a number has to be the one that version 12 computes', (FORM, FORM[:-1] + ' or got[2] != (slot - 1) // self.p.issuers:')),
    ('an opening may carry any class', ('due = {1: (0,),', 'due = {1: range(4),'), ('if got[0] else 0).to_bytes', 'if got[0] and cat != 1 else 0).to_bytes')),
    ('a CREDENTIAL may carry the card\'s own number', ('12: (1, 2, 3)}', '12: range(4)}'), ('(computed(slot - 1, got[0], self.p.issuers) if got[0] else 0)', '(computed(slot - 1, got[0] or 1, self.p.issuers) if got[0] or cat == 12 else 0)')),
    ('an opening needs no number', (FORM, 'if cat == 1 and not any(r[32:40]):\n            pass\n        elif not got' + FORM[10:])),
    ('the card\'s own number is a token', ('if got[0] else 0).to_bytes', 'if got[0] else (computed(slot - 1, 1, self.p.issuers) if cat in (2, 3) else 0)).to_bytes')),
    # the file and the restart
    ('the file is not cut', (LOAD, '        self.disk = disk[:len(disk) // 32 * 32]\n        for k in range(0, len(self.disk), 32):\n')),
    ('the last entry is not read', (LOAD, LOAD.replace('range(0, committed, 32)', 'range(0, committed - 32, 32)'))),
    ('a restart begins with an empty list', (READ, '            pass\n')),
    ('a place without a number is free after a restart', (READ, '            if e[13]:\n    ' + READ)),
    ('an entry without a number binds it after a restart', (READ, READ.replace('e[13] == 1', 'True'))),
    ('records are counted from 0 again after a restart', ('self.at, self.committed = index, committed', 'self.at, self.committed = 0, committed')),
    ('a short file is taken as it is', (SHORT, 'if committed % 32 or committed > 128 * self.p.a or disk is None:'), (LOAD, LOAD.replace('range(0, committed, 32)', 'range(0, len(self.disk) // 32 * 32, 32)'))),
    ('a missing file is an empty one', (SHORT, 'if disk is None:\n            disk, committed = b"", 0\n        if committed % 32 or len(disk) < committed:')),
    ('the checksum is not looked at', (SUM, 'if any(e[28:]):')),
    ('the last four bytes of an entry are not looked at', (SUM, SUM.replace('any(e[28:]) or ', ''))),
    ('the checksum does not know its run', (SUM, SUM.replace('self.p.run_tag', '(1)')), ("check(self.p.run_tag.to_bytes(8, 'little') + k.to_bytes(8, 'little') + e).to_bytes", "check((1).to_bytes(8, 'little') + k.to_bytes(8, 'little') + e).to_bytes")),
    ('the checksum does not know its place', (SUM, SUM.replace('(k // 32)', '(0)')), ("+ k.to_bytes(8, 'little') + e)", "+ bytes(8) + e)")),
    ('an entry names the message and not the record', (KEEP, KEEP.replace('(self.at,', '(le(real[:8]),'))),
    ('records are counted from 1', (KEEP, KEEP.replace('(self.at,', '(self.at + 1,'))),
    ('a number that binds nothing leaves no entry', (FILE, '            if self.first(i) and self.binds(i):\n')),
    ('a repeated issue leaves an entry of its own', (FILE, '            if self.first(i) or self.past[i][4]:\n')),
    ('a request leaves an entry', (KNOWN, KNOWN + "            if not any(real[16:20]) and not self.owner(le(real[32:40])) and le(real[32:40]):\n                self.past.append((self.at, 0, 0, le(real[32:40]), False))\n")),
    ('version 12 reads drawn numbers', ("self.resolving = p.rules_version == 21\n        super().__init__(replace(p, rules_version=12) if self.resolving else p)", "self.resolving = p.rules_version in (12, 21)\n        super().__init__(replace(p, rules_version=12) if self.resolving else p)")),
]


def planted_module(pairs, cache={}):
    key = repr(pairs)
    if key in cache:
        return cache[key]
    src = open(numbers_b.__file__, encoding='utf-8').read()
    for a, b in pairs:
        assert src.count(a) == 1, (a, src.count(a))
        src = src.replace(a, b)
    mod = type(sys)('planted_numbers_b')
    mod.__file__ = numbers_b.__file__
    sys.modules['planted_numbers_b'] = mod
    exec(compile(src, 'planted_numbers_b', 'exec'), mod.__dict__)
    mod.hashed, mod.check = numbers_b.hashed, numbers_b.check  # no misreading touches these two, and both are slow
    cache[key] = mod
    return mod


STOPS = (OverflowError, struct.error, AssertionError, ValueError, AttributeError, KeyError, IndexError, TypeError)


def outcome(make, d, recs):
    """Everything that a run and its restarts leave."""
    try:
        if d['R'] < 21:
            return state(five.played(make, d, recs)[0])
        return (*run(make, d, recs), lives(make, d, recs, True), harmed(make, d, recs))
    except STOPS:                                           # a planted model that stops is a difference too
        return 'stops'
    except Exception as e:
        if type(e).__name__ != 'Damaged':
            raise
        return 'refused'


def misreadings(n, first=0, last=None):
    cases = [kills.aimed(), kills.forms(), kills.ended_first(), kills.wide(), *((d, recs[:250]) for d, recs in map(streams.make, range(n - 4)))]
    right = [outcome(new_b, d, recs) for d, recs in cases]
    missed, silent, files = 0, [], []
    for what, *pairs in W[first:last]:
        make = lambda d, mod=planted_module(pairs): new_b(d, mod)
        hit = [(s, c) for s, (c, r) in enumerate(zip(cases, right)) if outcome(make, *c) != r]
        found = collections.Counter()
        for s, c in hit[:4]:
            try:
                found.update(judged(*c, make) if c[0]['R'] == 21 else ())
            except STOPS:
                found['stops'] += 1
        shown = [s.split('.')[0] for s in ex.sections() if ex.wrong(s, make)]
        missed += not hit or not shown
        silent += [what] * (not found)
        print(f"{len(hit):4} of {n}  {what}  (invariants, first {min(4, len(hit))}: {', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; "
              f"examples: {' '.join(shown) or 'NONE'})", flush=True)
    print(len(W[first:last]) - missed, 'of', len(W[first:last]), 'misreadings shown by a stream and by an example')
    print(len(silent), 'that no invariant of version 21 shows:', *silent, sep='\n    ')
    return not missed


def mutants():
    """The rows of the table of mutants in proof-design.md: each misreading and the example it breaks that the fewest others break."""
    secs = {s.split('.')[0]: s for s in ex.sections()}
    by = {what: [n for n, s in secs.items() if ex.wrong(s, lambda d, mod=planted_module(pairs): new_b(d, mod))] for what, *pairs in W}
    load = collections.Counter(n for v in by.values() for n in v)
    for what, *pairs in W:
        plain = [n for n in by[what] if n not in ex.SPECIAL] or by[what]
        n = min(plain, key=lambda e: (load[e], e))
        silent = False
        if n not in ex.SPECIAL and n != 'N20':
            d, recs = ex.stream(secs[n])
            t = u(recs[-1], 8, 8)
            recs = [q for i, r in enumerate(recs) if r[22] != 0xFF for q in (r, *[numbers_a.CHECKPOINT(9_000 + i, u(r, 8, 8))] * (r[22] == 0xFC))] + [numbers_a.CHECKPOINT(99_999, t)]
            try:
                make = lambda d, mod=planted_module(pairs): new_b(d, mod)
                silent = not judged(d, recs, make) and outcome(make, d, recs) != outcome(new_b, d, recs)
            except STOPS:
                pass
        yield what, n, silent


# -- files and images that a checker is given (proof-design.md section 31) --------------------------------------------------
def planted_rows():
    """N16 to its end, with one thing another; the checksum of a changed entry is made anew, as a wrong program would make it:
    (the change, what the checker has beside file, table and egress, what it reports)."""
    d, evs = ex.events(ex.named('N16'))
    recs, i = [], 0
    for *_, kind, b in evs:
        recs += [b] * bool(b)
    m, h, earlier = new_a(d), inv.History(), b''
    for i, r in enumerate(recs):
        n, ended = len(m.dlq), m.ended
        m.push(r)
        h.feed(i, r, m.dlq[-1] if len(m.dlq) > n else None, ended)
        if r[22] == 0xFF and i < len(recs) - 1:
            earlier = m.disk
    good, D = m.disk, ex.DRAWN

    def changed(k, **f):
        v, slot, cls, binds, _, index, *_ = inv.entries(good)[k]
        e = dict(v=v, slot=slot, cls=cls, binds=binds, index=index, **{})
        e.update(f)
        return good[:32 * k] + numbers_a.entry(1, k, e['v'], e['slot'], e['cls'], e['binds'], e['index']) + good[32 * k + 32:]
    more = numbers_a.entry(1, 5, D[2, 1], 2, 1, 1, len(recs) - 2)
    word = lambda v: ('token_2', v)
    rows = [  # the change, the file, the field of AUTH 1, what the checker has, reported
        ('byte 40 of the file, which is in the second entry, is one more', good[:40] + bytes([good[40] + 1]) + good[41:], None, '', 'VN1 VN2 VN4'),
        ('the second entry stands there twice', good[:64] + numbers_a.entry(1, 2, *inv.entries(good)[1][:4], 5) + good[96:], None, '', 'VN1 VN2'),
        ('the last entry is missing', good[:128], None, '', 'VN2 VN4'),
        ('an entry for a token of account 1 that nobody issued', good + more, None, '', 'VN2'),
        ('`token_2` of account 0 was never issued', good, ('token_2', 0), '', 'VN2'),
        ('the entry of the second token binds its number', changed(2, binds=1), None, '', 'VN2'),
        ('the entry of the second token binds its number', changed(2, binds=1), None, 'its ingress', 'VN2 VN3'),
        ('the first token has other digits', changed(1, v=9100001121212128), None, '', 'VN4'),
        ('the entry of account 1 names another record', changed(4, index=inv.entries(good)[4][5] - 1), None, '', None),
        ('the entry of account 1 names another record', changed(4, index=inv.entries(good)[4][5] - 1), None, 'its ingress', 'VN3'),
        ('the virtual card has other digits', changed(3, v=numbers_a.make_number(3, 1, 12_121_212)), None, 'the image before', 'VN4 VN6'),
    ]
    assert not inv.check(m, good, len(recs) - 1, h, m.egress, earlier)
    for what, disk, field, known, want in rows:
        keep = bytes(m.auth(0).b)
        if field:
            setattr(m.auth(0), *field)
        got = sorted({x.split()[0] for x in inv.check(m, disk, len(recs) - 1, h if known == 'its ingress' else None, m.egress, earlier if known == 'the image before' else None)})
        m.auth(0).b[:] = keep
        yield what, known or '—', ' '.join(got) or 'nothing', want or 'nothing'


def planted():
    bad = 0
    for what, known, got, want in planted_rows():
        bad += got != want
        print('' if got == want else 'WRONG', '|', what, '|', known, '|', got)
    return not bad


# -- vectors -------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: every played example up to its first kill, the four streams of numbers_kills.py, then seeded ones."""
    for sec in ex.sections():
        if sec.split('.')[0] not in ex.SPECIAL:
            yield sec.split('.')[0], *ex.stream(sec)
    yield 'aimed', *kills.aimed()
    yield 'forms', *kills.forms()
    yield 'ended first', *kills.ended_first()
    yield 'wide', *kills.wide()
    for seed in range(10**6):
        d, recs = streams.make(seed)
        if d['R'] == 21:
            yield f'seed {seed}', d, recs[:250]


def packed(name, d, recs, make):
    if d['R'] < 21:
        s, files = state(five.played(make, d, recs)[0]), {}
    else:
        s, files = run(make, d, recs)
    v = five.pack((None, *s), recs, d, name)
    v['numbers_bin'] = max(files.values(), key=len, default=b'').hex()
    v['committed'] = [[i, len(f)] for i, f in files.items()]
    return v


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        got = [packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Hex, trailing zero bytes left out but in numbers_bin: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
            'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. '
            'numbers_bin: the file at the last accepted CHECKPOINT; committed: [index of an accepted CHECKPOINT, length of the file that it commits]. '
            'numbers: [class, issuer, drawn digits, number]. '
            'Made before the versions were joined, by models that have nothing of versions 7 to 9, 17 and 20. The tables, egress '
            'records and dead letters are not true of a program that holds every version up to 21, and no test takes them as '
            'expected values before the file is made again with a model of all of them. The numbers under "numbers" hold as they '
            'are. Synthetic data.')
    g, nums = random.Random(21), []
    for k in range(40):
        c, i, x = k % 4, g.choice((1, 2, 97, 65_535)), streams.digits(g)
        nums.append([c, i, x, numbers_a.make_number(c, i, x)])
        assert numbers_b.read(nums[-1][3]) == (c, i, x)
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"numbers": [\n' + ',\n'.join(json.dumps(v) for v in nums)
                + '\n],\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(nums), 'numbers,', len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    whole = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))
    bad = [v for v in whole['numbers'] if numbers_a.make_number(*v[:3]) != v[3] or numbers_b.read(v[3]) != tuple(v[:3])]
    for v in whole['vectors']:
        recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]
        for make in (new_a, new_b):
            if packed(v['name'], v['params'], recs, make) != v:
                bad.append(v['name'])
    print(len(whole['numbers']), 'numbers,', len(whole['vectors']), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [200])), 'misreadings': lambda: misreadings(*(arg or [40])), 'examples': examples, 'raised': raised,
          'twelve': lambda: older() is not None, 'bits': bits, 'planted': planted,
          'mutants': lambda: [print('| %s | %s |' % (twelve.ten.titled(w), n + '. VN1 to VN6 miss it' * m)) for w, n, m in mutants()] and True,
          'write': lambda: write(*(arg or [40])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
