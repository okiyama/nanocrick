"""My plants in the author's model A, in the examples and in the prose, against the author's own checks.  plants.py models|texts   (run in my copy only)"""
import sys, os, re, types
sys.dont_write_bytecode = True
ROOT = '/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.N1A5/auth'
HERE = ROOT + '/gym/card-year/third-model/credit-balance'; sys.path.insert(0, HERE)
import credit_check as check, credit_a, credit_streams, credit_examples as ex
SRC = open(HERE + '/credit_a.py').read()
M = [
 ('the day received is that of the TICK itself', 'today = (S - 1) // DAY_NS', 'today = S // DAY_NS'),
 ('take-backs before refunds', "            for r in self.refunds(a):\n                if r.legs & 1 and r.state == 0:\n                    self.credit(a, r, led, today, first)\n            for r in self.refunds(a):\n                if r.legs & 2 and r.state != 2:\n                    self.take_back(a, r, led, today)\n", "            for r in self.refunds(a):\n                if r.legs & 2 and r.state != 2:\n                    self.take_back(a, r, led, today)\n            for r in self.refunds(a):\n                if r.legs & 1 and r.state == 0:\n                    self.credit(a, r, led, today, first)\n"),
 ('the payout before the due test', "            for a in range(self.A):\n                self.due_test(a, d)\n            for a in range(self.A):\n                self.asked_payout(a, d)\n", "            for a in range(self.A):\n                self.asked_payout(a, d)\n            for a in range(self.A):\n                self.due_test(a, d)\n"),
 ('the request of an account that is not open never ends', 'if q.state != 1 or d <', 'if q.state != 1 or self.auth(a).status != 1 or d <'),
 ('HELD_BACK on a payout nobody asked for', 'self.pay(a, 1 + self.asked + c // self.K, d, -b)', 'self.pay(a, 1 + self.asked + c // self.K, d, -b, 1 if led.confirmed_holds else 0)'),
 ('a payout stands in the cycle after', 'q.cycle, q.day, q.amount = 1, marks, led.cycles_closed,', 'q.cycle, q.day, q.amount = 1, marks, min(self.C, led.cycles_closed + (y > self.asked)),'),
 ('taken_back_cycle capped at the last statement', 'r.taken_back_day = 2, led.cycles_closed, day', 'r.taken_back_day = 2, min(led.cycles_closed, self.C - 1), day'),
 ('a repeated request renews its second', "        if cat == 14:\n            if s.legs & 1:\n                return 'ignored'\n", "        if cat == 14:\n            if s.legs & 1:\n                s.request_s = self.sec(u(rec, 8, 8))\n                return 'ignored'\n"),
 ('a refund that comes after its take-back clears it', '            s.legs |= 1\n            s.approval_slot', '            s.legs = 1\n            s.approval_slot'),
 ('PAYOUT_CYCLES 255 is refused', 'PAYOUT_CYCLES <= 255', 'PAYOUT_CYCLES < 255'),
 ('PAYOUT_DAYS 6 is refused', 'PAYOUT_DAYS <= 6', 'PAYOUT_DAYS < 6'),
 ('a take-back for a slot outside the refunds gets reason 8', "        if not self.fits(rec, cat):\n", "        if cat == 15 and not self.Q0 <= u(rec, 16, 4) < self.Y0:\n            return self.dead(rec, 8, 0)\n        if not self.fits(rec, cat):\n"),
 ('the oldest day counts for the mark', 'if r.state == 1:\n                r.marks |= PAID_SINCE', 'if r.state == 1 and not r.marks & TAKE_BACK_REFUSED:\n                r.marks |= PAID_SINCE'),
 ('the room is what the last step wrote', 'return self.auth(a).credit_limit - self.ledger(a).posted_balance - self.ledger(a).confirmed_holds', 'return self.auth(a).credit_limit - self.ledger(a).posted_balance - self.ledger(a).confirmed_holds if self.ledger(a).confirmed_holds < 10**7 else 0'),
 ('a second take-back overwrites the reason of a refused one only', 's.reason, s.take_back_s', 's.reason, s.take_back_s'),
 ('the aged payout looks at an account that is closing its last cycle too late', 'self.K - 1 <= c < self.C', 'self.K - 1 <= c < self.C - 1'),
 ('a take-back is refused on an account in credit afterwards', 'and self.room(a) - x >= 0', 'and self.room(a) - x >= 0 and led.posted_balance + x > -10**9'),
 ('a payout above the limit of one record is cut', 'x = min(credit, self.room(a))', 'x = min(credit, self.room(a), 10**11)'),
]
def models():
    for what, a, b in M:
        if a == b: continue
        assert SRC.count(a) == 1, (what, SRC.count(a))
        mod = types.ModuleType('planted_a'); mod.__file__ = credit_a.__file__; exec(compile(SRC.replace(a, b), 'planted_a', 'exec'), mod.__dict__)
        make = lambda d: mod.Model(**d); hit = None
        for s in ex.sections():
            try: n, err = ex.example(s, make)
            except Exception as e: err = [type(e).__name__]
            if err: hit = s.split(':')[0]; break
        st = None
        if not hit:
            for seed in range(4, 40):
                d, recs = credit_streams.make(seed)
                if d['R'] == 14 and check.life.differ(make(d), check.new_b(d), recs) is not None: st = seed; break
        print(('examples: ' + hit) if hit else f'examples silent; streams: {st}', '|', what, flush=True)
