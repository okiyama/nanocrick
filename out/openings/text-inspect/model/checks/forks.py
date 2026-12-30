"""Hard places 2 and 3: readings of the opening day that the text rejects, each on a stream of its own."""
import sys, struct
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model'); sys.dont_write_bytecode = True
from cardrules import *; from cardrules.records import *; from cardrules.model import iso, epoch_day
import cardrules.model as M
H = 3600 * 10 ** 9
class Taken(Model): pass
class ZeroNaive(Model):
    """0 = open since before the year: the first effective step of the run leaves 0; a later one gives its day to nobody it cannot tell apart, so everything with 0 closes"""
    def _find(m, S): pass
    def _close(m, a, d, cut):
        if m.R >= 18:
            m.R = 7
            try: return super()._close(a, d, cut)
            finally: m.R = 18
class ZeroMark(Model):
    """0 = open since before the year or since before the change; intake marks a new account in a reserved byte of AUTH (byte 63 here), the finding step clears the mark"""
    def _open(m, a, limit, cyc):
        was = m.auth(a).status; super()._open(a, limit, cyc)
        if not was and m.R >= 18: m.table[64 * m.p.auth(a) + 63] = 1
    def _find(m, S):
        for a in range(m.p.A):
            i = 64 * m.p.auth(a) + 63
            if m.table[i]: m.ledger(a).opening_day = (S - 1) // DAY_NS - m.p.START_DAY + 2; m.table[i] = 0
    def _close(m, a, d, cut):
        if m.R >= 18 and m.ledger(a).opening_day == 0:
            m.R = 7
            try: return super()._close(a, d, cut)
            finally: m.R = 18
        return super()._close(a, d, cut)
class Message(Model):
    """the day the message states; kept between intake and step in program memory only"""
    clip = False
    def apply(m, b):
        ts = struct.unpack_from('<Q', b, 8)[0]; dm = struct.unpack_from('<I', b, 16)[0]; op = b[22] == 1 and b[20] == 1 and 1 <= dm <= m.p.A and m.auth(dm - 1).status == 0
        r = super().apply(b)
        if op and r == 'accepted': m.__dict__.setdefault('said', {})[dm - 1] = ts // DAY_NS
        return r
    def _find(m, S):
        lo = (m.__dict__.get('last', 0) or m.p.START_DAY * DAY_NS) // DAY_NS; hi = (S - 1) // DAY_NS
        for a in range(m.p.A):
            if m.auth(a).status == 1 and m.ledger(a).opening_day == 0:
                d = m.__dict__.get('said', {}).get(a, hi)                    # after a restart the stated day is gone
                if m.clip: d = min(max(d, lo), hi)
                m.ledger(a).opening_day = d - m.p.START_DAY + 2
        m.last = S
class Clipped(Message): clip = True
def play(cls, R, p, recs, restart=(), change=None):
    m = cls(R, p); n = 0
    for r in recs:
        o = m.apply(r)
        if o == 'checkpoint':
            n += 1; k = struct.unpack_from('<Q', r)[0]
            if k in restart or k == change:
                q = cls(18 if k == change else m.R, p); q.table[:] = m.table; q.last_epoch = m.last_epoch; q.opened_before, q.vo5 = m.opened_before, m.vo5; q.__dict__['last'] = m.__dict__.get('last', 0); q.egress, q.dead = m.egress, m.dead; m = q
    return m
def show(name, m, a=0):
    l = m.ledger(a); print(f'  {name}: field {l.opening_day}' + ''.join(f'; {iso(z.closing_day)} (cut {iso(z.cut_day)}) purchases {z.purchases} balance {z.new_balance} minimum {z.minimum_due} due {iso(z.due_day)} fee {z.late_fee}' for z in (m.statement(a, c) for c in range(min(m.p.C, l.cycles_closed)))))
def stream(p, ticks, evs, cps=()):
    e = [(t, 0, tick(t, i + 1)) for i, t in enumerate(ticks)] + [(t, 1, checkpoint(t, k)) for k, t in cps] + [(t, 2, r) for t, r in evs]
    e.sort(key=lambda x: x[:2]); return [x[2] for x in e] + [eos((p.START_DAY + p.DAYS) * DAY_NS)]
