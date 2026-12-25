"""Three streams at R = 3 on the rules' Python model A (run-notes/pyoracle-a/oracle.py), January 2028 on, A = 2, cycle day 1.
Run: python3 /home/claude/nc/out/cite-regz/repro.py"""
import struct, sys
sys.dont_write_bytecode = True
sys.path.insert(0, '/home/claude/nc/out/run-notes/pyoracle-a')
import oracle as o
H = 3_600_000_000_000; D = 24*H; START = 21184; T0 = START*D

def rec(status, seq, t, dom=0, cat=0, layout=0, x=0, payload=b''):
    r = o.ENVELOPE.pack(seq, t, dom, cat, status, layout, x, 0, 0, 1, 0, 0) + bytes(16) + payload.ljust(64, b'\0')
    return r[:40] + o.record_crc(r).to_bytes(4, 'little') + r[44:]

def run(days, purchase, pays):
    """pays: (stream position in ns, timestamp in ns, payment number, cents)"""
    p = o.Params(2, START, days, 4, 4, 3, 77, 3000, 4100); m = o.Model(p); snaps = {}
    ev = [(T0-H, 1, dict(dom=1, cat=1, x=1_000_000, payload=bytes([1])), T0-H)]
    if purchase:
        s = p.approval(0, 0); pl = struct.pack('<IIIHH', 1, s, 7, 5411, 1); t = T0+9*H+H//2; c = T0+15*H+H//4
        ev += [(t, 1, dict(dom=1, cat=2, x=purchase, payload=pl), t), (t, 2, dict(dom=s, cat=3, x=purchase, payload=pl), t),
               (c, 1, dict(dom=s, cat=4, x=purchase, payload=pl), c)]
    for pos, t, n, x in pays:
        ev.append((pos, 3, dict(dom=p.ledger(0), cat=5, x=x, payload=struct.pack('<IH', 1, n)), t))
    for k in range(24*days+1):
        t = T0+k*H; ev.append((t, 0, dict(status=0xFC), t))
    ev.sort(key=lambda z: z[:2])
    for q, (_, _, f, t) in enumerate(ev, 1):
        f = dict(f); st = f.pop('status', 1)
        _, dead, _ = m.push(rec(st, q, t, layout=0xA0 if st == 1 else 0, **f)); assert dead is None
        if st == 0xFC: l = m.ledgers[0]; snaps[t] = (l.posted_balance, l.past_due, l.cycle_late_fee)
    return p, m, snaps

at = lambda day, h=0, s=0: T0 + day*D + h*H + s*10**9   # day 0 = 1 January 2028
show = lambda s: 'posted_balance %d, past_due %d, cycle_late_fee %d' % s

_, _, s = run(60, 600000, [(at(9, 12), at(9, 12), 1, 100), (at(11, 12), at(11, 12), 0, 600000)])
print('1 overtaken: number 1 (100) on 10 Jan, number 0 (600,000) on 12 Jan, due 24 Jan. After 25 Jan 00:00:', show(s[at(24)]))
late = at(24) + 1; stamp = at(23, 23, 3599)
_, _, s = run(60, 600000, [(late, stamp, 0, 600000)])
print('2 stamped 24 Jan 23:59:59, standing after the TICK of 25 Jan 00:00. After 25 Jan 01:00:', show(s[at(24, 1)]))
p, m, _ = run(274, 0, [(at(0, 15), at(0, 15), 0, 10000)])
print('3 credit balance never refunded, new_balance S0..S8:', [m.statements[p.statement(0, c)].new_balance for c in range(9)])
