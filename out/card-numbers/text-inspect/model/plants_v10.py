#!/usr/bin/env python3
"""My own planted errors: wrong rules put into my model by replacing text, judged by the worked examples and by the vectors, and by the
invariants over the vectors (with ingress).  plants_v10.py EXAMPLES VECTORS"""
import sys, json, importlib, types
import cardrules, cardrules.model as M, cardrules.front as F, cardrules.invariants as I
import stated_v10 as S, stated_v6 as S6
from vectors_v4 import diff
MS, FS = open(M.__file__).read(), open(F.__file__).read()
DEC = "network = 8 if refused else m._network(s, n, x)"
CODE = "3 if s.status == 0 else 8 if refused else 5 if not within"
PRES = "if m.R >= 10: s.presentation = b[84] + 8 * (b[85] >> 1) + 32 * res"
P = [
 ('late refusal only within the amount limit', 'm', DEC, "network = (8 if x <= m.p.STANDIN_MAX_AMOUNT else 7) if refused else m._network(s, n, x)"),
 ('late refusal uses up the number of approvals', 'm', DEC, "network = 8 if refused else m._network(s, n, x)\n            if routed and late and refused and s.standin_count < m.p.STANDIN_DAY_COUNT: s.standin_count += 1"),
 ('late refusal uses up the sum', 'm', DEC, "network = 8 if refused else m._network(s, n, x)\n            if routed and late and refused: s.standin_sum = min(m.p.STANDIN_DAY_SUM, s.standin_sum + x)"),
 ('late refusal on an account not open is 3', 'm', DEC, "network = (3 if s.status == 0 else 8) if refused else m._network(s, n, x)"),
 ('a refused request exactly at the timer is late', 'm', "late = m.R >= 6 and answer > m.p.STANDIN_TIMER_MS", "late = m.R >= 6 and (answer > m.p.STANDIN_TIMER_MS or refused and answer == m.p.STANDIN_TIMER_MS and answer > 0)"),
 ('in time: presentation after the limit', 'm', CODE, "3 if s.status == 0 else 5 if not within else 8 if refused else 5 if not within"),
 ('in time: presentation before not open', 'm', CODE, "8 if refused else 3 if s.status == 0 else 5 if not within"),
 ('in time: refused only when approvable', 'm', CODE, "3 if s.status == 0 else 8 if refused and within and x <= s.open_to_buy - s.holds_window else 5 if not within"),
 ('refused before the route', 'm', "r = 4 if not routed else", "r = 8 if refused and late else 4 if not routed else"),
 ('network_next stays for a refusal beyond the log', 'm', "s.network_next = max(s.network_next, n + 1)", "s.network_next = s.network_next if refused and i >= 16 else max(s.network_next, n + 1)"),
 ('window_next stays for a refusal beyond the log', 'm', "if i >= 16: s.window_next = max(s.window_next, n + 1); return", "if i >= 16:\n            if not refused: s.window_next = max(s.window_next, n + 1)\n            return"),
 ('refused beyond the log and late counts (author names it)', 'm', DEC, "network = 8 if refused and i < 16 else m._network(s, n, x)"),
 ('a refused request is held (author names it)', 'm', "if r == 1: s.holds_window += x", "if r in (1, 8): s.holds_window += x"),
 ('a refused request in time is held only', 'm', "if r == 1: s.holds_window += x", "if r == 1 or (r == 8 and not late): s.holds_window += x"),
 ('a refused request is counted twice by the limit', 'm', "within = m._within(a, n) if m.R >= 5 else True", "within = m._within(a, n) if m.R >= 5 else True\n        if refused and within and m.auth(a).request_limit > m.auth(a).cycle_requests and m.R >= 5: m.auth(a).cycle_requests += 1"),
 ('a refused request moves limit_next and is not counted', 'm', "if s.cycle_requests < s.request_limit: s.cycle_requests += 1; return True", "if s.cycle_requests < s.request_limit:\n            if not getattr(m, 'ref', False): s.cycle_requests += 1\n            return True"),
 ('a refused late request is not counted by the limit', 'm', "within = m._within(a, n) if m.R >= 5 else True", "within = m._within(a, n) if m.R >= 5 and not (refused and answer > m.p.STANDIN_TIMER_MS) else True"),
 ('the limit does not count when the account is not open', 'm', "within = m._within(a, n) if m.R >= 5 else True", "within = m._within(a, n) if m.R >= 5 and not (refused and m.auth(a).status == 0) else True"),
 ('presentation only when not refused', 'm', PRES, "if m.R >= 10 and res != 3: s.presentation = b[84] + 8 * (b[85] >> 1) + 32 * res"),
 ('presentation from the last record leg', 'm', "elif cat == 3 and not s.legs & 1:", "elif cat == 3 and m.R >= 10 and s.legs & 1: s.presentation = b[84] + 8 * (b[85] >> 1) + 32 * res\n                elif cat == 3 and not s.legs & 1:"),
 ('presentation cleared when the hold ends', 'm', "end = q.settled_s + term", "end = q.settled_s + term; q.presentation = 0"),
 ('presentation cleared by the clearing', 'm', "s.legs |= 2; s.clearing_amount = prim", "s.legs |= 2; s.presentation = 0; s.clearing_amount = prim"),
 ('presentation cleared by a decline at settlement', 'm', "else: q.state = 3\n", "else: q.state = 3; q.presentation = q.presentation & 31\n"),
 ('an advice makes a refusal an approval', 'm', "if q.response == 1 or (m.R >= 6 and q.response == 6):", "if q.response == 1 or (m.R >= 6 and q.response == 6) or (q.response == 8 and q.legs & 4):"),
 ('a refusal stays pending at settlement', 'm', "if q.state == 0 and q.legs & 1 and q.response and not waits:", "if q.state == 0 and q.legs & 1 and q.response and not waits and q.response != 8:"),
 ('a refused request is emitted when late', 'm', "if r in (1, 6):\n", "if r in (1, 6) or r == 8 and late:\n"),
 ('refused legs differ: the record leg withdraws the approval', 'm', PRES, PRES + "\n                    if m.R >= 10 and res == 3 and s.response == 1: s.response = 8"),
 ('bit 0 of evidence is not in the message', 'f', "b[84:88] + b[64:76]", "bytes([b[84], b[85] & 6]) + b[86:88] + b[64:76]"),
 ('contactless has a label of its own', 'f', "else b'CARD\\0\\0\\0\\0'", "else b'TAP\\0\\0\\0\\0\\0' if b[84] == 2 else b'CARD\\0\\0\\0\\0'"),
 ('the key has a line end', 'f', "KEY = bytes.fromhex(", "KEY = b'' if False else bytes.fromhex('0a'*0 + "),
 ('category in place of two zero bytes', 'f', "b[84:88] + b[64:76]", "b[84:86] + b[76:78] + b[64:76]"),
 ('the timestamp is in the message', 'f', "+ b[24:40]", "+ b[24:32] + b[8:16]"),
 ('answer_ms is in the message', 'f', "+ b[24:40]", "+ b[24:32] + b[80:84] + bytes(4)"),
 ('approval slot as request number', 'f', "b[64:76] + b[24:40]", "b[64:68] + b[70:72] + b[68:70] + b[72:76] + b[24:40]"),
 ('online without a result may carry a value', 'f', "if row == 'online' and c in (0, 1) and not p: return 2", "if row == 'online' and c in (0, 1): return 2"),
 ('a claim with a correct value is proven', 'f', "if row == 'claim' and c == 0 and not p: return 2", "if row == 'claim' and c == 0: return 2 if not p else 1 if ok else 3"),
 ('on file with an authentication is claimed', 'f', "if row == 'claim' and c == 0 and not p: return 2", "if row == 'claim' and (c == 0 or b[84] == 5) and not p: return 2"),
 ('byte 87 is not looked at', 'f', "if b[86] or b[87] or", "if b[86] or"),
 ('only bytes 96 to 111 must be zero', 'f', "any(b[96:128])", "any(b[96:112])"),
 ('bytes 97 to 127 are not looked at', 'f', "any(b[96:128])", "b[96]"),
 ('a stray value is seen in its first byte only', 'f', "not e & 1 and any(b[88:96])", "not e & 1 and bool(b[88])"),
 ('evidence 6 and 7 are answered', 'f', "e & ~7 or (e >> 1) == 3", "e & ~7"),
 ('seven of eight bytes are compared', 'f', "b[88:96] == value(b)", "b[88:95] == value(b)[:7]"),
]
def build(where, a, b):
    ms, fs = MS, FS
    if where == 'm': assert ms.count(a) == 1, (a, ms.count(a)); ms = ms.replace(a, b)
    else: assert fs.count(a) == 1, (a, fs.count(a)); fs = fs.replace(a, b)
    f = types.ModuleType('cardrules.front'); exec(compile(fs, 'front*', 'exec'), f.__dict__)
    m = types.ModuleType('cardrules.model_'); m.__package__ = 'cardrules'; sys.modules['cardrules.model_'] = m
    exec(compile(ms.replace('from . import front', ''), 'model*', 'exec'), m.__dict__); m.front = f
    m.Refused = cardrules.Refused; return m
