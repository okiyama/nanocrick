#!/usr/bin/env python3
"""power.py RUN_DIR...: which other readings of the rules would these streams have shown?

Each entry replaces one text in oracle.py. A variant is SEEN when some stream gives another egress, other dead
letters or another table at some barrier. NOT SEEN means that equality with the pipeline says nothing about it.
"""
import hashlib, os, sys, types
import oracle
SRC = open(oracle.__file__).read()
V = [
 ('confirm ignores a missing AUTH_RECORD', "state == PENDING and legs & LEG_RECORD and", "state == PENDING and"),
 ('UNLOGGED not written for gaps', "wr(t, h, APPROVAL['response'], code or UNLOGGED)", "wr(t, h, APPROVAL['response'], code or (UNLOGGED if n - base >= 16 else 0))"),
 ('beyond the log: window_next untouched', "        if i >= LOG_ENTRIES:\n            wr(t, s, AUTH['window_next'], nxt)", "        if i >= LOG_ENTRIES:"),
 ('beyond the log: nothing overwritten, 15 entries', "LOG_ENTRIES = 16", "LOG_ENTRIES = 15"),
 ('holds_window ignored by the decision', "rd(t, s, AUTH['open_to_buy']) - held", "rd(t, s, AUTH['open_to_buy'])"),
 ('amount equal to what is left declined', "elif x > rd(", "elif x >= rd("),
 ('not open tested before route', "if rd(rec, 0, P_LEG['issuer']) != 1 + a % self.I:", "if rd(t, s, AUTH['status']) != 1:\n            code = NOT_OPEN\n        elif rd(rec, 0, P_LEG['issuer']) != 1 + a % self.I:"),
 ('opening sets open_to_buy', "add(t, s, AUTH['open_to_buy'], limit)", "wr(t, s, AUTH['open_to_buy'], limit)"),
 ('second opening counts', "if rd(t, s, AUTH['status']) == 0:", "if True:"),
 ('opening resets nothing but is checked by amount only', "1 <= rd(rec, 0, P_OPEN['cycle_day']) <= 28", "1 <= rd(rec, 0, P_OPEN['cycle_day']) <= 31"),
 ('second leg overwrites', "if not legs & bit:", "if True:"),
 ('recon over entries below window_next only by decide amount', "if total != held:", "if total > held:"),
 ('recon counts legs not received', "if rd(t, h, APPROVAL['legs']) & LEG_RECORD:", "if True:"),
 ('recon counted per request', "add(t, 0, WORLD['recon_breaks'], 1)", "add(t, 0, WORLD['recon_breaks'], max(1, bin(log).count('1') // 9 + 1))"),
 ('clearing below approval releases its amount only', "-rd(t, s, APPROVAL['hold'])", "-min(k, rd(t, s, APPROVAL['hold']))"),
 ('OVER_CLEARED at equality', "OVER_CLEARED if k > rd(", "OVER_CLEARED if k >= rd("),
 ('declined and cleared becomes CLEARED', "DECLINED if state == DECLINED else CLEARED", "CLEARED"),
 ('post before confirm (state seen by the post rule)', "                if state == OPEN:\n                    flags", "                if state == OPEN and not applied:\n                    flags"),
 ('settled_s also when only response changes', "            if applied:\n", "            if applied or response:\n"),
 ('settled_s not at the post', "                applied = True\n            if applied:", "            if applied:"),
 ('late record after CLEARED confirms', "if state == PENDING and legs", "if state in (PENDING, CLEARED) and legs"),
 ('ignored TICK leaves run_tag', "        wr(t, 0, WORLD['run_tag'], self.run_tag)\n        last = rd(t, 0, WORLD['last_settle_ns'])\n        if not (self.start_ns <= S <= self.end_ns and S > last):\n", "        last = rd(t, 0, WORLD['last_settle_ns'])\n        if self.start_ns <= S <= self.end_ns and S > last: wr(t, 0, WORLD['run_tag'], self.run_tag)\n        if not (self.start_ns <= S <= self.end_ns and S > last):\n"),
 ('TICK at END_NS ignored', "self.start_ns <= S <= self.end_ns", "self.start_ns <= S < self.end_ns"),
 ('TICK equal to the last one effective', "and S > last)", "and S >= last)"),
 ('TICK before START_NS effective', "self.start_ns <= S <= self.end_ns and", "S <= self.end_ns and"),
 ('first step closes days from the range start wrongly', "(last or self.start_ns) // DAY_NS, S // DAY_NS", "(last or S) // DAY_NS, S // DAY_NS"),
 ('cut_day is the day after closing', "self.pass_cycle_closes(d, end)", "self.pass_cycle_closes(d, d + 1)"),
 ('due day from closing day', "due_day(cut_day, dom)", "due_day(d, dom)"),
 ('due day 21 days counted exclusively', "d = cut_day + 21", "d = cut_day + 22"),
 ('cycle day 5 in the other branch', "if cycle_day <= 5", "if cycle_day < 5"),
 ('close of accounts that are not open', "!= dom or rd(t, s, AUTH['status']) != 1:", "!= dom:"),
 ('days closed counts one per step', "add(t, 0, WORLD['days_closed'], end - first)", "add(t, 0, WORLD['days_closed'], min(1, end - first))"),
 ('open_to_buy before the closes only for open accounts', "        for a in accounts:\n            s, book = self.auth(a), self.ledger(a)\n", "        for a in accounts:\n            s, book = self.auth(a), self.ledger(a)\n            if not rd(t, s, AUTH['status']): continue\n"),
 ('payments credited after the closes', "        if self.R == 2:\n            self.pass_payments(accounts)\n", "", "        self.pass_open_to_buy(accounts)\n        wr(", "        if self.R == 2: self.pass_payments(accounts)\n        self.pass_open_to_buy(accounts)\n        wr("),
 ('due test after the close', "            if self.R == 2:\n                self.pass_due_tests(d)\n            self.pass_cycle_closes(d, end)", "            self.pass_cycle_closes(d, end)\n            if self.R == 2:\n                self.pass_due_tests(d)"),
 ('due test only on the last closed day', "            if self.R == 2:\n                self.pass_due_tests(d)", "            if self.R == 2 and d == end - 1:\n                self.pass_due_tests(d)"),
 ('due test missed at equality', "LEDGER['cycle_payments']) < rd(", "LEDGER['cycle_payments']) <= rd("),
 ('due test compares 32 bits', "and rd(t, book, LEDGER['cycle_payments']) <", "and rd(t, book, LEDGER['cycle_payments']) % 2**32 <"),
 ('later payment clears the mark', "            wr(t, book, LEDGER['payments_window'], 0)\n", "            wr(t, book, LEDGER['payments_window'], 0)\n            if k: wr(t, book, LEDGER['past_due'], 0)\n"),
 ('mark not reset at the close', "after |= {'cycle_payments': 0, 'past_due': 0}", "after |= {'cycle_payments': 0}"),
 ('minimum not capped', "min(b, MAX_AMOUNT, max(MINIMUM_FLOOR, b // 100))", "min(b, max(MINIMUM_FLOOR, b // 100))"),
 ('minimum rounded up', "b // 100))", "(b + 99) // 100))"),
 ('minimum floor alone', "max(MINIMUM_FLOOR, b // 100)", "MINIMUM_FLOOR"),
 ('payment number equal to the last taken counts', "if m >= rd(t, s, LEDGER['payment_next']):", "if m + 1 >= rd(t, s, LEDGER['payment_next']):"),
 ('payment number must be the next', "if m >= rd(t, s, LEDGER['payment_next']):", "if m == rd(t, s, LEDGER['payment_next']):"),
 ('payment number 65,535 accepted', "<= 65_534 and", "<= 65_535 and"),
 ('payment address compared modulo 2^32', "rd(rec, 0, P_PAY['account_slot']) + self.A == slot", "(rd(rec, 0, P_PAY['account_slot']) + self.A) % 2**32 == slot"),
 ('window sum in 32 bits', "payments_window=(32, U48)", "payments_window=(32, U32)"),
 ('data stamped END_NS accepted', "<= rd(rec, 0, RECORD['timestamp_ns']) < self.end_ns", "<= rd(rec, 0, RECORD['timestamp_ns']) <= self.end_ns"),
 ('data stamped before the range rejected', "if not self.open_ns <= rd(", "if not self.start_ns <= rd("),
 ('MAX_AMOUNT itself rejected', "if not 1 <= rd(rec, 0, RECORD['primary_value']) <= MAX_AMOUNT:", "if not 1 <= rd(rec, 0, RECORD['primary_value']) < MAX_AMOUNT:"),
 ('reserved before status', "        if status == ALERT:\n            return 3\n", "        if flags & 0xFE or any(rec[45:64]):\n            return 5\n        if status == ALERT:\n            return 3\n"),
 ('slot range before layout', "        layout_id = rec[23]\n", "        if rd(rec, 0, RECORD['domain_id']) >= self.slot_count:\n            return 8\n        layout_id = rec[23]\n"),
 ('missing CRC flag rejected by the host', "        if not rec[44] & 1:\n            return False\n", "        if not rec[44] & 1:\n            return True\n"),
 ('rejected CHECKPOINT moves the epoch', "                return 9\n", "                self.last_epoch = rd(rec, 0, RECORD['sequence_id']); return 9\n"),
 ('CHECKPOINT must be the next epoch', "<= self.last_epoch:\n                return 9", "!= self.last_epoch + 1:\n                return 9"),
 ('records after END_OF_STREAM applied', "            self.ended = True\n", "            pass\n"),
 ('late decision (n below window_base) decided', "        if i < 0:\n            return False\n", "        if i < 0:\n            i = 0\n"),
 ('window_base + 16 in 16 bits', "        i = n - rd(t, s, AUTH['window_base'])\n", "        i = n - rd(t, s, AUTH['window_base'])\n        if rd(t, s, AUTH['window_base']) + 16 > 65535 and i >= 0: i += 16\n"),
 ('purchases of a jump on every statement', "after = {'cycle_purchases': 0, 'cycle_purchase_count': 0,", "after = {'cycle_purchases': 0,"),
]

