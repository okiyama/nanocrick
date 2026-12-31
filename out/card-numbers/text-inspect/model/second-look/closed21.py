"""What a sender without the key sees at version 21: each number with a wrong value, a claim, and none; what the dead letter shows."""
from stated_v21 import *
D, _ = load(open(sys.argv[1]).read()); p = Params(**v6.BASE); T0, T = v6.when('31 Dec 23:00'), v6.when('1 Jan 09:30')
base = [recs(p, T0, w, D, 21)[0] for w in ('ACCOUNT_OPEN account 0, limit 100,000, cycle day 15', 'CREDENTIAL account 0, issue first token, device wallet, last month 3', 'CREDENTIAL account 0, issue second token, device wallet, last month 3', 'CREDENTIAL account 0, end second token', 'CREDENTIAL account 0, issue virtual card, reusable, 10,000, last month 3')]
base[3] = recs(p, T0 + 10 ** 9, 'CREDENTIAL account 0, end second token', D, 21)[0]
for name, c in (('own', 0), ('token, good', 1), ('token, ended', 2), ('virtual card', 3), ('nobody\'s', None)):
    for how in ('contactless', 'online', 'keyed'):
        for wrong in ((True,) if how == 'contactless' else (False,)):
            v = 9100001121212128 if c is None else D[0, c]; y = Year(p); [y.push(b) for b in base]; t0 = bytes(y.m.table); e0 = len(y.m.egress); out = []
            for b in recs(p, T, f'request: account 0, request 3, 100, {how}, number {v}', D, 21):
                g = bytearray(b)
                if wrong: g[88:96] = bytes(8)
                seal(g); out.append(y.push(bytes(g)))
            d = y.m.dead[-1] if isinstance(out[0], tuple) else None
            print(f'{name:14} {how:12} {"wrong value" if wrong else "no value":12}', out[0], 'account in the dead letter' if d and U(d, 16, "I") else 'no account in it' if d else '', 'EMITTED' if len(y.m.egress) > e0 else '', 'table unchanged' if bytes(y.m.table) == t0 else 'log ' + hex(y.m.auth(0).decision_log))
