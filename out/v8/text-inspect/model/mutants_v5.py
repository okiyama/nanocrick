#!/usr/bin/env python3
"""The mutants of the request limit in proof-design 11.2, made in this model, against the example the table names, and the planted images of 9.6.
For each: does the named example differ, which others do, which invariants speak on the named example."""
import types, sys, cardrules, cardrules.model as M
from cardrules import *
import stated_v5 as S
SRC = open(M.__file__).read()
W = "        if s.request_limit == 0: return True\n        if n < s.limit_next: return False\n        s.limit_next = n + 1\n"
C = "        if s.cycle_requests < s.request_limit: s.cycle_requests += 1; return True\n"
D = "        within = m._within(a, n) if m.R >= 5 else True             # 5.1: before the cases, on every accepted leg\n        s = m.auth(a); i = n - s.window_base\n"
dd = lambda cond: "        s = m.auth(a); i = n - s.window_base\n        within = m._within(a, n) if m.R >= 5 and (" + cond + ") else True\n"
R5 = "        if m.R >= 5: s.cycle_requests = 0\n"
SET = "        if s.request_limit == 0: s.request_limit = v\n"
ORD = "r = 4 if issuer != 1 + a % m.p.I else 3 if s.status == 0 else 5 if not within else 2 if x > s.open_to_buy - s.holds_window else 1"
LOG = "        s.decision_log |= r << 4 * i; s.window_next = max(s.window_next, n + 1)\n"
T = [("below window_base not tested", 'K14', D, dd('i >= 0')), ("beyond the log not tested", 'K11', D, dd('i < 16')),
 ("taken entry not tested", 'K10', D, dd('not (0 <= i < 16 and s.decision_log >> 4 * i & 15)')), ("not open not tested", 'K6', D, dd('s.status')),
 ("wrong issuer not tested", 'K3', D, dd('issuer == 1 + a % m.p.I')), ("declined for its amount not counted", 'K3', D, dd('x <= s.open_to_buy - s.holds_window')),
 ("limit_next stays when used up", 'K1', W + C, W.replace("        s.limit_next = n + 1\n", "") + "        if s.cycle_requests < s.request_limit: s.limit_next = n + 1; s.cycle_requests += 1; return True\n"),
 ("limit_next becomes the number", 'K1', "s.limit_next = n + 1", "s.limit_next = n"),
 ("overtaken counted, not refused", 'K8', "        if n < s.limit_next: return False\n        s.limit_next = n + 1\n", "        s.limit_next = max(s.limit_next, n + 1)\n"),
 ("overtaken within, not counted", 'K8', "if n < s.limit_next: return False", "if n < s.limit_next: return True"),
 ("overtaken uses one up", 'K7', "if n < s.limit_next: return False", "if n < s.limit_next: s.cycle_requests = min(s.request_limit, s.cycle_requests + 1); return False"),
 ("left out numbers counted", 'K9', W + C, W.replace("        s.limit_next = n + 1\n", "        gap = n + 1 - s.limit_next; s.limit_next = n + 1\n") + "        if s.cycle_requests < s.request_limit: s.cycle_requests = min(s.request_limit, s.cycle_requests + gap); return True\n"),
 ("one more approved", 'K1', "if s.cycle_requests < s.request_limit:", "if s.cycle_requests <= s.request_limit:"),
 ("close clears limit_next", 'K21', R5, R5 + "        if m.R >= 5: s.limit_next = 0\n"), ("close clears request_limit", 'K21', R5, R5 + "        if m.R >= 5: s.request_limit = 0\n"),
 ("count never set back", 'K21', R5, ""),
 ("reset every closed day", 'K18', None, None), ("reset on the first of the month", 'K22', None, None),
 ("a close resets every account", 'K25', R5, "        if m.R >= 5:\n            for z in range(m.p.A): m.auth(z).cycle_requests = 0\n"),
 ("later LIMIT_SET replaces", 'K19', SET, "        s.request_limit = v\n"), ("LIMIT_SET sets the count back", 'K19', SET, SET + "        s.cycle_requests = 0\n"),
 ("LIMIT_SET needs an open account", 'K6', SET, "        if s.request_limit == 0 and s.status: s.request_limit = v\n"),
 ("second LIMIT_SET dead", 'K19', "        if not ok: return dead(11, False)\n", "        if not ok or cat == 6 and m.auth(domain - 1).request_limit: return dead(11, False)\n"),
 ("starts with the window's requests", 'K5', SET, "        if s.request_limit == 0: s.request_limit = v; s.cycle_requests = min(v, s.window_next - s.window_base)\n"),
 ("starts from window_next", 'K14', SET, "        if s.request_limit == 0: s.request_limit = v; s.limit_next = s.window_next\n"),
 ("limit before route", 'K4', ORD, "r = 5 if not within else 4 if issuer != 1 + a % m.p.I else 3 if s.status == 0 else 2 if x > s.open_to_buy - s.holds_window else 1"),
 ("limit before open", 'K6', ORD, "r = 4 if issuer != 1 + a % m.p.I else 5 if not within else 3 if s.status == 0 else 2 if x > s.open_to_buy - s.holds_window else 1"),
 ("funds before limit", 'K4', ORD, "r = 4 if issuer != 1 + a % m.p.I else 3 if s.status == 0 else 2 if x > s.open_to_buy - s.holds_window else 5 if not within else 1"),
 ("refused leaves no entry", 'K1', LOG, "        s.decision_log |= (r if r != 5 else 0) << 4 * i; s.window_next = max(s.window_next, n + 1)\n"),
 ("refused does not raise window_next", 'K1', LOG, "        s.decision_log |= r << 4 * i; s.window_next = max(s.window_next, n + 1) if r != 5 else s.window_next\n"),
 ("refused gets the code of the funds", 'K1', ORD, ORD.replace('else 5 if', 'else 2 if')),
 ("65,536 accepted, stored as 0", 'K28', "(65535 if cat == 6", "(65536 if cat == 6"), ("0 accepted", 'K28', "1 <= prim <=", "(cat != 6) <= prim <="),
 ("payload not looked at", 'K28', "elif cat == 6: ok = not any(pl) ", "elif cat == 6: ok = True "), ("kind 6 known at version 4", 'K29', "if m.R < 5 else (1, 2, 3, 4, 5, 6)", "if m.R < 4 else (1, 2, 3, 4, 5, 6)")]