def outcome(mod, params, data):
    m = mod.Model(**params); h = []; sinks = hashlib.sha256()
    for i in range(len(data) // 128):
        e, d, epoch = m.push(data[i * 128:i * 128 + 128])
        if e: sinks.update(b'e' + e)
        if d: sinks.update(b'd' + d)
        if epoch: h.append(hashlib.sha256(m.table).digest())
        if m.ended: break
    return h, sinks.digest()

streams = []
for d in sys.argv[1:]:
    params, data = oracle.read_manifest(d)[0], open(os.path.join(d, 'ingress.bin'), 'rb').read()
    streams.append((os.path.basename(d), params, data, outcome(oracle, params, data)))
unseen = 0
for name, *subs in V:
    text = SRC
    for old, new in zip(subs[::2], subs[1::2]):
        assert text.count(old) == 1, (name, text.count(old), old)
        text = text.replace(old, new)
    mod = types.ModuleType('variant'); mod.__file__ = oracle.__file__
    exec(compile(text, name, 'exec'), mod.__dict__)
    by = []
    for sname, params, data, want in streams:
        try: got = outcome(mod, params, data)
        except Exception as why: got = f'stops: {type(why).__name__}'
        if got != want: by.append(sname)
    unseen += not by
    print(f'{"seen by " + str(len(by)):<12} {name:<58} {", ".join(by[:5]) if by else "NOT SEEN"}', flush=True)
print(len(V), 'variants,', unseen, 'not seen')
