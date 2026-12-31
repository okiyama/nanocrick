"""Attacks on the bound: posted + open holds <= (1 + bad payments credited so far) x limit, no fees, rate 0.  Greedy cardholder.   bound_v15.py N"""
import sys, random, collections
sys.dont_write_bytecode = True
from cases_v15 import *
def shop(r, d, h, tries, L):
    """asks for the whole room, a request at a time"""
    def f(m, t):
        out = []; room = m.auth(0).open_to_buy - m.auth(0).holds_window
        if room <= 0 or r.n >= r.p.N or m.auth(0).cycle_requests >= 0 and False: return out
        n = r.n; r.n += 1; x = min(room, 99_999_999)
        out = [auth_decide(r.p, 0, n, t, x), auth_record(r.p, 0, n, t, x)]
        if tries() < .7: out.append(part(r.p, 0, n, t, x))
        return out
    r.at(d, h, f)
def attack(seed):
    z = random.Random(f'bound {seed}'); L = 50000; days = 100; hours = z.choice((24, 24, 6, 1)) ; days = 100 if hours > 1 else 40; r = Run(days, L, 0, fees=(0, 0), N=60, hours=hours, start=21184 + z.randrange(300)); bad = 0; num = 0; kind = seed % 6; name = ('small, each returned', 'pay, shop, return daily', 'huge and held to day 60', 'exact balance, late returns', 'mixed', 'same step as the return')[kind]; ev = []
    owe = lambda m: max(1, m.ledger(0).posted_balance + m.ledger(0).confirmed_holds)
    for d in range(1, days - 1):
        if kind == 0 and d < 45: x = z.randint(1, 3000); r.pay(d, num, x, 1); ev.append((d, num, x)); num += 1
        elif kind == 1 and d % 2 and num < 12: r.pay(d, num, owe, 1); ev.append((d, num, None)); num += 1
        elif kind == 2 and d in (1, 2, 30): r.pay(d, num, 99_999_999, 1); ev.append((d, num, 99_999_999)); num += 1
        elif kind == 3 and d % 9 == 0: r.pay(d, num, owe, 1); ev.append((d, num, None)); num += 1
        elif kind == 4 and z.random() < .15: x = z.choice((L, 3 * L, 1000, 99_999_999)); r.pay(d, num, x, 1); ev.append((d, num, x)); num += 1
        elif kind == 5 and d % 5 == 0: r.pay(d, num, owe, 1); ev.append((d, num, None)); num += 1
        if z.random() < .8: shop(r, d, z.choice((0, .5, 2, 5, 12, 20)), z.random, L)
    amount = {}
    for d, n, x in ev:
        gap = {0: z.randint(0, 60), 1: 1, 2: z.choice((59, 60)), 3: z.randint(20, 60), 4: z.randint(0, 60), 5: 5}[kind]
        good = kind == 4 and z.random() < .3
        if good: continue
        def f(m, t, n=n, d=d):
            q = m.pay(0, n); return [giveback(r.p, 0, n, t, q.amount, q.paid_ns)] if q.legs else []
        r.at(d + gap, 3 if gap else 1.5, f)
    worst = [0, 0, 0]; peak = []
    def w(m, d, t):
        l = m.ledger(0); owed = l.posted_balance + l.confirmed_holds; back = [m.pay(0, n) for n in range(num)]; b = sum(q.state >= 1 and (q.state == 2 or q.legs == 3 or True) for q in back)
        came = sum(q.state == 2 for q in back); worst[0] = max(worst[0], owed); peak.append(owed <= (1 + b) * L); worst[1] = max(worst[1], owed - (1 + came) * L); worst[2] = b
    m = r.go(w); return name, worst, all(peak), sum(m.pay(0, n).state == 2 for n in range(num)), sum(m.pay(0, n).marks & 1 for n in range(num)), r.log[:2]
if __name__ == '__main__':
    c = collections.defaultdict(list)
    for s in range(int(sys.argv[1])): n, w, ok, back, late, log = attack(s); c[n].append((w[0], w[1], ok, back, late, w[2])); 
    for n, v in c.items(): print(f'{n}: {len(v)} streams; most owed {max(x[0] for x in v):,}; most above (1 + returned) x limit {max(x[1] for x in v):,}; bound held in {sum(x[2] for x in v)}; payments {sum(x[5] for x in v)}, returned {sum(x[3] for x in v)}, too late {sum(x[4] for x in v)}')
    print('-- the reviewer\'s stream: hourly steps, three days, 99,999,999 paid once, shop at each step, back on day 60')
    r = Run(75, 50000, 0, fees=(0, 0), N=80, hours=1); r.pay(1, 0, 99_999_999, 0.2); r.back(61, 0, 99_999_999, 1, ph=.2); r.buy(0, 50000, 0.1)
    for h in range(26, 26 + 72): shop(r, 0, h + .5, lambda: 0, 50000)
    m = r.go(); print('owed at the end', m.ledger(0).posted_balance + m.ledger(0).confirmed_holds, pl(m, 0))
    print('-- the same payment back on day 61 (62 after): the hold ends, the return is too late')
    for gap in (60, 61):
        r = Run(75, 50000, 0, fees=(0, 0), N=80); r.pay(1, 0, 99_999_999, 0.2); r.buy(0, 50000, 0.1); r.back(1 + gap, 0, 99_999_999, 1, ph=.2); seen = []
        for d in range(2, 74): shop(r, d, 5, lambda: 0, 50000)
        m = r.go(lambda m, d, t: seen.append((d, m.auth(0).open_to_buy))); print('gap', gap, 'spent in all', sum(m.approval(0, n).posted for n in range(80)), 'balance', m.ledger(0).posted_balance, pl(m, 0), 'room', [x for x in seen if x[0] in (2, 3, 61, 62, 63, 64)])
