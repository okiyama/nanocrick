#!/usr/bin/env python3
"""My own errors, planted one at a time in a scratch copy of the author's tree, and which of the author's checks notices.
plants_v6.py TREE   (TREE holds docs/ and gym/ of the branch; it is copied for every plant)"""
import sys, os, shutil, subprocess, tempfile
from multiprocessing.pool import ThreadPool
T = sys.argv[1]; G = 'gym/card-year/third-model/stand-in/'; D = 'docs/intent/gym/card-year/'; A = G + 'standin_a.py'; B = G + 'standin_b.py'
EX = D + 'rules/stand-in-examples.md'; DE = D + 'rules/stand-in-design.md'; SP = D + 'rules/stand-in-specs.md'; WD = D + 'world/world-design.md'; WS = D + 'world/world-specs.md'; PD = D + 'proof/proof-design.md'; PS = D + 'proof/proof-specs.md'
RUN = 'examples', 'vectors', 'compare 80', 'lines', 'facts'
P = [  # name, file, old, new
 ('model A: the reset also clears cycle_requests', A, "                self.auth(a).standin_count = 0\n", "                self.auth(a).standin_count = 0\n                if self.R >= 6: self.auth(a).cycle_requests = 0\n"),
 ('model A: the reset stops at account 0', A, "for a in range(self.A):\n                self.auth(a).standin_sum", "for a in range(1):\n                self.auth(a).standin_sum"),
 ('model A: the hold of an advised approval is not added to confirmed_holds', A, "                led.confirmed_holds += s.request_amount\n", ""),
 ('model A: the hold is the clearing amount when one is there', A, "s.request_amount, now\n", "s.clearing_amount or s.request_amount, now\n"),
 ('model A: the network answers 7 for an unrouted late request', A, "        if not routed:\n            code = 4", "        if not routed:\n            code = 7 if late else 4"),
 ('model A: egress of the network carries answer_ms 0', A, "            out[22] = 2\n", "            out[22] = 2\n            if code == 6: out[80:84] = bytes(4)\n"),
 ('model A: network_next takes the last number, not the highest', A, "s.network_next = max(s.network_next, n + 1)", "s.network_next = n + 1"),
 ('model A: the number may reach 256 as a parameter', A, "STANDIN_DAY_COUNT, 255)", "STANDIN_DAY_COUNT, 256)"),
 ('model A: the timer may be 4,294,967,295', A, "STANDIN_TIMER_MS, NEVER - 1)", "STANDIN_TIMER_MS, NEVER)"),
 ('model A: a decline beyond the log still counts the sum', A, "        if i >= 16:\n            return 'unlogged'", "        if i >= 16:\n            s.standin_sum += code == 7\n            return 'unlogged'"),
 ('model A: a clearing of an unadvised approval is not posted by a step that closes a day', A, "            return self.post(s, led, now)                   # PENDING", "            return self.post(s, led, now) if not closes else None   # PENDING"),
 ('model A: an advice makes the approval slot remember its amount as the clearing amount', A, "        s.legs |= ADVISED\n", "        s.legs |= ADVISED\n        s.clearing_amount = s.clearing_amount or u(r, 24, 8)\n"),
 ('model A: an advised approval that expires has no term but the next step', A, "s.state, s.hold, s.settled_s = OPEN, s.request_amount, now", "s.state, s.hold, s.settled_s = OPEN, s.request_amount, s.request_s"),
 ('model B: the reset looks at days_closed only when it is above 1', B, "self.g(0, 20, 4) > closed:", "self.g(0, 20, 4) > max(closed, 1):"),
 ('model B: the reset leaves the last account', B, "for a in range(self.p.a):", "for a in range(self.p.a - 1 or 1):"),
 ('model B: the dead letter of an advice at version 5 is accepted when it repeats', B, "self.advice = self.R >= 6 and cat == 7", "self.advice = self.R >= 5 and cat == 7 and rec[24:26] == b'\\1\\0'"),
 ('both models: a late request that the network declines may be asked again of the issuer (code 5 for 7 when the request limit is used up)', A, "            code = self.network_answers(s, n, x)", "            code = self.network_answers(s, n, x)\n            code = 5 if code == 7 and not within else code"),
 ('example S07: the amount of a request in the stream', EX, None, 'amount'),
 ('example: an outcome "emitted" becomes "dropped"', EX, None, 'emitted'),
 ('example: a whole row of state is gone', EX, None, 'row'),
 ('example: a sentence of prose says the opposite', EX, None, 'prose'),
 ('design 5.1: "above STANDIN_MAX_AMOUNT" becomes "at or above"', DE, "`x > STANDIN_MAX_AMOUNT`", "`x >= STANDIN_MAX_AMOUNT`"),
 ('design 2: a limit of 0 means no limit', DE, "A limit of 0 means that the network never approves", "A limit of 0 means that the network always approves"),
 ('design 4: standin_count at byte 37', DE, "| 38 | u8 |", "| 37 | u8 |") ,
 ('design 14: day 4 of the printed bounds is 100 dollars', DE, "6 approvals and 200 dollars by day 4", "6 approvals and 100 dollars by day 4"),
 ('specs STANDIN-001: the timer up to 4,294,967,295', SP, "4,294,967,294", "4,294,967,295"),
 ('specs: code 7 becomes 8 in one line', SP, "`STANDIN_DECLINED`", "`DECLINED_LIMIT`"),
 ('specs: "6 or higher" becomes "6" in one line', SP, "is 6 or higher", "is 6"),
 ('world design: standin has 5,349 records', WD, "There are 4,349 records", "There are 5,349 records"),
 ('world design: the default of outage_permille is 200', WD, "| `outage_permille` | 100 |", "| `outage_permille` | 200 |"),
 ('world design: the set standin has 17 accounts', WD, "`accounts = 16`, `end_date = 2028-03-15`", "`accounts = 17`, `end_date = 2028-03-15`"),
 ('world design: the sample manifest says standin_day_sum = 40000', WD, "\nstandin_day_sum = 50000\n", "\nstandin_day_sum = 40000\n"),
 ('world design: concern ANSWER has number 17', WD, "| `ANSWER` | 15 |", "| `ANSWER` | 17 |"),
 ('world design: the floor table cites one line too low', WD, "(`NC-GYM-CARD-WORLD-491`) | for the amount", "(`NC-GYM-CARD-WORLD-490`) | for the amount"),
 ('world specs: WORLD-478 draws below(outage_max_s) first', WS, "`chance(outage_permille)`, `below(86,400,000)` and `below(outage_max_s)`", "`chance(outage_permille)`, `below(outage_max_s)` and `below(86,400,000)`"),
 ('proof design: standin-noon has the kill plan of 30 kills', PD, "`standin-noon`: 3 seeds with 25 kills each", "`standin-noon`: 3 seeds with 30 kills each"),
 ('proof specs: VS3 is evaluated at START_NS too', PS, "stands at 00:00 UTC and not at `START_NS`", "stands at 00:00 UTC, also at `START_NS`"),
 ('new: WORLD-536 gives a clearing the bytes 0..20', WS, "the payload bytes `0..16` of the authorization request it clears, and zero in its payload bytes `16..64`", "the payload bytes `0..20` of the authorization request it clears, and zero in its payload bytes `20..64`"),
 ('new: WORLD-059 says version 6 as well', WS, "Where the rules version is 1, 2, 3, 4 or 5, `world::generate` shall give a `CLEARING`", "Where the rules version is 1, 2, 3, 4, 5 or 6, `world::generate` shall give a `CLEARING`"),
 ('new: PROOF-1376 allows the flag on response 7', PS, "when an approval whose `response` is not 6 has a flag set, or one whose `response` is 6", "when an approval whose `response` is not 7 has a flag set, or one whose `response` is 7"),
 ('new: PROOF-1376 allows OVER_CLEARED', PS, "has another flag set than `NO_APPROVAL`", "has another flag set than `OVER_CLEARED`"),
 ('new: PROOF-186 without its bound', PS, "or, where the rules version of the manifest is 1, 2, 3, 4 or 5, when an approval", "or when an approval"),
 ('new: PROOF-1356 wants 68 cases', PS, "other than 69 stand-in cases", "other than 68 stand-in cases"),
 ('new: P6 over the partition 3', PS, "in the partition `4` at batch size 1", "in the partition `3` at batch size 1"),
 ('new: proof 9.8, the planted amount is allowed', PD, "| 2,285 | 15,001 |", "| 2,285 | 15,000 |"),
]
def edit(s, old, new):
    if old is not None: assert old in s, old; return s.replace(old, new, 1)
    if new == 'amount': i = s.index('### S07.'); j = s.index('request: account 0', i) if 'request: account 0' in s[i:i + 4000] else s.index('AUTH_DECIDE', i); k = s.index('20,00', j); return s[:k + 5] + str((int(s[k + 5]) + 5) % 10) + s[k + 6:]
    i = s.index('### S20.')
    if new == 'emitted': k = s.index('emitted', i); return s[:k] + 'dropped' + s[k + 7:]
    if new == 'row': k = s.index('\n| **', i); return s[:k] + s[s.index('\n', k + 1):]
    k = s.index('\n\n', i) + 2; return s[:k] + 'Nobody declines it. ' + s[k:]
