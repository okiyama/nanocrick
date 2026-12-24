#!/usr/bin/env python3
"""fuzz.py BASE_RUN_DIR OUT_RUN_DIR SEED: a random stream of my own, under a manifest of kind `edited`.

It knows the record layout and the id plan and nothing of what the rules answer. It aims at what `mutate` does not
make: missing, repeated and backward TICKs, steps over many days, full decision logs, CHECKPOINTs in open windows,
several openings, records after END_OF_STREAM. The base only lends the text of its manifest.
"""
import datetime
import hashlib
import os
import random
import sys

import oracle as o

base, out, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
rng = random.Random(seed)
text = open(os.path.join(base, 'ingress.manifest')).read()
R = int([l for l in text.splitlines() if l.startswith('rules_version')][0].split(' = ')[1])
A, N, I = rng.choice([1, 2, 3, 7]), rng.choice([3, 40, 90, 200, 200]), rng.choice([1, 2, 4])
start = datetime.date(2028, 1, 1) + datetime.timedelta(rng.randrange(0, 800))
days = rng.choice([1, 9, 33, 75, 130])
end = start + datetime.timedelta(days - 1)
start_day = start.toordinal() - 719_163
C = len({(start + datetime.timedelta(k)).timetuple()[:2] for k in range(days)})
slots = 1 + A * (2 + C + N)
OPEN, START, END = (start_day - 1) * o.DAY_NS, start_day * o.DAY_NS, (start_day + days) * o.DAY_NS
HOUR = 3600 * 10**9


def seal(r):
    r[44] |= 1
    o.wr(r, 0, o.RECORD['record_crc32'], o.record_crc(r))


def make(status, seq, ts, slot=0, kind=0, value=0, payload=()):
    r = bytearray(128)
    for f, v in (('sequence_id', seq), ('timestamp_ns', ts), ('domain_id', slot), ('category_code', kind),
                 ('status_flag', status), ('layout_id', 0xA0 if status == 1 else 0), ('primary_value', value)):
        o.wr(r, 0, o.RECORD[f], v)
    for spec, v in payload:
        o.wr(r, 0, spec, v)
    seal(r)
    return r


def amount():
    k = rng.random()
    return (rng.randrange(1, 20_000) if k < .85 else rng.choice([1, 2499, 2500, 2501]) if k < .95
            else rng.randrange(1, 400_000) if k < .985 else rng.choice([99_999_999, 99_999_998, 9_000_000]))


def stamp(now):
    k = rng.random()
    if k < .9:
        return min(max(now + rng.randrange(0, HOUR), OPEN), END - 1)
    return rng.choice([OPEN, END - 1, START, OPEN - 1, END, 0, 2**64 - 1, rng.randrange(OPEN, END)])


