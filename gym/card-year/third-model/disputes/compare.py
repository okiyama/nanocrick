"""Runs models A and B on the streams of streams.py: python3 compare.py FIRST_SEED COUNT.
Provisional: built on the draft's recommended option. Julian has not ruled.

At every CHECKPOINT the two tables are compared byte for byte and each model's checker judges its own table; at the end also
egress and dead letters. The census says what the streams reached."""
import collections, struct, sys
import model_a, model_b, streams

class Diff(Exception): pass

def encode(p, records):
    s, out = model_a.Stream(p), []
    for q in records:
        k, ts, *x = q
        if k == "open": out.append(s.open(ts, *x))
        elif k in ("decide", "record", "clear"): out.append(s.leg({"decide": 2, "record": 3, "clear": 4}[k], ts, *x))
        elif k == "pay": out.append(s.payment(ts, *x))
        elif k == "claim": out.append(s.claim(ts, *x))
        elif k == "verdict": out.append(s.verdict(ts, *x))
        elif k == "tick": out.append(s.tick(ts))
        else: out.append(s.ckpt(ts))
    return out

def run(st, judge=True, A=model_a, B=model_b):
    q = st["params"]; p = A.Params(**q); a, b = A.Model(p), B.Model(**q)
    recs = encode(model_a.Params(**q), st["records"])
    for i, (r, raw) in enumerate(zip(st["records"], recs)):
        a.push(raw); b.push(raw)
        if r[0] != "ckpt": continue
        x, y = a.image(), bytes(b.t)
        if x != y:
            n = next(n for n in range(len(x)) if x[n] != y[n]); raise Diff("record %d: slot %d byte %d" % (i, n // 64, n % 64))
        if judge:
            bad = a.check() or b.check()
            if bad: raise Diff("record %d: a checker reports %s" % (i, bad[:3]))
    if a.egress != b.egress or a.dlq != b.dlq: raise Diff("egress or dead letters")
    return a, recs

def census(a):
    c = collections.Counter(streams=1, dead=len(a.dlq)); p = a.p
    for x in range(p.A):
        m, D = a.led(x).cycles_closed, a.disputes(x); c["statements"] += m; memo = {}
        for q in D: c["state %d" % q.state] += 1; c["fee credited"] += q.fee_credited > 0
        for i in range(m):
            F, P = a.FP(x, i)
            if not F: continue
            K = a.K(x, i, m, memo); c["fees"] += 1; c["fees wholly credited"] += K == 0; c["fees credited in part"] += 0 < K < F
            Y = a.Y(x, i, m); c["fee credited without a credited item on its statement after the due day"] += K < F and not Y
            plain = model_a.M(a.st(x, i).new_balance - a.X(x, i) - Y, a.st(x, i).late_fee)
            c["an earlier fee decides"] += K < (0 if P >= plain else min(F, plain))
    return c

if __name__ == "__main__":
    first, count = int(sys.argv[1]), int(sys.argv[2]); total, left = collections.Counter(), 0
    for seed in range(first, first + count):
        try: total += census(run(streams.make(seed))[0])
        except (Diff, AssertionError) as e: left += 1; print("seed", seed, type(e).__name__, e)
    print(dict(total)); print("differences left:", left); sys.exit(bool(left))