def one(p):
    name, f, old, new = p; t = tempfile.mkdtemp(prefix='plant.', dir=os.path.dirname(T.rstrip('/'))); 
    try:
        for x in ('docs/intent/gym/card-year', 'gym/card-year/third-model'): shutil.copytree(os.path.join(T, x), os.path.join(t, x))
        q = os.path.join(t, f); s = open(q).read(); n = edit(s, old, new); assert n != s; open(q, 'w').write(n); hit = []
        for r in RUN:
            if f.endswith('.md') and r.startswith(('vectors', 'compare')): continue
            if f.endswith('.py') and r == 'lines': continue
            z = subprocess.run([sys.executable, 'standin_docs.py' if r in ('lines', 'facts') else 'standin_check.py', *r.split()], cwd=os.path.join(t, G), capture_output=True, text=True, env={**os.environ, 'PYTHONDONTWRITEBYTECODE': '1'})
            if z.returncode: hit.append(r)
        return name, hit
    except Exception as e: return name, ['NOT PLANTED ' + repr(e)[:150]]
    finally: shutil.rmtree(t)
if __name__ == '__main__':
    n = 0
    with ThreadPool(5) as pool:
        for name, hit in pool.imap(one, [x for x in P if len(sys.argv) < 3 or sys.argv[2] in x[0]]): n += not hit; print(f"{'noticed by ' + ', '.join(hit) if hit else 'NOTHING':52} {name}", flush=True)
    print(len(P), 'planted,', n, 'noticed by nothing')
