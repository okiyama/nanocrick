#!/usr/bin/env python3
"""My own planted errors for version 12: wrong rules put into my model by replacing text, judged by the 40 examples, the author's 40 vectors, and by my
invariants at the barriers of the vectors.  plants_v12.py EXAMPLES VECTORS [PART OF]"""
import sys, json, types
import cardrules, cardrules.model as M, cardrules.cred as C
import stated_v12 as S
from vectors_v4 import diff
MS, CS = open(M.__file__).read(), open(C.__file__).read()
ISS = "elif cred.state(w) == 0:\n"; TAKE = "if r == 1:\n            s.holds_window += x\n            if c == 3:\n                s.card_left -= x"
P = [
 ('an issue after an end sets kind and month and stays ended', 'm', ISS, "elif cred.state(w) == 2 and cred.kind(w) == 0: setattr(s, f, k | 16 | mo << 5 | shop << 12)\n        " + ISS),
 ('a second issue raises the limit', 'm', ISS, "elif cred.state(w) == 1 and c == 3 and s.card_left < struct.unpack_from('<q', b, 24)[0]: s.card_left = struct.unpack_from('<q', b, 24)[0]\n        " + ISS),
 ('an end sets card_left to 0', 'm', "if act == 2: setattr(s, f, w & ~24 | 16)", "if act == 2:\n            setattr(s, f, w & ~24 | 16)\n            if c == 3: s.card_left = 0"),
 ('an end of a number never issued does nothing', 'm', "if act == 2: setattr", "if act == 2 and cred.state(w) == 0: pass\n        elif act == 2: setattr"),
 ('an issue waits for an open account', 'm', ISS, "elif s.status == 0: pass\n        " + ISS),
 ('an end waits for an open account', 'm', "if act == 2: setattr", "if act == 2 and s.status == 0: pass\n        elif act == 2: setattr"),
 ('the limit is taken at any issue of class 3', 'm', "            if c == 3: s.card_left = struct.unpack_from('<q', b, 24)[0]", "        if act == 1 and c == 3: s.card_left = struct.unpack_from('<q', b, 24)[0]"),
 ('late: the virtual card before the presentation', 'm', "r = 8 if refused else 7 if c == 3 else", "r = 7 if c == 3 else 8 if refused else"),
 ('late: a virtual card that is not good gets 9', 'm', "r = 8 if refused else 7 if c == 3 else", "r = 8 if refused else (7 if good else 9) if c == 3 else"),
 ('late: a virtual card is counted by the network', 'm', "r = 8 if refused else 7 if c == 3 else m._network(s, n, x)", "r = 8 if refused else (m._network(s, n, x), 7)[1] if c == 3 else m._network(s, n, x)"),
 ('late: a good token is approved beyond the sum', 'm', "7 if c == 3 else m._network(s, n, x)", "7 if c == 3 else 6 if c and n >= s.network_next and x <= m.p.STANDIN_MAX_AMOUNT else m._network(s, n, x)"),
 ('in time: open account before the virtual card', 'm', "elif not good: r = 9\n        elif s.status == 0: r = 3", "elif s.status == 0: r = 3\n        elif not good: r = 9"),
 ('in time: presentation before the virtual card', 'm', "elif not good: r = 9\n        elif s.status == 0: r = 3\n        elif refused: r = 8", "elif not good and not refused: r = 9\n        elif s.status == 0: r = 3\n        elif refused: r = 8"),
 ('controls before the request limit', 'm', "elif not within: r = 5\n        elif c == 3 and (x > s.card_left or (cred.kind(w) >= 6 and cred.merchant(w) != shop)): r = 10", "elif c == 3 and (x > s.card_left or (cred.kind(w) >= 6 and cred.merchant(w) != shop)): r = 10\n        elif not within: r = 5"),
 ('another merchant is 9 for a locked card', 'm', "elif s.status == 0: r = 3\n        elif refused: r = 8", "elif c == 3 and cred.kind(w) >= 6 and cred.merchant(w) != shop: r = 9\n        elif s.status == 0: r = 3\n        elif refused: r = 8"),
 ('an amount equal to card_left is refused', 'm', "x > s.card_left or", "x >= s.card_left or"),
 ('beyond the log the card is spent', 'm', "if i >= 16 or s.decision_log", "if i >= 16 and c == 3 and r == 1: s.card_left -= x\n        if i >= 16 or s.decision_log"),
 ('a repeat spends again', 'm', "if i >= 16 or s.decision_log", "if i < 16 and s.decision_log >> 4 * i & 15 == 1 and c == 3 and r == 1: s.card_left -= x\n        if i >= 16 or s.decision_log"),
 ('single use ends at a decline for funds too', 'm', "s.decision_log |= r << 4 * i\n", "s.decision_log |= r << 4 * i\n        if r == 2 and c == 3 and cred.kind(w) in (5, 7): s.card_word = w & ~24 | 16\n"),
 ('single use at one merchant does not end', 'm', "if cred.kind(w) in (5, 7): s.card_word", "if cred.kind(w) == 5: s.card_word"),
 ('a reusable card with nothing left ends', 'm', "if cred.kind(w) in (5, 7): s.card_word", "if cred.kind(w) in (5, 7) or s.card_left == 0: s.card_word"),
 ('a used single use card has 0 left', 'm', "if cred.kind(w) in (5, 7): s.card_word = w & ~24 | 16", "if cred.kind(w) in (5, 7): s.card_word = w & ~24 | 16; s.card_left = 0"),
 ('a refused number leaves network_next', 'm', "s.network_next = max(s.network_next, n + 1)\n        if i < 0: return\n        s.window_next = max(s.window_next, n + 1)\n        if i >= 16 or", "s.network_next = s.network_next if c in (1, 2) and not good else max(s.network_next, n + 1)\n        if i < 0: return\n        s.window_next = max(s.window_next, n + 1)\n        if i >= 16 or"),
 ('a refused token is not counted by the limit', 'm', "within = m._within(a, n); s = m.auth(a); i = n - s.window_base; shop,", "s = m.auth(a); within = m._within(a, n) if not (s.token_1 >> 3 & 3 == 2 and struct.unpack_from('<Q', b, 32)[0] == cred.number(1, a, m.p.I)) else True; i = n - s.window_base; shop,"),
 ('a TICK ends the month it lies in', 'm', "cred.month(v) < m.month_of(S)", "cred.month(v) <= m.month_of(S)"),
 ('the month of the day before the TICK', 'm', "cred.month(v) < m.month_of(S)", "cred.month(v) < m.month_of(S - 1)"),
 ('months of 30 days', 'm', "return 12 * (y - y0) + mo - m0", "return (S // DAY_NS - m.p.START_DAY) // 30"),
 ('months end only when a day closes', 'm', "        if R >= 12:                                       # tokens", "        if R >= 12 and closes:                            # tokens"),
 ('the month of a virtual card is not looked at', 'm', "for f in cred.FIELD.values():", "for f in ('token_1', 'token_2'):"),
 ('months only of accounts that are open', 'm', "if cred.state(v) == 1 and cred.month(v) <", "if s.status and cred.state(v) == 1 and cred.month(v) <"),
 ('the merchant is compared in 20 bits (token)', 'c', "merchant(w) == shop) or", "merchant(w) == shop & 0xFFFFF) or"),
 ('the merchant is compared in 20 bits (card)', 'm', "cred.merchant(w) != shop)", "cred.merchant(w) != shop & 0xFFFFF)"),
 ('a device wallet token is good at a chip terminal', 'c', "(k == 1 and mode == 2)", "(k == 1 and mode in (1, 2))"),
 ('a virtual card is good on a swipe', 'c', "return mode in (4, 5, 6)", "return mode in (3, 4, 5, 6)"),
 ('an online token is good on file', 'c', "(k == 3 and mode == 6)", "(k == 3 and mode in (5, 6))"),
 ('class 2 may not be of kind 1', 'c', "if merchant and kind not in", "if c == 2 and kind == 1: return True\n    if merchant and kind not in"),
 ('month 127 is malformed', 'c', "month > 127", "month > 126"),
 ('merchant 1,048,575 is malformed', 'c', "merchant > 1_048_575", "merchant >= 1_048_575"),
 ('merchant 0 is malformed for a locked kind', 'c', "if merchant and kind not in (2, 6, 7): return True", "if bool(merchant) != (kind in (2, 6, 7)): return True"),
 ('a limit of 99,999,999 is malformed', 'c', "return not 1 <= prim <= TOP or", "return not 1 <= prim <= TOP - (c == 3) or"),
 ('an end may carry any amount', 'c', "or prim != TOP\n", "or not 1 <= prim <= TOP\n"),
]
def build(where, a, b):
    ms, cs = MS, CS
    if where == 'm': assert ms.count(a) == 1, (a, ms.count(a)); ms = ms.replace(a, b)
    else: assert cs.count(a) == 1, (a, cs.count(a)); cs = cs.replace(a, b)
    f = types.ModuleType('cardrules.cred'); exec(compile(cs, 'cred*', 'exec'), f.__dict__)
    m = types.ModuleType('cardrules.model_'); m.__package__ = 'cardrules'; sys.modules['cardrules.model_'] = m
    exec(compile(ms.replace('from . import front, cred', 'from . import front'), 'model*', 'exec'), m.__dict__); m.cred = f; m.Refused = cardrules.Refused; return m
