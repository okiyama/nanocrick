"""Would the streams compared have shown another reading? Each entry changes one line of oracle.py; the changed model runs
over regenerated fuzz streams and the base worlds and must differ from the unchanged one. Pipeline not needed."""
import random, sys, types, hashlib, os
import fuzz as f
o = f.o; os.chdir(f.H); SRC = open('oracle.py').read()
M = [
 ('R1 ignored TICK leaves run_tag', "        w.run_tag = p.RUN_TAG\n        if not (p.START_NS", "        if p.START_NS <= S <= p.END_NS and S > w.last_settle_ns: w.run_tag = p.RUN_TAG\n        if not (p.START_NS"),
 ('R2 recon counts only legs of this window', "if v is not None and v.legs & Approval.REQUESTED:\n                    total", "if v is not None and v.legs & Approval.REQUESTED and B + i in numbers0:\n                    total"),
 ('R3 no code for a slot without a leg', "        for n in range(B, X):\n            code", "        for n in range(B, X):\n            if p.approval(a, n) not in self.approvals and u.log_entry(n - B) == 0: continue\n            code"),
 ('R4 declined now, posted next step', "                    v.state = Approval.DECLINED\n                v.settled_s = now_s", "                    v.state = Approval.DECLINED; self.window.setdefault(a, set()).add(n); v.settled_s = now_s; self.dirty[p.ledger(a)] = l; continue\n                v.settled_s = now_s"),
 ('R5 a cleared approval takes no response', "            self.approval_at(p.approval(a, n)).response = code if code != 0 else UNLOGGED", "            q = self.approval_at(p.approval(a, n))\n            if q.state != Approval.CLEARED: q.response = code if code != 0 else UNLOGGED"),
 ('R7 cut_day is the day after closing', "z.cut_day = cut_day", "z.cut_day = d + 1"),
 ('R8 due day from closing_day', "due_day(u.cycle_day, cut_day)", "due_day(u.cycle_day, d)"),
 ('due day more than 21 days', "u = cut_day + 21", "u = cut_day + 22"),
 ('R13 application checks first for a bad slot', "        if domain >= self.p.slot_count:\n            return 8", "        if domain >= self.p.slot_count:\n            return 8 if flags & 1 else 0"),
 ('R15 epoch 0 accepted', "seq <= self.last_epoch", "seq < self.last_epoch"),
 ('R18 open_to_buy only of open accounts', "            u.open_to_buy = u.credit_limit", "            if u.status: u.open_to_buy = u.credit_limit"),
 ('opening sets open_to_buy', "u.open_to_buy += x", "u.open_to_buy = x"),
 ('beyond log: window_next kept', "                u.window_next = max(u.window_next, n + 1)\n                self.dirty[domain] = u\n                return False", "                return False"),
 ('log of 15 entries', "LOG_ENTRIES = 16", "LOG_ENTRIES = 15"),
 ('route after open', "if issuer != p.issuer_of(a):                                        # 5.3\n                code = DECLINED_NO_ROUTE\n            elif u.status != 1:\n                code = DECLINED_NOT_OPEN", "if u.status != 1:\n                code = DECLINED_NOT_OPEN\n            elif issuer != p.issuer_of(a):\n                code = DECLINED_NO_ROUTE"),
 ('equal amount declined', "elif x > u.open_to_buy - u.holds_window", "elif x >= u.open_to_buy - u.holds_window"),
 ('hold released only to the cleared amount', "l.confirmed_holds -= v.hold", "l.confirmed_holds -= min(v.hold, k)"),
 ('over-cleared at equality', "if k > v.request_amount", "if k >= v.request_amount"),
 ('declined becomes cleared', "                elif v.state == Approval.DECLINED:\n                    v.flags = Approval.NO_APPROVAL", "                elif v.state == Approval.DECLINED:\n                    v.flags = Approval.NO_APPROVAL; v.state = Approval.CLEARED"),
 ('second presentment replaces', "        if not v.legs & Approval.CLEARED_LEG:\n", "        if True:\n"),
 ('late record leg replaces', "            if not v.legs & Approval.REQUESTED:\n                v.legs", "            if True:\n                v.legs"),
 ('payment number equal to next refused', "if m >= l.payment_next", "if m > l.payment_next"),
 ('payment lower number taken', "if m >= l.payment_next", "if m + 1 != l.payment_next"),
 ('due test against the balance of payments, equality missed', "l.cycle_payments < z.minimum_due", "l.cycle_payments <= z.minimum_due"),
 ('payments credited after the day closes', "            if p.R == 2:\n                self.credit_payments(a)\n", "PLACE"),
 ('mark cleared by a payment', "        l.payments_window = 0\n", "        l.payments_window = 0\n        l.past_due = l.past_due if k == 0 else 0\n"),
 ('mark survives the close', "                l.past_due = 0\n", ""),
 ('minimum rounds up', "b // 100", "-(-b // 100)"),
 ('minimum without the bound', "min(b, MAX_AMOUNT, max(2_500, b // 100))", "min(b, U32, max(2_500, b // 100))"),
 ('minimum of a small balance', "min(b, MAX_AMOUNT, max(2_500, b // 100))", "min(MAX_AMOUNT, max(2_500, b // 100))"),
 ('only the last closed day', "for d in range(before // DAY_NS, S // DAY_NS):", "for d in range(max(before // DAY_NS, S // DAY_NS - 1), S // DAY_NS):"),
 ('first step counts from day 0 of its own', "before = w.last_settle_ns if w.last_settle_ns != 0 else p.START_NS", "before = w.last_settle_ns or S"),
 ('END_NS is not effective', "p.START_NS <= S <= p.END_NS and", "p.START_NS <= S < p.END_NS and"),
 ('equal TICK effective', "S > w.last_settle_ns):\n", "S >= w.last_settle_ns):\n"),
 ('close past C', "l.cycles_closed < p.C", "True"),
 ('END_NS accepted on a leg', "p.OPEN_NS <= ts < p.END_NS", "p.OPEN_NS <= ts <= p.END_NS"),
 ('issuer read on every leg', "        reached.add(n)\n        if category == AUTH_RECORD:", "        reached.add(n)\n        if issuer != p.issuer_of(a): return False\n        if category == AUTH_RECORD:"),
 ('flags derived again', "            # Post\n", "            if v.state == Approval.CLEARED and v.flags == 1 and v.response == 1 and v.legs & 1: v.flags = 0\n            # Post\n"),
]
def variant(old, new):
    if new == 'PLACE':
        s = SRC.replace(old, '', 1).replace("        for a, _ in reached:\n            u, l = self.auths[a], self.ledgers[a]\n", "        for a, _ in reached:\n            if p.R == 2: self.credit_payments(a)\n            u, l = self.auths[a], self.ledgers[a]\n", 1)
    else:
        assert SRC.count(old) >= 1, old; s = SRC.replace(old, new)
    s = s.replace("        total = 0\n        for i in range(LOG_ENTRIES):", "        total = 0; numbers0 = NUM0\n        for i in range(LOG_ENTRIES):").replace('        p, u = self.p, self.auths[a]\n        B, X =', '        p, u = self.p, self.auths[a]; NUM0 = set(numbers)\n        B, X =')
    m = types.ModuleType('v'); exec(compile(s, 'v', 'exec'), m.__dict__); return m
def outcome(m, p, data):
    x = m.Model(p); t = bytearray(64*p.slot_count); h = hashlib.sha256()
    for i in range(len(data)//128):
        a, b, c = x.push(data[128*i:128*i+128])
        if a or b: h.update(a or b)
        if c: x.write_changes(t); h.update(t)
    return h.digest()
streams = []
for salt, ks in ((int(sys.argv[1]), range(int(sys.argv[2]))),):
    for k in ks:
        i = k % len(f.SHAPES)
        if f.SHAPES[i][3] > 2000: continue
        rng = random.Random(salt*1_000_003+k); p = o.read_params(f.edited(f.manifest(f.SHAPES[i], i), b'').encode())
        streams.append((f'fuzz-{salt}-{k}', p, f.stream(rng, p, rng.choice((300, 1500, 4000)))))
ref = [outcome(o, p, d) for _, p, d in streams]; left = 0
for name, old, new in M:
    m = variant(old, new); hit = 0
    for (n, p, d), want in zip(streams, ref):
        try: hit += outcome(m, p, d) != want
        except Exception: hit += 1
    left += hit == 0; print(f'{hit:4} of {len(streams)}  {name}', flush=True)
print('readings no stream tells apart:', left)
