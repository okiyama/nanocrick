"""cheap.py N [K M]: would two cheap comparisons of a barrier with the one before it catch the misreadings that pass every invariant?
C1: a dispute opened by the one step between has SET_ASIDE exactly when `grace` was 0 at the barrier before (no credit in the cycle).
C2: the state of a claim taken in by that step is 9, 10, 11 or 1 as the claim, the statements and the disputes of the barrier before say.
Needs the author's directory (copied) as the current directory."""
import sys, os, collections, itertools, struct
sys.path.insert(0, os.getcwd())
import disputes_check as dc, disputes_a
from disputes_a import DAY_NS, OPENED, WITHDRAWN, SET_ASIDE, error_place
inv, ex, u = dc.inv, dc.ex, dc.u
def copy(m): return [(m.ledger(a).grace, m.ledger(a).cycles_closed, {d_k: bytes(m.dispute(a, d_k).b) for d_k in range(m.D)}, any(d.credited and d.closed_cycle == m.ledger(a).cycles_closed for d in m.disputes(a))) for a in range(m.A)]
def cheap(m, old, h):
    out = set(); p, S = h.steps[-1]; lo, hi = p // DAY_NS, (S - 1) // DAY_NS
    for a in range(m.A):
        grace, v, was, cr = old[a]; now = [m.dispute(a, k) for k in range(m.D)]; cut = lambda c: m.statement(a, c).cut_day
        for k, d in enumerate(now):
            if not d.state or was[k][48]: continue
            day = min(max((m.OPEN_NS if hasattr(m, 'OPEN_NS') else m.START_DAY * DAY_NS) // DAY_NS + d.claim_s // 86400, lo), hi)
            if 1 <= d.state <= 6 and not cr and bool(d.marks & SET_ASIDE) != (grace == 0): out.add('C1')
            if d.state in (7, 8): continue
            terms = []                                       # the disputes when this claim was looked at: those before, then those of lower number of this step
            for j, e in enumerate(now):
                if j == k or not 1 <= e.state <= 6: continue
                if was[j][48]: terms.append((e, was[j][48], int.from_bytes(was[j][60:64], 'little')))
                elif j < k: terms.append((e, 1, 0))
            want = 1
            left = m.slot(d.approval_slot).posted - sum(e.disputed if s == 1 else c for e, s, c in terms if e.approval_slot == d.approval_slot and e.reason != 4) if d.reason != 4 else 1
            if any(s != 6 and e.reason == d.reason and error_place(e) == error_place(d) for e, s, c in terms): want = 9
            elif d.reason != 1 and d.shown_on < v and day > cut(d.shown_on) + 60: want = 10
            elif left <= 0: want = 11
            if want != (d.state if d.state > 6 else 1): out.add('C2')
    return out
def judged(d, recs, onto=None):
    m, old, bad, last = dc.new_a(d), None, set(), 0; h, other = inv.History(m), onto(d) if onto else None
    for r in recs:
        h.feed(r, m.push(r))
        if other: other.push(r)
        if r[22] == 0xFF:
            keep = None
            if other:
                t, keep = dc.table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count): m.slot(k).b[:] = t[64 * k:64 * k + 64]
            if old and len(h.steps) == last + 1: bad |= cheap(m, old, h)
            old, last = copy(m), len(h.steps)
            if keep is not None:
                for k, s in m.slots.items(): s.b[:] = keep.get(k, bytes(64))
    return bad
SILENT = ['every disputed amount is free of interest', '59 days', 'the 60 days run from the closing day', 'one dispute for a part, whatever the error', 'a withdrawn claim bars the same error',
 'the running sum keeps the days of the credited amount', 'interest on interest that came back stays', 'a purchase credited in its own cycle still costs', 'the disputed amount costs interest while it is in dispute',
 'unauthorized use has 60 days as well', 'what was denied lowers what can be disputed', 'one dispute for a purchase and an error', 'money that is claimed again is set aside twice']
if __name__ == '__main__':
    n = int(sys.argv[1]); cases = [c[1:] for c in dc.pool(n) if c[1]['R'] == 11]; names = [w[0] for w in dc.W]; print('all 13 are in the author\'s list', all(s in names for s in SILENT))
    print('right model', len(cases), 'streams:', collections.Counter(x for c in cases for x in judged(*c)) or 'silent', flush=True)
    for what, *pairs in dc.W:
        if what not in SILENT: continue
        make = lambda d, mod=dc.plant(pairs): dc.new_b(d, mod)
        c = collections.Counter(); hits = 0
        for s in ex.sections():                              # on the examples that show it
            if not s.startswith('E') : continue
            try: d, recs, _ = ex.records(s)
            except Exception: continue
            if d.get('R') != 11 or not dc.shows(make, d, recs): continue
            hits += 1
            for x in judged(d, recs, make): c[x] += 1
        print(what, '| examples', hits, dict(c) or 'silent', flush=True)
