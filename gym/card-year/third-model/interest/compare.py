"""Runs models A and B on the streams of streams.py and compares them: python3 compare.py FIRST_SEED COUNT.
Provisional: built on the draft's recommended option. Julian has not ruled.

Compared for each stream: the table byte for byte at every midnight barrier and at the end, the records dead-lettered and
the records emitted, and the text of every cut statement. Judged at every midnight barrier: V2 to V4, V13, V19, V20 and
V24 to V29 on every stream, V30 on well-formed ones, V31 between neighbouring barriers, by the checkers of both models."""
import sys, collections
import model_a, streams
from model_a import DAY
from inv_b import check as check_b, grace_fell

def encode(s, st):
    """Logical records to the 128-byte records of model A's encoder; sequence_id is the position, from 1, or the id of a CHECKPOINT."""
    p, out = s.p, []
    for r in st["records"]:
        k, ts = r[0], r[1]; s.seq = len(out)
        if k == "open": out.append(s.raw(ts, 1, 0xA0, 1 + r[2], 1, r[3], bytes([r[4], r[6]]) + r[5].to_bytes(2, "little")))
        elif k in ("decide", "record", "clear"):
            cat = {"decide": 2, "record": 3, "clear": 4}[k]; ap = p.approval(r[2], r[3])
            out.append(s.raw(ts, 1, 0xA0, 1 + r[2] if cat == 2 else ap, cat, r[4],
                             model_a.struct.pack("<IIIHH", 1 + r[2], ap, streams.MERCHANT, streams.MCC, r[5])))
        elif k == "pay": out.append(s.raw(ts, 1, 0xA0, p.ledger(r[2]), 5, r[4], model_a.struct.pack("<IH", 1 + r[2], r[3])))
        elif k == "tick": out.append(s.raw(ts, 0xFC))
        elif k == "ckpt": out.append(s.raw(ts, 0xFF, seq=r[2]))
        else: out.append(s.raw(ts, 0xFE))
    return out

def params_a(q):
    return model_a.Params(q["A"], q["START_DAY"], q["DAYS"], q["N"], q["I"], q["R"], q["RUN_TAG"], q["LATE_FEE_FIRST"], q["LATE_FEE_REPEAT"])

class Diff(Exception): pass

def run(st, judge=True):
    """Runs both models. Returns (table, dead positions, emitted positions, records); raises Diff at the first difference."""
    q = st["params"]; p = params_a(q); s = model_a.Stream(p); a, b = s.m, streams.card(q)
    recs = encode(s, st); dead, emitted, pays = [], [], []
    before_a = before_b = None
    for i, (r, raw) in enumerate(zip(st["records"], recs)):
        nd, ne = len(b.dlq), len(b.egress)
        got = a.push(raw); b.push(streams.to_b(r))
        da, ea = isinstance(got, tuple), got == "emit"
        if da != (len(b.dlq) > nd) or ea != (len(b.egress) > ne): raise Diff("outcome of record %d %s" % (i, r))
        if da: dead.append(i)
        if ea: emitted.append(i)
        if r[0] == "pay" and not da: pays.append((p.ledger(r[2]), r[3], r[4], r[1]))
        if r[0] == "ckpt":
            ta, tb = a.table(), b.table()
            if ta != tb:
                k = next(k for k in range(len(ta)) if ta[k] != tb[k])
                raise Diff("record %d: slot %d byte %d" % (i, k // 64, k % 64))
            if judge and q["R"] >= 4:
                bad, _ = model_a.report(ta, p, pays, st["well_formed"], before_a)
                if bad: raise Diff("record %d: model A's checker reports %s" % (i, sorted(bad)))
                bad = check_b(b, v30=st["well_formed"]) + (grace_fell(before_b, b.ledger) if before_b else [])
                if bad: raise Diff("record %d: model B's checker reports %s" % (i, bad[:3]))
                before_a, before_b = ta, [dict(x) for x in b.ledger]
    if q["R"] >= 4:
        for x in range(q["A"]):
            for c in range(a.le[x].cycles_closed):
                u, v = a.text(x, c), b.shown(x, c)
                if [u[k] for k in ("apr", "balance_subject", "interest_period", "interest_ytd", "pay_by", "no_grace_notice")] != \
                   [v[k] for k in ("apr", "balance_subject", "total_interest", "interest_ytd", "pay_by", "no_grace_notice")]:
                    raise Diff("text of statement %d of account %d" % (c, x))
    return a, dead, emitted, recs

def census(st, a, dead):
    """What a stream reaches, so that agreement is not agreement about nothing."""
    c = collections.Counter(streams=1, well_formed=st["well_formed"], records=len(st["records"]), dead=len(dead))
    c["R%d" % st["params"]["R"]] += 1
    for x, row in enumerate(a.st):
        cut = row[:a.le[x].cycles_closed]; c["statements"] += len(cut)
        for z, y in zip([None] + cut, cut):
            i = model_a.interest(y.interest_sum, a.au[x].rate)
            c["charged_from_start"] += bool(z and z.flags & 2); c["grace_lost"] += bool(y.flags & 2 and not (z and z.flags & 2))
            c["regained"] += bool(z and z.flags & 2 and not y.flags & 2); c["interest_above_0"] += i > 0
            c["no_grace_without_past_due"] += y.flags == 2; c["late_fee"] += y.late_fee > 0; c["cut_late"] += y.cut_day > y.closing_day + 1
            c["never_tested"] += bool(z and z.due_day >= y.closing_day); c["in_credit"] += y.new_balance < 0
            c["exactly_paid"] += bool(z and z.new_balance > 0 and y.payments == z.new_balance); c["one_cent_short"] += bool(z and y.payments == z.new_balance - 1 > 0)
    return c

if __name__ == "__main__":
    first, count = int(sys.argv[1]), int(sys.argv[2]); total, left = collections.Counter(), []
    for seed in range(first, first + count):
        st = streams.make(seed)
        try: a, dead, _, _ = run(st)
        except Diff as e: left.append(seed); print("seed", seed, "well formed" if st["well_formed"] else "not well formed", e); continue
        total += census(st, a, dead)
    print(dict(total)); print("differences left:", len(left))
    sys.exit(bool(left))