sd = epoch_day(2028, 5, 1); at = lambda mo, d, h=0, mi=0: epoch_day(2028, mo, d) * DAY_NS + h * H + mi * H // 60
def hours(p, *gaps): return [t for t in (p.START_DAY * DAY_NS + i * H for i in range(24 * p.DAYS + 1)) if not any(a < t < b for a, b in gaps)]
def P(): return Params(1, sd, 92, 4, 4, 1, 3000, 4100, 7)
def buy(p, n, t, x): return [(t, auth_decide(p, 0, n, t, x)), (t, auth_record(p, 0, n, t, x)), (t, clearing(p, 0, n, t, x))]
if __name__ == '__main__':
    p = P()
    print('A. cycle day 15, open since before the range, purchase of 3 May; the version changes at the CHECKPOINT of 15 May 00:00')
    e = [(at(5, 1) - H, account_open(p, 0, at(5, 1) - H, 90000, 15))] + buy(p, 0, at(5, 3, 9), 30000); cp = [(k, at(5, k)) for k in range(1, 32)]; r = stream(p, hours(p), e, cp)
    show('version 18 throughout', play(Taken, 18, p, r)); show('version 7 throughout', play(Taken, 7, p, r)); show('text, change forced', play(Taken, 7, p, r, change=15)); show('0 = before the year, change', play(ZeroNaive, 7, p, r, change=15)); show('mark in AUTH, change', play(ZeroMark, 7, p, r, change=15))
    print('B. the fault: opened 16 May 10:00, cycle day 15, no TICK after 14 May 20:00 and before 17 May 00:00; version 18 throughout')
    e = [(at(5, 16, 10), account_open(p, 0, at(5, 16, 10), 90000, 15))] + buy(p, 0, at(5, 16, 11), 30000); r = stream(p, hours(p, (at(5, 14, 20), at(5, 17))), e)
    for c in (Taken, ZeroNaive, ZeroMark, Message): show(c.__name__, play(c, 18, p, r))
    print('C. an account opened under version 7 at 14 May 23:30, after the last TICK before a CHECKPOINT of 14 May 23:45 at which the version changes; cycle day 14; no TICK until 16 May 00:00')
    e = [(at(5, 15, 1), account_open(p, 0, at(5, 15, 1), 90000, 14))] + buy(p, 0, at(5, 15, 2), 30000); r = stream(p, hours(p, (at(5, 14, 22), at(5, 16))), e, [(1, at(5, 15, 1) + 1)])
    r2 = r; show('mark in AUTH, change with the account not yet found', play(ZeroMark, 7, p, r2, change=1)); show('text, change forced', play(Taken, 7, p, r2, change=1))
    print('D. one missing TICK: opened 14 May 23:20, cycle day 15, only the TICK of 15 May 00:00 is missing')
    e = [(at(5, 14, 23, 20), account_open(p, 0, at(5, 14, 23, 20), 90000, 15))] + buy(p, 0, at(5, 14, 23, 30), 30000); r = stream(p, hours(p, (at(5, 14, 23), at(5, 15, 1))), e)
    for c in (Taken, Message, Clipped): show(c.__name__, play(c, 18, p, r))
    print('E. outage of 60 hours: opened 13 May 10:00, cycle day 15, purchase 13 May, none paid; no TICK from 13 May 09:00 to 16 May 01:00; barriers at 14 and 15 May 00:00')
    e = [(at(5, 13, 10), account_open(p, 0, at(5, 13, 10), 90000, 15))] + buy(p, 0, at(5, 13, 11), 30000); r = stream(p, hours(p, (at(5, 13, 9), at(5, 16, 1))), e, [(1, at(5, 14)), (2, at(5, 15))])
    for c in (Taken, Message, Clipped): show(c.__name__, play(c, 18, p, r)); show(c.__name__ + ', restart at the barrier of 15 May', play(c, 18, p, r, restart=(2,)))
    print('F. a date that is wrong: arrives 16 May 10:00, stamped 13 May; cycle day 15; TICK every hour; and stamped 20 May, cycle day 18')
    for st, cd in ((at(5, 13), 15), (at(5, 20), 18)):
        e = [(at(5, 16, 10), account_open(p, 0, st, 90000, cd))] + buy(p, 0, at(5, 16, 11), 30000)
        for nm, g in (('every hour', ()), ('no TICK 14 May 20:00 to 17 May 00:00', ((at(5, 14, 20), at(5, 17)),))):
            r = stream(p, hours(p, *g), e)
            for c in (Taken, Message, Clipped): show(f'stamped {iso(st // DAY_NS)}, {nm}, {c.__name__}', play(c, 18, p, r))
    print('G. an hourly year: opening hours times cycle days for which one outage of k hours skips an owed statement (2028, opening uniform over hours, outage starts in the hour of the opening)')
    from datetime import date, timedelta
    for k in (1, 3, 12, 24, 48, 72, 168):
        n = s = 0
        for i in range(366 * 24):
            t = i; op = t // 24; first = t + k                                                  # hours; the next step stands at the end of hour `first`
            D = first // 24                                                                      # window end (S-1)/DAY with S = (first+1) h
            for d in range(op + 1, D + 1):
                if (date(2028, 1, 1) + timedelta(d)).day <= 28: s += 1
            n += 28
        print('  ', k, 'hours lost:', s, 'of', n, f'= {100 * s / n:.2f} %')