def damage(r):
    k = rng.randrange(8)
    if k == 0:                                               # a flipped bit, CRC as it was
        b = rng.randrange(1024); r[b // 8] ^= 1 << b % 8
    elif k == 1:                                             # a flipped bit under a valid CRC
        b = rng.randrange(1024); r[b // 8] ^= 1 << b % 8; r[44] |= 1; o.wr(r, 0, o.RECORD['record_crc32'], o.record_crc(r))
    elif k == 2:
        r[44] = rng.choice([0, 2, 3, 0x80])
    elif k == 3:
        r[22] = rng.choice([0, 1, 2, 0xEE, 0x7F, 0xFC, 0xFF, 0xFD]); seal(r)
    elif k == 4:
        r[23] = rng.choice([0, 1, 5, 6, 0x9F, 0xA0, 0xA1]); seal(r)
    elif k == 5:
        o.wr(r, 0, o.RECORD['domain_id'], rng.choice([0, 1, A, A + 1, 2 * A, 2 * A + 1, slots - 1, slots, 2**32 - 1])); seal(r)
    elif k == 6:
        o.wr(r, 0, o.RECORD['primary_value'], rng.choice([0, -1, 1, 99_999_999, 100_000_000, 2**63 - 1, -2**63])); seal(r)
    else:
        o.wr(r, 0, rng.choice([o.P_LEG['account_slot'], o.P_LEG['approval_slot'], o.P_PAY['payment_number']]),
             rng.choice([0, 1, A, A + 1, 65_534, 65_535, slots - 1, slots])); seal(r)
    return r


recs, now, seq, epoch = [], OPEN, 1, 0
nxt, pays = [0] * A, [0] * A
opened = rng.random() < .9
if opened:
    for a in range(A):
        if rng.random() < .92:
            recs.append(make(1, seq, OPEN + rng.randrange(0, o.DAY_NS), 1 + a, 1, rng.choice([1, 50_000, 300_000, 2_000_000, 99_999_999]),
                             ((o.P_OPEN['cycle_day'], rng.randrange(1, 29)),)))
approval = lambda a, n: 1 + 2 * A + A * C + a * N + n
target = rng.randrange(150, 900)
epochs_left = 11
while len(recs) < target:
    k = rng.random()
    a = rng.randrange(A)
    if k < .28:                                                                   # a request, often whole
        for _ in range(rng.choice([1, 1, 1, 2, 5, 20])):
            j = rng.random()
            n = nxt[a] if j < .8 else rng.randrange(N) if j < .9 else nxt[a] + rng.randrange(0, 40)
            n = min(n, N - 1)
            nxt[a] = min(max(nxt[a], n + 1), N - 1)
            x, ts = amount(), stamp(now)
            tail = lambda issuer: ((o.P_LEG['account_slot'], 1 + a), (o.P_LEG['approval_slot'], approval(a, n)),
                                   (o.P_LEG['merchant'], rng.randrange(2**32)), (o.P_LEG['mcc'], rng.randrange(2**16)),
                                   (o.P_LEG['issuer'], issuer))
            issuer = 1 + a % I if rng.random() < .93 else rng.randrange(0, 6)
            legs = [make(1, seq, ts, 1 + a, 2, x, tail(issuer)),
                    make(1, seq, ts, approval(a, n), 3, x if rng.random() < .93 else amount(), tail(issuer))]
            if rng.random() < .1: legs.pop(rng.randrange(2))
            if rng.random() < .1: legs.reverse()
            if rng.random() < .15: legs.append(make(1, seq, ts, approval(a, n), 4, x if rng.random() < .7 else amount(), tail(issuer)))
            seq += 1
            recs += legs
    elif k < .50:                                                                 # a clearing of some number
        n = rng.randrange(max(1, min(N, nxt[a] + 3)))
        recs.append(make(1, seq, stamp(now), approval(a, n), 4, amount(), ((o.P_LEG['account_slot'], 1 + a),
                         (o.P_LEG['approval_slot'], approval(a, n)), (o.P_LEG['issuer'], 1 + a % I))))
    elif k < .64:                                                                 # a payment (rejected at version 1)
        m = pays[a] if rng.random() < .8 else rng.choice([rng.randrange(65_536), pays[a] + 3, max(0, pays[a] - 1), 65_534 if rng.random() < .1 else pays[a]])
        if m < 60_000: pays[a] = max(pays[a], m + 1)
        recs.append(make(1, seq, stamp(now), 1 + A + a, 5, amount(), ((o.P_PAY['account_slot'], 1 + a), (o.P_PAY['payment_number'], m))))
    elif k < .67:
        recs.append(make(1, seq, stamp(now), 1 + a, 1, amount(), ((o.P_OPEN['cycle_day'], rng.randrange(0, 30)),)))
    elif k < .72 and recs:                                                        # an earlier record again
        recs.append(bytearray(rng.choice(recs[-60:])))
    elif k < .78 and recs:
        recs.append(damage(bytearray(rng.choice(recs[-20:]))))
    elif k < .95:                                                                 # TICKs
        j = rng.random()
        if j < .55: now += rng.choice([HOUR, HOUR * 6, o.DAY_NS])
        elif j < .75: now = (now // o.DAY_NS + 1) * o.DAY_NS
        elif j < .85: now += rng.randrange(1, 40) * o.DAY_NS if days > 40 else o.DAY_NS
        elif j < .9: now += 1
        ts = now if rng.random() < .92 else rng.choice([0, START, END, END + 1, START - 1, now - HOUR, now - o.DAY_NS, 2**64 - 1])
        if now > END: now = END
        recs.append(make(0xFC, rng.randrange(5), min(ts, END) if ts == now else max(ts, 0)))
    elif epochs_left:
        epochs_left -= 1
        e = epoch + rng.choice([1, 1, 1, 2, 9]) if rng.random() < .9 else rng.choice([0, epoch, max(0, epoch - 1)])
        epoch = max(epoch, e)
        recs.append(make(0xFF, e, now))
recs += [make(0xFC, 9, END), make(0xFF, epoch + 1, END)]
if rng.random() < .1:                                      # an early end: nothing after it may count
    recs.insert(rng.randrange(len(recs) // 2, len(recs)), make(0xFE, 7, rng.randrange(2**64)))
recs.append(make(0xFE, rng.randrange(3), 0))
blob = b''.join(bytes(r) for r in recs)

lines, values = [], dict(accounts=A, start_date=start, end_date=end, approvals_per_account=N, issuers=I,
                         statements_per_account=C, slot_count=slots, kind='edited', records_total=len(recs),
                         ingress_bytes=len(blob), ingress_sha256=hashlib.sha256(blob).hexdigest())
for line in text.splitlines():
    name, value = line.split(' = ')
    lines.append(f'{name} = {values.get(name, value)}')
    if name == 'ingress_sha256':
        lines += [f'base_ingress_sha256 = {value}', 'base_kind = well-formed', 'edit = model-b']
        break
os.makedirs(out, exist_ok=True)
open(os.path.join(out, 'ingress.bin'), 'wb').write(blob)
open(os.path.join(out, 'ingress.manifest'), 'w').write('\n'.join(lines) + '\n')
