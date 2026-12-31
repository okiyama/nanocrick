import subprocess, os, sys, shutil, time
S=os.path.dirname(os.path.abspath(__file__)); W=S+'/planted'
if not os.path.exists(W): shutil.copytree(S+'/au', W)
T=W+'/gym/card-year/third-model/second-rate/'; D=W+'/docs/intent/gym/card-year/'
A,B,X=T+'rate_a.py',T+'rate_b.py',D+'rules/second-rate-examples.md'; G=D+'rules/second-rate-design.md'
P=[ # (kind, file, old, new)
('A: a credit used in the turn goes to the standard debit first',A,"credit if turned else max(0, credit - standard)","max(0, credit - standard)"),
('A: a credit used in the ordinary order goes to the offer first',A,"credit if turned else max(0, credit - standard)","credit"),
('A: surplus order never turned',A,"for part in ('offer', 'standard') if turned else ('standard', 'offer')","for part in ('standard', 'offer')"),
('A: rate equal to the account rate is taken in',A,"elif o.rate >= s.rate","elif o.rate > s.rate"),
('A: the day after the last day of the window still belongs',A,"<= o.last_day and amount","<= o.last_day + 1 and amount"),
('A: unapproved purchase judged by its request amount',A,"second, amount = s.clearing_s, s.clearing_amount","second, amount = s.clearing_s, s.request_amount or s.clearing_amount"),
('A: a declined response counts as approval',A,"if s.legs & 1 and s.response == 1","if s.legs & 1"),
('A: what is owed too much in one balance is not set against the other',A,"max(0, x + min(0, y)), max(0, y + min(0, x))","max(0, x), max(0, y)"),
('A: the due day is not counted in the days of the lost grace',A,"days = z.due_day + 1 - z.cut_day","days = z.due_day - z.cut_day"),
('A: accrued interest bears the account of the offer rate',A,"extra = interest(accrued, s.rate)","extra = interest(accrued, s.rate // 100 * 100)"),
('A: the late amount of the offer is kept after its end',A,"self.fresh[a] = [sum(self.fresh[a]), 0]","pass"),
('A: offer_paid leaves out the interest of the offer',A,"before + o.offer_purchases + own - left","before + o.offer_purchases - left"),
('A: the first statement of the offer one cycle later',A,"o.first_day <= d + 1","o.first_day <= d"),
('A: a second offer record replaces the first',A,"        if s.received:\n            return 'ignored'\n",""),
('A: further 5 accepted',A,"6 <= r[72] <= 36","5 <= r[72] <= 36"),
('A: further 37 accepted',A,"6 <= r[72] <= 36","6 <= r[72] <= 37"),
('A: a deferred record with a rate accepted',A,"(10_000 if r[68] == PROMOTIONAL else 0)","10_000"),
('A: offer accepted for the instant of the end',A,"u(r, 8, 8) < self.END_NS and not any(r[32:40])","u(r, 8, 8) <= self.END_NS and not any(r[32:40])"),
('A: a set secondary value accepted',A," and not any(r[32:40])",""),
('B: the turn asked for the statement\'s cycle instead of the first open day',B,"months(first, self.g(self.auth(a), 1, 1), 1)\n","months(self.g(self.stmt(a, v - 1), 24, 4) + 1 if v else first, self.g(self.auth(a), 1, 1), 1)\n"),
('B: a credit does not take the offer interest off',B,"offer = max(0, min(offer + own, whole + own))","offer = offer + own"),
('B: marks of the offer kept two cycles',B,"self.s(o, 11, 1, self.g(o, 11, 1) >> 1)","self.s(o, 11, 1, self.g(o, 11, 1) >> 1 | self.g(o, 11, 1) & 1 & (self.g(o, 11, 1) >> 1))"),
('B: rate halves of the product lost above one year',B,"due = saved // YEAR * rate + saved % YEAR * rate // YEAR","due = saved * rate % 2**63 // YEAR"),
('B: accrued sum of the last day left out',B,"left, saved = offer, self.g(o, 56, 8)","left, saved = offer, self.g(o, 56, 8) - (offer if d == self.g(o, 16, 2) else 0)"),
('B: text: need counts the minimum of any offer in the turn',B,"b if ahead else b - offer","b if ahead and offer else b - offer"),
('B: text: warning on a paid offer',B,"bool(ahead and offer)","bool(ahead)"),
('B: text: year total restarts at the cut day',B,"if date(day).year != year","if date(self.g(z, 28, 4)).year != year"),
('Example: a stated flag of an approval 17 -> 16',X,"approval 10: `flags` 17","approval 10: `flags` 16"),
('Example: a header day of a statement',X,"| S8 (1 Sep) | 0 | 2,500 | 3,000","| S8 (2 Sep) | 0 | 2,500 | 3,000"),
('Example: a sentence without number wrong: "short" -> "enough"',X,"The payment that was enough in every month before is short by","The payment that was enough in every month before is above it by"),
('Example: small number in a sentence of T3',X,"make 405, while one division of both would give 406","make 405, while one division of both would give 407"),
('Example: a time in a run line',X,"Payments: 9,000 at 20 Feb 12:00.","Payments: 9,000 at 21 Feb 12:00."),
('Design prose: 22,500 in 7',G,"in T21 a payment of 22,500 is enough","in T21 a payment of 22,400 is enough"),
('Design prose: "costs 600" in 7',G,"the standard part costs 600","the standard part costs 700"),
('Design prose: T23 figures in 14.1',G,"in T23 10,000 of 40,000 go to the standard part while 8,000","in T23 10,000 of 40,000 go to the standard part while 9,000"),
('Design prose: 14.1 departure figure',G,"22,500 go 20,000 to the standard part instead","22,500 go 22,500 to the standard part instead"),
('Design prose: 36 -> 35 in no line (order in 6.3)',G,"goes to the offer part, and what that has no room for to the standard part","goes to the standard part, and what that has no room for to the offer part"),
('Design table 10: finder named wrongly',G,"T27, stopped","T17, stopped"),
('Proof prose: finder of the grace mutant',D+'proof/proof-design.md',None,None),
('Decision: 4,817 or twice',D+'decisions/second-rate.md',"can be asked for twice that and more","can be asked for ten times that and more"),
('Specs: bound of further 36 -> 24',D+'rules/second-rate-specs.md',None,None),
('World prose: 24 offers',D+'world/world-design.md',None,None),
]
def run(*a):
    t=time.time(); r=subprocess.run(['nice','-n','15',sys.executable,'-B',*a],cwd=T,capture_output=True,text=True); return r.returncode,(r.stdout+r.stderr).strip().splitlines()
if __name__=='__main__':
    sel=range(len(P)) if len(sys.argv)<2 else map(int,sys.argv[1].split(','))
    for i in sel:
        k,f,o,n=P[i]
        if o is None: continue
        t=open(f).read()
        if o not in t: print(i,k,'PLACE NOT FOUND',flush=True); continue
        open(f,'w').write(t.replace(o,n,1))
        try:
            c,l=run('rate_check.py','examples'); e=f'examples exit {c}: {l[-1][:150] if l else ""}'
            if f in (A,B):
                c2,l2=run('rate_check.py','compare','6','300') if not c else (9,['not needed']); e+=f' | compare exit {c2}: '+ ' / '.join(x[:110] for x in l2[-2:])
            else:
                c2,l2=run('rate_prose.py'); e+=f' | prose exit {c2}: '+' / '.join(x[:130] for x in l2[:3])
            print(i,k,'\n     ',e,flush=True)
        finally: open(f,'w').write(t)
