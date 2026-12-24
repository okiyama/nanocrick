#!/usr/bin/env python3
"""calendar_stream.py BASE_V2_RUN_DIR OUT_RUN_DIR: the stream `calendar` as proof-design 9.3 describes it.

2027-12-01 to 2028-03-31, TICKs at 00:00 and 12:00, a CHECKPOINT after each TICK at 00:00; for each cycle day 1 to 28
four accounts (on time, in parts, late, short). Bytes will differ from those of `attack oracle`, which nobody
writes to disk; the description leaves the free fields (merchant, limit, times) open.
"""
import datetime
import hashlib
import os
import sys

import oracle as o

base, out = sys.argv[1:]
first, last = datetime.date(2027, 12, 1), datetime.date(2028, 3, 31)
E = 719_163
start, days = first.toordinal() - E, (last - first).days + 1
A, N, I, C = 112, 2, 4, 4
slots = 1 + A * (2 + C + N)
q = []                                                       # (time, order at that time, record)


def put(ts, order, status, seq, slot=0, kind=0, value=0, payload=(), at=None):
    r = bytearray(128)
    for f, v in (('sequence_id', seq), ('timestamp_ns', ts), ('domain_id', slot), ('category_code', kind),
                 ('status_flag', status), ('layout_id', 0xA0 if status == 1 else 0), ('primary_value', value)):
        o.wr(r, 0, o.RECORD[f], v)
    for spec, v in payload:
        o.wr(r, 0, spec, v)
    r[44] = 1
    o.wr(r, 0, o.RECORD['record_crc32'], o.record_crc(r))
    q.append((ts if at is None else at, order, len(q), bytes(r)))


T = lambda day, hour, minute=0: day * o.DAY_NS + (hour * 60 + minute) * 60 * 10**9
expected_marks = {}
for a in range(A):
    cycle_day, manner = a // 4 + 1, a % 4
    put(T(start - 1, 10), 3, 1, 1, 1 + a, 1, 500_000, ((o.P_OPEN['cycle_day'], cycle_day),))
    h = 1 + 2 * A + A * C + a * N
    tail = ((o.P_LEG['account_slot'], 1 + a), (o.P_LEG['approval_slot'], h), (o.P_LEG['merchant'], 7),
            (o.P_LEG['mcc'], 5411), (o.P_LEG['issuer'], 1 + a % I))
    put(T(start, 9), 3, 1, 2, 1 + a, 2, 100_000, tail)
    put(T(start, 9), 3, 1, 2, h, 3, 100_000, tail)
    put(T(start, 15), 3, 1, 3, h, 4, 100_000, tail)
    number, marks = 0, 0
    for year, month in ((2027, 12), (2028, 1), (2028, 2), (2028, 3)):
        # cut on the day after the cycle day; due in the same month for cycle days 1 to 5, else in the next
        due = (datetime.date(year, month, cycle_day + 23) if cycle_day <= 5
               else datetime.date(year + month // 12, month % 12 + 1, cycle_day - 5)).toordinal() - E
        if due > last.toordinal() - E:
            continue
        for d, hour, x in {0: [(due, 18, 2500)], 1: [(due - 1, 18, 1000), (due, 18, 1500)],
                           2: [(due + 1, 6, 2500)], 3: [(due, 18, 2499)]}[manner]:
            if d <= last.toordinal() - E:
                put(T(d, hour), 3, 1, 4, 1 + A + a, 5, x, ((o.P_PAY['account_slot'], 1 + a), (o.P_PAY['payment_number'], number)))
                number += 1
        marks += manner >= 2
    expected_marks[a] = marks
for k in range(days * 2 + 1):
    put(T(start, 0) + k * o.DAY_NS // 2, 1, 0xFC, k + 1)
    if k % 2 == 0:
        put(T(start, 0) + k * o.DAY_NS // 2, 2, 0xFF, k // 2 + 1)
q.sort(key=lambda e: e[:3])
end = bytearray(q[-1][3]); end[22] = 0xFE; end[0:8] = bytes(8); o.wr(end, 0, o.RECORD['record_crc32'], o.record_crc(end))
blob = b''.join(e[3] for e in q) + bytes(end)

lines = []
values = dict(accounts=A, start_date=first, end_date=last, approvals_per_account=N, issuers=I, statements_per_account=C,
              slot_count=slots, kind='edited', settlement_period_s=43_200, records_total=len(blob) // 128,
              ingress_bytes=len(blob), ingress_sha256=hashlib.sha256(blob).hexdigest())
for line in open(os.path.join(base, 'ingress.manifest')).read().splitlines():
    name, value = line.split(' = ')
    lines.append(f'{name} = {values.get(name, value)}')
    if name == 'ingress_sha256':
        lines += [f'base_ingress_sha256 = {value}', 'base_kind = well-formed', 'edit = calendar-b']
        break
os.makedirs(out, exist_ok=True)
open(os.path.join(out, 'ingress.bin'), 'wb').write(blob)
open(os.path.join(out, 'ingress.manifest'), 'w').write('\n'.join(lines) + '\n')

# The marks the description promises, held against this model alone
params, _ = o.read_manifest(out)
m = o.Model(**params)
for i in range(len(blob) // 128):
    m.push(blob[i * 128:i * 128 + 128])
for a, want in expected_marks.items():
    got = o.rd(m.table, m.ledger(a), o.LEDGER['past_due'])
    got += sum(o.rd(m.table, m.statement(a, c), o.STATEMENT['flags']) for c in range(C))
    assert got == want, (a, got, want)
    assert o.rd(m.table, m.ledger(a), o.LEDGER['cycles_closed']) == 4
print('calendar:', len(blob) // 128, 'records;', sum(expected_marks.values()), 'marks as described')