R = 'rules/'; T = [
 (R+'credit-balance-design.md', '46 × 5,100,000 − 5,000,000 = 229,600,000', '46 × 5,100,000 − 5,000,000 = 239,600,000'),
 (R+'credit-balance-design.md', '5,217,400,000', '5,271,400,000'),
 (R+'credit-balance-design.md', '| 48 |', '| 47 |'),
 (R+'credit-balance-design.md', 'bit 4 `PAID_SINCE`', 'bit 5 `PAID_SINCE`'),
 (R+'credit-balance-design.md', '5 calendar days after the day received; a run parameter', '7 calendar days after the day received; a run parameter'),
 (R+'credit-balance-design.md', '2,400,000 cent-days and 1,578 cents', '2,400,000 cent-days and 1,758 cents'),
 (R+'credit-balance-design.md', 'condition 5 of §7.2 (CB22)', 'condition 5 of §7.2 (CB21)'),
 (R+'credit-balance-specs.md', 'lies outside `0 ..= 6`', 'lies outside `0 ..= 7`'),
 (R+'credit-balance-specs.md', '(`u32` at byte 52) plus 1;', '(`u32` at byte 52) plus 2;'),
 (R+'credit-balance-specs.md', '`REFUND.taken_back_day` (`u32` at byte 60).', '`REFUND.taken_back_day` (`u32` at byte 56).'),
 ('decisions/credit-balance.md', 'the merchant is out 30,000', 'the merchant is out 20,000'),
 ('decisions/credit-balance.md', '**Five calendar days**', '**Six calendar days**'),
 ('proof/proof-design.md', '**71 credit streams**', '**70 credit streams**'),
 ('proof/proof-design.md', '| A refusal is final | CB20 |', '| A refusal is final | CB1 |'),
 ('proof/proof-specs.md', 'slot 17 holds there `legs` 1, `state` 1 and `marks` 24', 'slot 17 holds there `legs` 1, `state` 1 and `marks` 16'),
 ('world/world-specs.md', 'draws shall be 0, 16 and 65,535', 'draws shall be 0, 15 and 65,535'),
 (R+'credit-balance-examples.md', 'Two purchases', 'Three purchases'),
]
def texts():
    L = ROOT + '/docs/intent/gym/card-year/'
    import credit_prose as cp
    base = {}
    def found():
        r = lambda p: open(L + p, encoding='utf-8').read()
        d, e, dec, pr = r(R+'credit-balance-design.md'), r(R+'credit-balance-examples.md'), r('decisions/credit-balance.md'), r('proof/proof-design.md'); p14 = pr[pr.index('## 19. Rules Version 14'):]
        secs = ['## ' + s for s in re.split(r'^## ', e, flags=re.M)[1:]]
        return dict(equations=[x for t in (e, d, dec) for x in cp.equations(t)], loose=[cp.loose(s) for s in secs if re.match(r'## C[BX]\d', s) and cp.loose(s)], wrong=cp.wrong_programs(d, True), mutants=cp.mutants(p14), images=cp.images(p14), names=cp.names(d, e, dec, r(R+'credit-balance-specs.md'), p14))
    b0 = found(); print('base', b0, flush=True)
    for f, a, b in T:
        s = open(L + f, encoding='utf-8').read()
        if s.count(a) < 1: print('NOT THERE', f, a); continue
        open(L + f, 'w', encoding='utf-8').write(s.replace(a, b, 1))
        try: now = found(); hit = [k for k in now if now[k] != b0[k]]
        except Exception as e: hit = [type(e).__name__]
        open(L + f, 'w', encoding='utf-8').write(s)
        print(hit or 'NOT NOTICED', '|', f, '|', a[:60], '->', b[:60], flush=True)
if __name__ == '__main__': globals()[sys.argv[1]]()
