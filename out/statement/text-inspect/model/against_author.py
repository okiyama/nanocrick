"""My model against the author's vectors (vectors) and against the author's A and B on my own streams (streams N [FIRST])."""
import sys, json, os, hashlib, collections, time
sys.dont_write_bytecode = True
from cardrules import Model, Params, Refused, resume
AU = os.environ.get('AUTHOR', '../author'); sys.path[:0] = [AU + '/statement', AU + '/interest', AU + '/mid-year-rule']
def mine(d):
    p = Params(d.get('A', 1000), d['START_DAY'], d['DAYS'], d['N'], d.get('I', 4), d.get('RUN_TAG', 1), d.get('LATE_FEE_FIRST', 3000), d.get('LATE_FEE_REPEAT', 4100), d.get('HOLD_DAYS', 7), d.get('LATE_FEE_FIRST_MAX', 3000), d.get('LATE_FEE_REPEAT_MAX', 4100))
    return Model(d['R'], p)
def vectors():
    n = bad = recs = 0; kinds = collections.Counter()
    for v in json.load(open(AU + '/statement/vectors.json'))['vectors']:
        m = mine(v['params']); n += 1; kinds[v['params']['R']] += 1
        for h in v['records']: m.apply(bytes.fromhex(h).ljust(128, b'\0')); recs += 1
        got = hashlib.sha256(m.table).hexdigest(), hashlib.sha256(b''.join(m.egress)).hexdigest(), hashlib.sha256(b''.join(m.dead)).hexdigest()
        want = v['table_sha256'], v['egress_sha256'], v['dead_letters_sha256']
        if got != want: bad += 1; print(v['name'], [a == b for a, b in zip(got, want)])
    print(n, 'vectors', dict(kinds), recs, 'records,', bad, 'differences')
def streams(n, first=0):
    import statement_a, statement_b, limit_check; from gen import make
    NAMES = {**limit_check.life.NAMES, 'LATE_FEE_FIRST_MAX': 'late_fee_first_max', 'LATE_FEE_REPEAT_MAX': 'late_fee_repeat_max'}; tab = limit_check.table
    tot = collections.Counter(); bad = []
    for s in range(first, first + n):
        d, recs = make(s); me = mine(d); a = statement_a.Model(**d); b = statement_b.Card(statement_b.Params(**{NAMES[k]: v for k, v in d.items()}))
        ok = True
        for i, r in enumerate(recs):
            me.apply(r); a.push(r); b.push(r); tot['records'] += 1
            if r[22] == 0xFF or i == len(recs) - 1:
                tot['tables'] += 1; t = bytes(me.table); ta, tb = tab(a), tab(b)
                if t != ta or t != tb:
                    k = next(k for k in range(0, len(t), 64) if t[k:k+64] != ta[k:k+64] or t[k:k+64] != tb[k:k+64]); bad.append((s, i, me.kind(k // 64), t == ta, t == tb, t[k:k+64].hex(), ta[k:k+64].hex(), tb[k:k+64].hex())); ok = False; break
        if ok and (b''.join(me.egress) != b''.join(a.egress) or b''.join(me.dead) != b''.join(a.dlq) or b''.join(a.egress) != b''.join(b.egress) or b''.join(a.dlq) != b''.join(b.dlq)): bad.append((s, 'outputs'))
        tot['streams'] += 1; tot['dead'] += len(me.dead); tot['versions ' + str(d['R'])] += 1
        for q in range(me.p.A):
            if d['R'] == 22:
                for j in range(me.C):
                    g = me.page(q, j); tot['waived'] += g.waived > 0; tot['corrected'] += g.corrected_day > 0; tot['fees back'] += g.fees_back > 0; tot['interest back'] += g.interest_back > 0; tot['cut by the bound'] += g.interest_day > 0 and g.interest_back < g.interest_asked; tot['both'] += g.waived_day > 0 and g.corrected_day > 0; tot['partly'] += 0 < (me.judge(q)[j][3] if j < me.ledger(q).cycles_closed else 0) < me.charged(q, j); tot['later fees taken'] += j < me.ledger(q).cycles_closed and g.fees_back > me.charged(q, j)
    print(dict(tot)); print(len(bad), 'differences'); [print(x) for x in bad[:5]]
if __name__ == '__main__': vectors() if sys.argv[1] == 'vectors' else streams(*map(int, sys.argv[2:]))