if __name__ == '__main__':
    text = open(sys.argv[1]).read(); V = json.load(open(sys.argv[2]))['vectors']; k0, of = (int(sys.argv[3]), int(sys.argv[4])) if len(sys.argv) > 3 else (0, 1)
    from cardrules import Params, Checker
    for name, w, a, b in P[k0::of]:
        m = build(w, a, b)
        try: _, _, bad = S.judge(text, m.Model); ex = sorted({(z[0] if isinstance(z, tuple) else str(z))[:3] for z in bad}); ne = len(bad)
        except Exception as e: ne, ex = 'stops', repr(e)[:80]
        hit = 0; viol = set()
        for v in V:
            q = v['params']; p = Params(*(q.get(k) for k in 'A START_DAY DAYS N I RUN_TAG LATE_FEE_FIRST LATE_FEE_REPEAT HOLD_DAYS STANDIN_TIMER_MS STANDIN_MAX_AMOUNT STANDIN_DAY_SUM STANDIN_DAY_COUNT'.split()))
            try:
                x = m.Model(q['R'], p); ck = Checker()
                for h in v['records']:
                    if x.apply(bytes.fromhex(h).ljust(128, b'\0')) == 'checkpoint': viol |= {y[0] for y in ck.check(x)}
                hit += bool(diff(v, x))
            except Exception as e: hit += 1; viol.add('stops')
        print(f"{name:58} examples {ne} {' '.join(ex) if isinstance(ex, list) else ex}; vectors {hit}; invariants {' '.join(sorted(viol)) or 'none'}", flush=True)