def plant(old, new):
    s = SRC
    if old: assert s.count(old) == 1, (old, s.count(old)); s = s.replace(old, new)
    mod = types.ModuleType('cardrules.model'); mod.__package__ = 'cardrules'; mod.__file__ = M.__file__; exec(compile(s, 'planted', 'exec'), mod.__dict__); return mod
def with_reset(mod, first):
    """The two resets that hang on the day and not on the account's close: AUTH.cycle_requests after a TICK that closes a day."""
    base = mod.Model
    class P(base):
        def tick(m, ts):
            w = m.world.last_settle_ns; keep = [m.auth(a).cycle_requests for a in range(m.p.A)]; super().tick(ts); t = m.world.last_settle_ns
            days = P.days(w, t, m.p); 
            for a in range(m.p.A): m.auth(a).cycle_requests = 0 if m.R >= 5 and (any(dom(d) == 1 for d in days) if first else days) else keep[a]
        @staticmethod
        def days(w, t, p):
            return range((w or p.START_DAY * DAY_NS) // DAY_NS, t // DAY_NS)
    mod.Model = P; return mod
DAY_NS = 86_400_000_000_000
def one(k):
    what, want, old, new = T[k]; mod = plant(old, new) if old else with_reset(plant(R5, ''), what.endswith('month'))
    ex = S.parse(open(S.FILE).read()); S.Model = mod.Model; S.resume = mod.resume; hit = []; found = {}
    for n in (x for x in ex if x[0] == 'K'):
        try: tr = S.play(ex[n]); bad = S.check(ex[n], tr)[1]; found[n] = sorted({v if isinstance(v, str) else v[0] for v in tr.bad})
        except Exception as e: bad = [1]; found[n] = ['stopped: ' + repr(e)[:60]]
        if bad: hit.append(n)
    return what, want, hit, found
if __name__ == '__main__':
    from multiprocessing import Pool
    miss = 0
    with Pool(6) as pool:
        for what, want, hit, found in pool.imap(one, range(len(T))):
            ok = want in hit; miss += not ok; said = sorted({v for n in hit for v in found[n]})
            print(f"{'ok ' if ok else 'NOT'} {what:38} named {want:4} there: {','.join(found[want]) or 'silent':14} on all it changes: {','.join(said) or 'silent':22} examples: {' '.join(hit)}", flush=True)
    print(len(T), 'mutants,', miss, 'not caught by the named example')
