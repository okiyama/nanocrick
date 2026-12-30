"""Own misreadings, planted in the author's model A, against the 62 examples, the author's streams and invariants."""
import collections, os, sys
R=os.environ['REF']; sys.path.insert(0,R)
import refunds_check as ck, refunds_judge as judge, refunds_a, refunds_examples as ex, refunds_streams as st
CR="                    self.credit(a, r, led, (S - 1) // DAY_NS, first)\n"
LOOP="            for k in range(self.F):\n                r = self.slots.get(self.Q0 + a * self.F + k)\n                if r is not None and r.legs & 1 and r.state == 0:\n"+CR
OTB="            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds\n"
NEW="            r.new_part = max(0, min(in_cycle - T_new, r.refund_amount - max(0, earlier - (T - T_new))))\n"
END="        r.state, r.credited_cycle, r.credited_day = 1, c, day\n"
ASK="        ask = self.required(a, v - 1)\n"
RQ="        return min(z.minimum_due, max(0, z.new_balance - old))\n"
W=[
("timestamp END_NS itself accepted",("< self.END_NS or","<= self.END_NS or")),
("timestamp up to START accepted only (lower bound START_NS)",("not self.OPEN_NS <= u(r, 8, 8)","not self.START_NS <= u(r, 8, 8)")),
("no lower bound of the timestamp",("not self.OPEN_NS <= u(r, 8, 8) < self.END_NS","not u(r, 8, 8) < self.END_NS")),
("secondary_value not read",("any(r[32:40]) or ","")),
("bit 0 of byte 44 not read",("not r[44] & 1 or ","")),
("amount 100,000,000 accepted",("<= 99_999_999","<= 100_000_000")),
("amount 99,999,999 refused",("<= 99_999_999","<= 99_999_998")),
("amount 0 accepted",("not 1 <= int","not 0 <= int")),
("first REFUND slot may be named as the purchase",("app < self.Q0 and","app <= self.Q0 and")),
("the last place is never credited",("            for k in range(self.F):\n","            for k in range(self.F - 1):\n")),
("a gap in the numbers ends the crediting",(LOOP,LOOP.replace("                if r is not None and","                if r is None or not r.legs & 1:\n                    break\n                if"))),
("one refund a step",(CR,CR+"                    break\n")),
("refunds credited after the closed days",(LOOP,""),("            s, led = self.auth(a), self.ledger(a)\n"+OTB,"            s, led = self.auth(a), self.ledger(a)\n"+LOOP+OTB)),
("AFTER_TEST on the due day too",(".due_day < open_day",".due_day <= open_day")),
("AFTER_TEST looks at the first statement",("self.statement(a, c - 1).due_day < open_day","self.statement(a, 0).due_day < open_day")),
("last_cycle_posted cut to 16 bits",("            s.last_cycle = led.cycles_closed\n","            s.last_cycle_posted &= 65535\n            s.last_cycle = led.cycles_closed\n")),
("payments counted twice: what is left is less the payments",(RQ,RQ.replace("- old)","- old - self.ledger(a).cycle_payments)"))),
("credit equal to what is asked for is a miss",("        if ask <= led.cycle_payments:","        if ask < led.cycle_payments or ask == 0:")),
("a refund after the test clears past_due",(END,END+"        led.past_due = 0\n")),
("a refund after the test gives the fee back",(END,END+"        if led.cycle_late_fee and 1 <= c <= self.C and self.required(a, c - 1) == 0:\n            led.posted_balance -= led.cycle_late_fee\n            led.cycle_late_fee = 0\n")),
("a credit balance does not raise the open-to-buy",(OTB,OTB.replace("led.posted_balance","max(0, led.posted_balance)"))),
("not posted is also over-refunded",("                r.marks |= NOT_POSTED\n","                r.marks |= NOT_POSTED | OVER_REFUNDED\n")),
("every refund of the purchase is marked",("                r.marks |= OVER_REFUNDED\n","                r.marks |= OVER_REFUNDED\n                for o in others:\n                    o.marks |= OVER_REFUNDED\n")),
("NOT_POSTED falls when the purchase posts",("            s.last_cycle = led.cycles_closed\n","            s.last_cycle = led.cycles_closed\n            for o in self.credited(led_a(self, led)):\n                if o.approval_slot and self.slot(o.approval_slot) is s:\n                    o.marks &= ~NOT_POSTED\n"),("class Model(parts.Model):\n","def led_a(m, led):\n    return next(a for a in range(m.A) if m.ledger(a) is led)\n\n\nclass Model(parts.Model):\n")),
("credited_cycle is the count after the closes",("        for a in range(self.A):\n            s, led = self.auth(a), self.ledger(a)\n"+OTB,"        for a in range(self.A):\n            s, led = self.auth(a), self.ledger(a)\n            for o in self.credited(a):\n                if o.credited_day == (S - 1) // DAY_NS and o.credited_cycle < led.cycles_closed and last > first:\n                    o.credited_cycle = led.cycles_closed\n"+OTB)),
("the merchant is not kept",(", u(rec, 72, 4)\n        return",", 0\n        return")),
("the new part is what is left of the amount after the new pot",(NEW,"            r.new_part = max(0, min(in_cycle - T_new, r.refund_amount))\n")),
("earlier refunds without a link shrink the pots",("others = [o for o in self.credited(a) if o.approval_slot == r.approval_slot]","others = [o for o in self.credited(a) if o.approval_slot in (0, r.approval_slot)]")),
("mark 1 counts only refunds of the same cycle",("elif T + r.refund_amount > q.posted","elif sum(o.refund_amount for o in others if o.credited_cycle == c) + r.refund_amount > q.posted")),
("the old part is measured against the printed minimum",(RQ,"        return max(0, z.minimum_due - old)\n")),
("only linked refunds count as old",("if r.credited_cycle == c + 1)","if r.credited_cycle == c + 1 and r.approval_slot)")),
("the test counts one statement further back",("if r.credited_cycle == c + 1)","if r.credited_cycle in (c, c + 1))")),
("a refund sets the last cycle of its purchase",(END,END+"        if r.approval_slot:\n            self.slot(r.approval_slot).last_cycle = c\n")),
("a refund ignored where the account number byte is of another issuer",("        return app == 0 or","        if u(r, 78, 2) != 1 + (acc - 1) % self.I:\n            return False\n        return app == 0 or")),
]
def plant(pairs):
    src=open(refunds_a.__file__,encoding='utf-8').read()
    for o,n in pairs:
        assert src.count(o)==1,(o,src.count(o)); src=src.replace(o,n)
    mod=type(sys)('pl9a'); mod.__file__=refunds_a.__file__; sys.modules['pl9a']=mod
    exec(compile(src,'pl9a','exec'),mod.__dict__); return mod
n=int(sys.argv[1]); first,step=int(sys.argv[2]),int(sys.argv[3])
if __name__!="__main__": step=10**6; first=10**5
cases=[st.make(s) for s in range(n)]
for what,*pairs in W[first::step]:
    mod=plant(pairs); mk=lambda d:ck.new_a(d,mod)
    try:
        hit=[c for c in cases if ck.life.differ(ck.new_a(c[0]),mk(c[0]),c[1]) is not None]
        found=collections.Counter(v for c in hit[:8] for v in ck.judged(*c,onto=mk))
        shown=[s.split(':')[0] for s in ex.sections() if ex.example(s,mk)[1]]
        print(f"{len(hit)}/{n} | {what} | inv {dict(found) or 'SILENT'} | ex {' '.join(shown[:8]) or 'NONE'} ({len(shown)})",flush=True)
    except Exception as e: print('ERR',what,type(e).__name__,e,flush=True)
