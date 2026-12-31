"""A run of version 21 that can be killed at every step: the resolver in front of an engine that works in batches, a file, two
images, two sinks.  The third program that knows the list, and the only one that knows a disk.

    python3 numbers_kills.py [N]    every kill of N streams and of the aimed stream: once at every step, once more while the next life
                                    restores, and as a power cut, which takes back what was written and not synced; then the
                                    same with each planted defect, and what shows it

What the engine is taken to do is what card-numbers-design.md section 2 cites: a pull ends behind a CHECKPOINT; the commit of that
CHECKPOINT takes the length that the source reported after the pull; both sinks are synced before the image; an image is written
into the older of two places; a restore chooses the newest valid image, seeks to the record before its offset, pulls it, seeks to
the offset, cuts the sinks, hands the length back, and only then asks for records.  The rules behind the resolver are model A's without its list."""
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numbers_a as A
from numbers_a import ENTRY, Damaged, entry, seal, u


class Rules(A.Model):
    """The four operators and settlement: what comes behind the resolver."""
    def resolve(self, r):
        return r

    def note(self, *a):
        pass


class File:
    def __init__(self):
        self.now = self.safe = b''

    def write_at(self, off, b):
        self.now = self.now[:off].ljust(off, b'\0') + b + self.now[off + len(b):]

    def sync(self):
        self.safe = self.now


DEFECTS = {
    'the file is not cut': 'cut', 'the list is read from the whole file, which is cut afterwards': 'whole', 'nothing is held back behind a CHECKPOINT': 'hold',
    'the length is taken after the next pull': 'late', 'the entries are synced after the commit': 'sync', 'the entries are not synced': 'nosync',
    'the entries are written with the next pull': 'next', 'the last entry is not read': 'short', 'the list is empty after a restart': 'empty',
    'at length 0 the file stays as it is': 'zero', 'the list learns a number one pull later': 'lag',
    'places are not known after a restart': 'places', 'a request that is not resolved keeps the CRC it had': 'crc',
    'a place without a number is forgotten at a restart': 'unbound', 'records are counted from 0 after a restart': 'index'}