if __name__ == '__main__':
    text = open(sys.argv[1]).read(); V = json.load(open(sys.argv[2]))['vectors']
    import dataclasses
    for name, w, a, b in P[int(sys.argv[3])::3]:
        if name == 'the key has a line end': b = a; w = 'key'
        m = build('f' if w == 'key' else w, a, b)
        if w == 'key': m.front.KEY = m.front.KEY[:-1] + b'\n'
        if name.startswith('a refused request moves limit_next'):
            class X(m.Model):
                def _decide(s, a_, n, x, issuer, b_, answer=0, refused=False): s.ref = refused; super()._decide(a_, n, x, issuer, b_, answer, refused)
            m.Model = X
        try:
            k, tot, bad = S.judge(text, m.Model); ex = sorted({(z[0] if isinstance(z, tuple) else str(z))[:3] for z in bad})
            ne = len(bad)
        except Exception as e: ne, ex = 'stops', repr(e)[:80]
        hit = 0; viol = set()
        for v in V:
            q = v['params']; p = cardrules.Params(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], *(q.get(x) for x in ('LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS', 'STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT')))
            mm = m.Model(q['R'], p); ck = I.Checker(); recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]
            for r in recs:
                if mm.apply(r) == 'checkpoint': viol |= {x[0] for x in ck.check(mm)}
            hit += bool(diff(v, mm))
        print(f"{name:62} examples: {ne} {' '.join(ex) if isinstance(ex, list) else ex} | vectors {hit} of {len(V)} | invariants {' '.join(sorted(viol)) or 'silent'}", flush=True)
