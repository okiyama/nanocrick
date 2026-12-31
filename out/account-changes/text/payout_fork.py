"""What a payout of a credit balance would be after a cut of the credit limit, under each reading of the fork (FOR-INSPECTOR.md, Fix round).
At every effective TICK, for every account in credit whose limit was cut within the last HOLD_DAYS days: what a cardholder who asks for
the whole credit would get. Nothing is paid in the model, so each step is a question of its own.
  as today      the lesser of the credit and open-to-buy + allowance (design section 12)
  refuse, over  nothing while open-to-buy is below 0, else as today
  refuse, holds nothing while the open holds alone exceed the limit in force, else as today
  at the limit  the lesser of the credit and open-to-buy: the limit in force, the words of version 14
  old holds     as today, but the allowance counts only open holds of requests from before the cut
  taken         the same, with several changes judged together (CHANGE-070), whatever the age of a cut
python3 -B payout_fork.py [worktree] [streams]"""
import collections, os, random, sys
W = sys.argv[1] if len(sys.argv) > 1 else '/home/julian/Projects/nanocrick-changes-text'
sys.path.insert(0, W + '/gym/card-year/third-model/account-changes')
import changes_a as A
import changes_examples as ex
import changes_streams as st
import changes_world as world
from changes_a import u
NAMES = 'as today', 'refuse, over', 'refuse, holds', 'at the limit', 'old holds', 'taken'


def readings(m, a, marks, now):
    au, led = m.auth(a), m.ledger(a)
    H, L, credit, otb = led.confirmed_holds, au.credit_limit, -led.posted_balance, au.open_to_buy
    allow = then = 0
    for j, (mark, at) in marks.items():
        c = m.change(a, j)
        if now - at > m.HOLD * 86_400:
            continue
        old = sum(m.approval(a, n).hold for n in range(min(mark, m.N)))
        allow, then = max(allow, min(H, c.held_before, c.old_value - L)), max(then, min(old, c.held_before, c.old_value - L))
    pay = lambda room: max(0, min(credit, room))
    today = pay(otb + allow)
    return (today, 0 if otb < 0 else today, 0 if H > L else today, pay(otb), pay(otb + then), m.asked(a)[3]), credit, H, L


def play(m, recs, ask):
    marks = collections.defaultdict(dict)
    for r in recs:
        was = {(a, j): m.change(a, j).state for a in range(m.A) for j in range(m.Q)} if r[22] == 0xFC else {}
        if m.push(r) != 'tick':
            continue
        now = m.sec(u(r, 8, 8))
        for a in range(m.A):
            for j in range(m.Q):
                c = m.change(a, j)
                if c.state == 1 != was[a, j] and c.kind == 1 and c.value < c.old_value:
                    marks[a][j] = m.auth(a).window_base, now        # the requests before the cut have a lower number
            if marks[a] and m.ledger(a).posted_balance < 0:
                ask(m, a, *readings(m, a, marks[a], now))


def told(sets, title):
    n, own, over, most, worst, less = 0, collections.Counter(), collections.Counter(), collections.Counter(), {}, collections.Counter()
    asked, nothing, side = 0, collections.Counter(), collections.defaultdict(lambda: [0, 0])
    for name, par, recs in sets:
        def ask(m, a, got, credit, H, L):
            nonlocal n, asked
            if not H:
                return
            n, asked = n + 1, asked + credit
            for k in ('as today', 'old holds'):
                d = got[NAMES.index('taken')] - got[NAMES.index(k)]
                side[k, 'more' if d > 0 else 'less' if d else 'the same'][0] += 1
                side[k, 'more' if d > 0 else 'less' if d else 'the same'][1] += abs(d)
            for k, p in zip(NAMES, got):
                lent = max(0, H - (credit - p) - L)                 # owed above the limit in force once the holds are charged
                lent -= max(0, H - credit - L)                      # that much is owed above it without a payout as well
                own[k] += p
                less[k] += p < min(credit, max(got))
                nothing[k] += p == 0 < max(got)
                over[k] += lent > 0
                if lent > most[k]:
                    most[k], worst[k] = lent, (name, a, 'credit', credit, 'holds', H, 'limit', L, 'paid', p)
        play(A.Model(**par), recs, ask)
    print(f'{title}: {n} questions (account in credit, with holds, after a cut), {asked:,} cents asked for')
    for (k, how), (q, cents) in sorted(side.items()):
        print(f'  taken against {k}: {how} in {q:,} questions, {cents:,} cents')
    for k in NAMES:
        print(f'  {k:14} paid {own[k]:>16,}   lent above the limit in {over[k]:>5} questions, at most {most[k]:>9,}; pays less than another reading in {less[k]:>4}, nothing in {nothing[k]:>4}', worst.get(k, ''))


def small():
    for title, held_then, back, credit, new in ('L21-like', 20_000, 0, 5_000, 0), ('L22-like', 5_000_000, 0, 5_000_000, 0), ('the smallest case', 60_000, 1, 50_000, 60_000):
        limit, cut = 100_000, 0 if held_then > 10**6 else 10_000
        H = 0 if back else held_then
        H += new
        otb = cut + credit - H
        allow, then = min(H, held_then, limit - cut), min(H - new, held_then, limit - cut)
        pay = lambda room: max(0, min(credit, room))
        t = pay(otb + allow)
        got = t, 0 if otb < 0 else t, 0 if H > cut else t, pay(otb), pay(otb + then), pay(min(max(limit, cut), cut + min(held_then, H - new)) - cut + otb)
        print(title, '| open-to-buy', otb, '| paid', dict(zip(NAMES, got)), '| owed once charged', [H - credit + p for p in got], 'on a limit of', cut)


small()
N = int(sys.argv[2]) if len(sys.argv) > 2 else 1000
told(((k, *st.make(k)) for k in range(N) if st.make(k)[0]['R'] == 24), f'{N} generated streams')
told(((k, *st.cuts(k)) for k in range(N // 4)), f'{N // 4} streams of cuts')
recs, par, _ = world.generate(world.changes)
told([('changes', par, recs)], 'the set changes')
