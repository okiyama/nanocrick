"""REFUND-083 (left after refunds) and DISP-142 with no dispute, from the bytes of a table alone, against the author's two models, on the streams of random_v9.
python3 left83.py FIRST STEP SECONDS DIR   one line a stream: random_v9.one, then the figure for every approval at every fourth barrier and at the end."""
import sys, json, time, struct
import random_v9 as rv
def figure(p, t, a, n):
    h = p.approval(a, n); posted, = struct.unpack_from('<I', t, 64 * h + 56); back = 0
    for k in range(p.F):
        o = 64 * p.refund(a, k)
        if t[o + 48] == 1 and struct.unpack_from('<I', t, o + 4)[0] == h: back += struct.unpack_from('<I', t, o + 8)[0]
    return max(0, posted - back), posted, back
def lefts(seed, d):
    p, recs, _ = rv.make(seed); list(rv.theirs(p, recs[:1], d)); import refunds_check as rc
    q = dict(R=9, F=p.F, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    m = rv.Model(9, p); a, b = rc.new_a(q), rc.new_b(q); n = pos = zero = over = 0; bad = []; c = 0
    for i, r in enumerate(recs):
        m.apply(r); a.push(r); b.push(r); c += r[22] == 0xFF
        if i == len(recs) - 1 or r[22] == 0xFF and c % 4 == 0:
            for x in range(p.A):
                for k in range(p.N):
                    f, posted, back = figure(p, bytes(m.table), x, k); h = p.approval(x, k); n += 1; pos += 0 < f < posted; zero += f == 0 < posted; over += back > posted
                    if not f == a.left_after_refunds(x, h) == b.left_after_refunds(x, h): bad.append((i, x, k, f))
    return dict(figures=n, part=pos, nothing=zero, more_back_than_posted=over), bad
if __name__ == '__main__':
    first, step, secs, d = int(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]; t = time.time(); s = first
    while time.time() - t < secs and s < 20200:
        c, m = rv.one((s, d)); f, bad = lefts(s, d); print(json.dumps([s, dict(c), [str(x) for x in m], f, bad[:3]]), flush=True); s += step
