"""My errors planted in the author's model A, one at a time: which of the author's checks notice. plant.py AUTHORDIR N [FIRST STEP]"""
import sys,os,json,collections
sys.dont_write_bytecode=True
D=os.path.abspath(sys.argv[1]); N=int(sys.argv[2]); first,step=(int(sys.argv[3]),int(sys.argv[4])) if len(sys.argv)>4 else (0,1)
sys.path.insert(0,D); os.chdir(D)
import acquirers_check as ck, acquirers_judge as J, acquirers_a as A, acquirers_streams as S, acquirers_examples as ex
SRC=open(A.__file__,encoding='utf-8').read()
P=[
('Q up to 65,535 accepted',('1 <= Q <= 65_534','1 <= Q <= 65_535')),
('the table may be one slot longer than allowed',('self.slot_count > M32','self.slot_count > M32 + 1')),
('the number is read as one byte',("right = u(rec, AT, 2) ==","right = u(rec, AT, 1) =="),("if self.R < 19 or u(r, AT, 2) ==","if self.R < 19 or u(r, AT, 1) ==")),
('the number is read big-endian',("right = u(rec, AT, 2) ==","right = int.from_bytes(rec[AT:AT + 2], 'big') =="),("if self.R < 19 or u(r, AT, 2) ==","if self.R < 19 or int.from_bytes(r[AT:AT + 2], 'big') ==")),
('the merchant is taken as signed',("return 1 + merchant % self.Q","return 1 + abs(merchant - 2**32 * (merchant >> 31)) % self.Q")),
('the merchant is taken as 16 bits',("return 1 + merchant % self.Q","return 1 + (merchant & 65535) % self.Q")),
('code 4 for a wrong bank only where the request would be approved',("        astray = bytearray(r)","        keep, e = {h: bytes(s.b) for h, s in self.slots.items()}, len(self.egress)\n        did = super().auth_decide(r)\n        if did != 'code 1':\n            return did\n        del self.egress[e:]\n        for h, s in self.slots.items():\n            s.b[:] = keep.get(h, bytes(64))\n        astray = bytearray(r)")),
('a wrong-bank request is answered with 0 for its bank in the egress',("8: self.reversal}[kind](rec)","8: self.reversal}[kind](sealed(plain) if kind == 2 and right else rec)")),
('only the first posting of an approval is booked',("            self.book(next(a for a in range(self.A) if self.ledger(a) is led), s.acquirer, d)","            if s.posted == d:\n                self.book(next(a for a in range(self.A) if self.ledger(a) is led), s.acquirer, d)")),
('a charge after the end of the approval is not booked',("        if self.R >= 19 and d:\n","        if self.R >= 19 and d:\n            if s.state in (4, 5):\n                s.acquirer = s.acquirer or (self.bank_of(s.merchant) if s.legs & 1 else self.Q + 1)\n                return\n")),
('a refund is booked up to what the purchase has posted',("            self.book(a, self.bank_of(r.merchant), -r.refund_amount)","            top = self.slot(r.approval_slot).posted if r.approval_slot else r.refund_amount\n            self.book(a, self.bank_of(r.merchant), -min(top, r.refund_amount))")),
('a refund for no purchase moves no position',("            self.book(a, self.bank_of(r.merchant), -r.refund_amount)","            if r.approval_slot:\n                self.book(a, self.bank_of(r.merchant), -r.refund_amount)")),
('a refund belongs to the net of the next day',("            self.book(a, self.bank_of(r.merchant), -r.refund_amount)","            self.book(a, self.bank_of(r.merchant), -r.refund_amount)\n            self.__dict__.setdefault('late', []).append((a, self.bank_of(r.merchant), r.refund_amount))"),("        did = super().tick(S)\n","        self.late = []\n        did = super().tick(S)\n"),("                p.last_net, p.day_net, p.last_day = p.day_net, 0, S // DAY_NS - 1\n","                p.last_net, p.day_net, p.last_day = p.day_net, 0, S // DAY_NS - 1\n            for a, b, x in self.late:\n                for q, y in ((self.issuer(1 + a % self.I), x), (self.acquirer(b), -x)):\n                    q.last_net -= y\n                    q.day_net += y\n")),
('the net of several closed days is dropped',("            for p in self.parties():\n","            many = self.slot(0).days_closed - before > 1\n            for p in self.parties():\n                p.day_net = 0 if many else p.day_net\n")),
('every effective TICK closes the net',("if self.R >= 19 and self.slot(0).days_closed != before:","if self.R >= 19 and did == 'tick' and self.slot(0).days_closed:")),
('only the first closed day writes last_day',("p.last_net, p.day_net, p.last_day = p.day_net, 0, S // DAY_NS - 1","p.last_net, p.day_net, p.last_day = p.day_net, 0, p.last_day or S // DAY_NS - 1")),
('only a number of another real bank marks a refund',("s.wrong_bank = int(not right)","s.wrong_bank = int(not right and 1 <= u(rec, AT, 2) <= self.Q)")),
('the mark is byte 3',("s.wrong_bank = int(not right)","s.b[3] = int(not right)")),
('a dead letter for a wrong bank names operator 2',("return self.dead(rec, 11, 0)","return self.dead(rec, 11, 0 if right or kind != 4 else 2)")),
('bytes 102 and 103 of a reversal are not read',("not any(r[80:])","not any(r[80:102]) and not any(r[104:])")),
('a reversal from a wrong bank takes effect only while nothing is cleared',("        self.clean = False\n        if kind == 11:","        if kind == 8 and not right and self.slot(u(rec, 16, 4)).legs & 2:\n            return 'ignored'\n        self.clean = False\n        if kind == 11:")),
('an AUTH_RECORD from a wrong bank writes merchant 0',("8: self.reversal}[kind](rec)","8: self.reversal}[kind](rec if kind != 3 or right else sealed(rec[:72] + bytes(4) + rec[76:]))")),
('a wrong-bank request is not answered',("        return super().auth_decide(bytes(astray))","        e = len(self.egress)\n        did = super().auth_decide(bytes(astray))\n        del self.egress[e:]\n        return did")),
('the bank of a charge is compared with the merchant of the approval',("right = u(rec, AT, 2) == self.bank_of(u(rec, 72, 4))","right = u(rec, AT, 2) == self.bank_of(u(rec, 72, 4) if kind != 4 or not self.P0 <= u(rec, 16, 4) < self.Q0 or not self.slot(u(rec, 16, 4)).legs & 1 else self.slot(u(rec, 16, 4)).merchant)")),
('version 9 accepts a number and drops it',("if self.R < 19 or self.ended","if self.R == 9 and rec[22] == 1 and kind in (2, 3, 4, 8, 11) and not self.host(rec):\n            return super().push(sealed(rec[:AT] + PLAIN + rec[AT + 2:]))\n        if self.R < 19 or self.ended")),
('a wrong-bank request from the right issuer is a wrong-issuer one also for an unknown account',("astray[78:80] = PLAIN","astray[78:80] = b'\\xff\\xff'")),
('the issuer of a posting is that of the first account',("self.issuer(1 + account % self.I)","self.issuer(1 + account // max(1, -(-self.A // self.I)) % self.I)")),
('the refund of a purchase owed to nobody is booked to nobody',("            self.book(a, self.bank_of(r.merchant), -r.refund_amount)","            none = r.approval_slot and self.slot(r.approval_slot).acquirer == self.Q + 1\n            self.book(a, self.Q + 1 if none else self.bank_of(r.merchant), -r.refund_amount)")),
('a wrong-bank request is approved once the account has a balance',("        astray = bytearray(r)","        if self.ledger(u(r, 64, 4) - 1).posted_balance > 0:\n            return super().auth_decide(r)\n        astray = bytearray(r)")),
('a part from the wrong bank whose approval is unknown is taken',("and self.part_fits(r) and right","and self.part_fits(r) and (right or not self.slot(u(r, 16, 4)).legs)")),
]
cases=[S.make(s) for s in range(N)]
vs=json.load(open('vectors.json'))['vectors']
def load(pairs):
    src=SRC
    for a,b in pairs:
        assert src.count(a)==1,(a,src.count(a)); src=src.replace(a,b)
    m=type(sys)('mine19'); m.__file__=A.__file__; sys.modules['mine19']=m; exec(compile(src,'mine19','exec'),m.__dict__); return m
for what,*pairs in P[first::step]:
    mod=load(pairs); make=lambda d: ck.new_a(d,mod); err=''
    try:
        E=[J.name_of(s) for s in ex.sections() if ex.example(s,make)[1]]
    except Exception as e: E=['crash '+repr(e)[:80]]
    hit=[];inv=collections.Counter()
    for c in cases:
        try:
            if ck.life.differ(ck.new_b(c[0]),make(c[0]),c[1]) is not None:
                hit.append(c)
                if len(hit)<=12: inv.update(ck.judged(*c,onto=make))
        except Exception as e: err=repr(e)[:120]
    bad=0
    for v in vs:
        recs,d=[bytes.fromhex(h).ljust(128,b'\0') for h in v['records']],v['params']
        try:
            run=ex.five.play(make,d,recs,[(d['R'],None)]); bad+={**v,**ck.five.pack(run,recs,d,v['name'])}!=v
        except Exception as e: err=repr(e)[:120]; bad+=1
    print(f"{what} | examples {len(E)}: {' '.join(E[:9])} | streams {len(hit)}/{N} | invariants (first 12) {dict(inv) or 'silent'} | vectors {bad}/100 {err}",flush=True)