class Resolver:
    def __init__(self, m, recs, file, defect=''):
        self.m, self.recs, self.file, self.defect = m, recs, file, defect
        self.at, self.held, self.bound, self.settled, self.fresh, self.count, self.learned = 0, [], {}, set(), b'', 0, []
        self.index, self.restored = 0, False

    def seek(self, to):
        self.at, self.held = to, []
        if self.defect != 'index':
            self.index = to

    def restore(self, length):
        """Steps at which a kill can fall."""
        f = self.file
        whole = f.now[:len(f.now) // ENTRY * ENTRY]
        if len(f.now) < length:
            raise Damaged('short')
        data = whole if self.defect in ('cut', 'whole') else whole if self.defect == 'zero' and not length else f.now[:length]
        if self.defect == 'short':
            data = data[:-ENTRY]
        for i in range(0, len(data), ENTRY):
            e = data[i:i + ENTRY]
            v, slot, cls, binds = u(e, 0, 8), u(e, 8, 4), e[12], e[13]
            if self.defect != 'places' and (binds or self.defect != 'unbound'):
                self.settled.add((slot, cls))
            if binds and self.defect != 'empty':
                self.bound.setdefault(v, slot)
        self.count, self.restored = length // ENTRY, True
        yield 'read'
        if self.defect != 'cut' and not (self.defect == 'zero' and not length) and len(f.now) > length:
            f.now = f.now[:length]
            yield 'cut'
            f.sync()
            yield 'cut and synced'

    def write(self):
        if self.fresh:
            f, b = self.file, self.fresh
            off = ENTRY * self.count - len(b)
            f.write_at(off, b[:17])
            yield 'half an entry'
            f.write_at(off, b)
            self.fresh = b''
            yield 'entries written'
            if self.defect not in ('sync', 'nosync'):
                f.sync()
                yield 'entries synced'

    def judge(self, r):
        m = self.m
        if self.defect == 'crc' and r[22] == 1 and u(r, 20, 2) in (2, 3) and u(r, 16, 4) and not m.host(r):
            return r[:16] + bytes(4) + r[20:]
        m.bound = self.bound
        r = A.Model.resolve(m, r)
        got = m.settles(r)
        if got and got[:2] not in self.settled:
            slot, cls, v, binds = got
            binds = binds and v not in self.bound
            self.fresh += entry(m.RUN_TAG, self.count, v, slot, cls, binds, self.index)
            self.count += 1
            self.settled.add((slot, cls))
            if binds:
                if self.defect == 'lag':
                    self.learned.append((v, slot))
                else:
                    self.bound[v] = slot
        return r

    def pull(self, size):
        """-> the records, by the return value of the generator."""
        if not self.restored:                               # what the engine looks at before it hands the length back is nobody's to judge
            self.at += 1
            return [self.recs[self.at - 1]]
        if self.defect == 'next':
            yield from self.write()
        for v, slot in self.learned:
            self.bound.setdefault(v, slot)
        self.learned = []
        out, seen = [], 0
        if not self.held:
            self.held = list(self.recs[self.at:self.at + size])
        if self.defect == 'hold':                           # everything that the inner source gave is judged at once
            self.held = [r if isinstance(r, tuple) else (self.judge(r), self.step())[:1] for r in self.held]
        while self.held and len(out) < size:
            r = self.held.pop(0)
            r = r[0] if isinstance(r, tuple) else (self.judge(r), self.step())[0]
            out.append(r)
            if r[22] == 0xFF:
                if self.defect != 'next':
                    yield from self.write()
                break
        return out

    def step(self):
        self.at += 1
        self.index += 1

    def length(self):
        return ENTRY * self.count - (len(self.fresh) if self.defect != 'late' else 0)


class Disk:
    def __init__(self):
        self.file, self.images, self.egress, self.dlq, self.tables = File(), [None, None], [], [], {}

    def newest(self):
        return max((i for i in self.images if i), key=lambda i: i['epoch'], default=None)

    def power_cut(self):
        self.file.now = self.file.safe


def life(d, recs, disk, size, defect=''):
    """One life, step by step; it ends when the records do."""
    m = Rules(**d)
    image = disk.newest()
    res = Resolver(m, recs, disk.file, defect)
    if image:
        A.tokens.Model.load(m, image['table'], image['epoch'])
        res.seek(image['offset'] - 1)
        looked = yield from res.pull(1)
        assert looked[0][22] == 0xFF
        res.seek(image['offset'])
        del disk.egress[image['egress']:], disk.dlq[image['dlq']:]
        yield 'sinks cut'
    else:
        res.seek(0)
        disk.egress.clear(), disk.dlq.clear()
    yield from res.restore(image['length'] if image else 0)
    m.egress, m.dlq = disk.egress, disk.dlq
    done = res.at
    while True:
        batch = yield from res.pull(size)
        if not batch:
            return m
        length = res.length()
        if defect == 'late' and batch[-1][22] == 0xFF:      # a source that does not stop at a CHECKPOINT reports what it knows by then
            ahead = Resolver(m, recs, File(), '')
            ahead.at, ahead.bound, ahead.settled, ahead.count = res.at, dict(res.bound), set(res.settled), res.count
            for r in recs[res.at:res.at + size]:
                ahead.judge(r)
                ahead.step()
            length = ENTRY * ahead.count
        yield 'pulled'
        for r in batch:
            did = m.push(r)
            done += 1
            if m.ended:
                return m
        yield 'batch done'
        if did == 'checkpoint':
            old = min((0, 1), key=lambda i: disk.images[i]['epoch'] if disk.images[i] else 0)
            disk.images[old] = None
            yield 'image half written'
            disk.images[old] = dict(epoch=m.epoch, offset=done, table=m.table(), egress=len(m.egress), dlq=len(m.dlq), length=length)
            disk.tables[m.epoch] = m.table(), length, disk.file.now[:length]
            yield 'committed'
            if defect == 'sync':
                disk.file.sync()


def played(d, recs, size, kills=(), power=False, defect=''):
    """Lives killed at these steps, then one that ends. -> what the run leaves, or the refusal"""
    disk = Disk()
    for k in kills:
        steps = life(d, recs, disk, size, defect)
        try:
            for _ in range(k + 1):
                next(steps)
        except StopIteration:
            return None                                     # the run has fewer steps
        except Damaged as e:
            return 'refused: %s' % e
        steps.close()
        if power:
            disk.power_cut()
    steps = life(d, recs, disk, size, defect)
    try:
        while True:
            next(steps)
    except StopIteration as e:
        m = e.value
    except Damaged as e:
        return 'refused: %s' % e
    return m.table(), b''.join(disk.egress), b''.join(disk.dlq), disk.tables


def right(d, recs):
    """What the rules want, from model A without a kill."""
    m, tables = A.Model(**d), {}
    for r in recs:
        if m.push(r) == 'checkpoint':
            tables[m.epoch] = m.table(), m.committed, m.disk[:m.committed]
    return m.table(), b''.join(m.egress), b''.join(m.dlq), tables


def ask(acc, cls, n, mode, t, a=2, i=4):
    """Both legs of a request of one dollar for the n-th number of the account: by its number of that class, or by the number given."""
    import numbers_examples as ex
    v = cls if cls > 9 else ex.DRAWN[acc, cls]
    p0 = 1 + 3 * a
    app = p0 + 20 * (acc - 1) + n
    legs = [f(acc, app, 100, t, merchant=77, mcc=5411, issuer=1 + (acc - 1) % i) for f in (A.DECIDE, A.RECORD)]
    return [A.asked(A.shown(seal(r[:32] + v.to_bytes(8, 'little') + r[40:]), mode, value='good' if mode < 3 else None), p0, 20) for r in legs]


def aimed():
    """N15 in little: a number used before it exists, in the pull and in the interval of its creation; and one interval more."""
    import numbers_examples as ex
    t, D = A.ts('2027-12-31T23:00'), ex.DRAWN
    recs = [A.OPENED(1, 100_000, 15, t, D[1, 0]), *ask(1, 0, 0, 4, t), A.CHECKPOINT(1, t), *ask(1, 1, 1, 2, t), *ask(2, 0, 0, 4, t), A.CREDENTIALED(1, D[1, 1], t, 1, 3),
            A.OPENED(2, 50_000, 15, t, D[2, 0]), A.CHECKPOINT(2, t), *ask(1, 2, 2, 6, t), A.CREDENTIALED(1, D[1, 2], t, 3, 3), A.CREDENTIALED(1, 9100001121212128, t, 1, 3),
            *ask(1, 1, 3, 2, t), *ask(2, 0, 1, 4, t), A.CHECKPOINT(3, t), *ask(1, 2, 2, 6, t), *ask(1, 0, 4, 4, t), A.TICK(t + 3600 * 10**9), A.CHECKPOINT(4, t + 3600 * 10**9), A.END()]
    other = ask(1, 0, 5, 4, t)
    recs[-1:-1] = [seal(r[:16] + b'\1' + r[17:]) for r in other] + [A.CHECKPOINT(5, t + 3600 * 10**9)]
    return dict(ex.BASE), recs


def forms():
    """What settles a place and what does not: an opening without a number, a CREDENTIAL with a number of class 0, an end before its
    issue; and a request beyond the last number, and one without a CRC."""
    import numbers_examples as ex
    t, D = A.ts('2027-12-31T23:00'), ex.DRAWN
    make_number = A.make_number
    recs = [A.OPENED(1, 100_000, 15, t, 0), A.CREDENTIALED(2, D[2, 0], t, 1, 3), A.CHECKPOINT(1, t), A.OPENED(1, 100_000, 15, t, D[1, 0]), A.OPENED(2, 50_000, 15, t, make_number(0, 2, 77)),
            *ask(1, 0, 0, 4, t), *ask(2, 0, 0, 4, t), *ask(2, make_number(0, 2, 77), 1, 4, t), A.CREDENTIALED(1, D[1, 1], t), A.CREDENTIALED(1, D[1, 1], t, 1, 3), *ask(1, 1, 1, 2, t),
            *(seal(r[:68] + (20).to_bytes(4, 'little') + r[72:]) for r in ask(1, 0, 5, 4, t)), *(r[:40] + bytes(5) + r[45:] for r in ask(1, 0, 6, 4, t)),
            A.CREDENTIALED(1, D[1, 2], t, 3, 3), *ask(1, 2, 2, 6, t), A.CREDENTIALED(1, D[1, 2], t), *ask(1, 2, 3, 6, t), A.CHECKPOINT(2, t), *ask(1, 2, 4, 6, t),
            A.TICK(t + 3600 * 10**9), A.CHECKPOINT(3, t + 3600 * 10**9), A.END()]
    return dict(ex.BASE), recs


def ended_first():
    """An end before its issue, then a CHECKPOINT: the place has an entry and no number, and the issue behind the restart binds nothing."""
    import numbers_examples as ex
    t, D = A.ts('2027-12-31T23:00'), ex.DRAWN
    recs = [A.OPENED(1, 100_000, 15, t, D[1, 0]), A.CREDENTIALED(1, D[1, 1], t), A.CHECKPOINT(1, t), A.CREDENTIALED(1, D[1, 1], t, 1, 3), *ask(1, 1, 0, 2, t),
            A.OPENED(2, 50_000, 15, t, D[2, 0]), *ask(2, 0, 0, 4, t), A.CHECKPOINT(2, t), *ask(1, 1, 1, 2, t), A.CHECKPOINT(3, t), A.END()]
    return dict(ex.BASE), recs


def wide():
    """160 accounts at 150 issuers: neighbours, accounts seven and a hundred apart, two accounts of one issuer; a number of an issuer
    that is a hundred off, two numbers that agree in their low 32 bits, and openings outside the year."""
    import numbers_examples as ex
    t, D, make = A.ts('2027-12-31T23:00'), ex.DRAWN, A.make_number
    own = {1: D[1, 0], 2: D[2, 0], 8: D[8, 0], 9: D[9, 0], 101: D[101, 0], 151: make(0, 1, 5)}
    off = make(0, 102, 77), make(0, 1, 78), 9000048726779333    # for 2, for 101, and one that ends in the 32 bits of account 1's
    opened = lambda a, v, at=t: A.OPENED(a, 100_000, 15, at, v)
    asks = lambda a, v, n: ask(a, v, n, 4, t, 160, 150)
    recs = [opened(1, own[1]), opened(2, off[0]), opened(101, off[1]), opened(8, own[8], 0), opened(9, own[9], A.ts('2028-02-01T00:00')), *asks(1, off[2], 0),
            *asks(2, off[0], 0), A.CHECKPOINT(1, t)]
    for k, a in enumerate((8, 2, 9, 101, 151)):
        recs += [opened(a, own[a]), *asks(a, own[a], 1), *asks(1, own[1], 1 + k)] + [A.CHECKPOINT(2 + k // 2, t)] * (k % 2)
    recs += [A.CREDENTIALED(8, make(1, 8, 5), t, 1, 3), A.CREDENTIALED(1, make(1, 1, 6), t, 1, 3), *asks(1, make(1, 1, 6), 7), A.CHECKPOINT(4, t), *asks(9, own[9], 2), A.END()]
    return dict(ex.BASE, A=160, I=150), recs


def opened_late():
    """No CHECKPOINT before the first opening: the file is cut to nothing, with a request in front of the opening."""
    d, recs = aimed()
    return d, recs[1:3] + recs[:1] + recs[4:]


def attack(cases, defect=''):
    """-> (runs, wrong runs by kind of end)"""
    n, wrong = 0, {}
    for d, recs in cases:
        want = right(d, recs)
        for size in (1, 3, 64):
            for power in (False, True):
                k = 0
                while True:
                    plans = [()] if k == 0 and not power else []
                    plans += [(k,)] + [(k, j) for j in range(1 if defect else 4)]
                    got = [played(d, recs, size, p, power, defect) for p in plans]
                    if got[plans.index((k,))] is None:
                        break
                    for p, g in zip(plans, got):
                        if g is None:
                            continue
                        n += 1
                        if g != want:
                            what = 'no kill' if not p else 'power cut' if power else 'kill'
                            how = 'refused' if isinstance(g, str) else 'answers' if g[1:3] != want[1:3] or g[0] != want[0] else 'file or an image alone'
                            wrong[what, how] = wrong.get((what, how), 0) + 1
                    k += 1
    return n, wrong


def main(n):
    import numbers_streams as streams
    cases = [aimed(), opened_late(), ended_first()]
    for seed in range(2, 4 * n, 4):                         # `crowd`, short ones
        d, recs = streams.make(seed)
        cases.append((d, recs[:60] + [A.CHECKPOINT(10**6, 0)]))
    runs, wrong = attack(cases)
    print(len(cases), 'streams,', runs, 'runs with no kill, one or two;', sum(wrong.values()), 'wrong', wrong or '')
    ok = not wrong
    for what, defect in DEFECTS.items():
        runs, wrong = attack(cases[:3], defect)
        ok &= bool(wrong)
        print(f'{what}: {sum(wrong.values())} of {runs} runs wrong:', ', '.join('%s, %s %d' % (*k, v) for k, v in sorted(wrong.items())) or 'NOTHING SHOWS IT')
    return ok


if __name__ == '__main__':
    sys.exit(not main(int((sys.argv[1:] or ['8'])[0])))
