"""By hand: does a change at a closed barrier approve what the whole year refuses?  And other cases asked for by the brief."""
from yearmodel import *
from random_year import codes
H = 3600 * 10 ** 9; T0 = 21184 * DAY_NS; NEVER = 2 ** 32 - 1
P = Params(A=2, START_DAY=21184, DAYS=31, N=20, I=4, RUN_TAG=2, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5)
at = lambda h, m=0, d=0: T0 + d * DAY_NS + h * H + m * 60 * 10 ** 9
def req(n, t, x, ans=0, a=0): return [auth_decide(P, a, n, t, x, answer=ans, merchant=77, mcc=5411), auth_record(P, a, n, t, x, answer=ans, merchant=77, mcc=5411)]
def show(name, first, second, E=1):
    ticks = lambda lo, hi: [tick(at(h)) for h in range(lo, hi)]
    y = Year(5, 6, P, E, 1); w = Model(6, P)
    for r in first + second: y.apply(r); w.apply(r)
    A, B = codes(y.m), codes(w)
    print(name, '| changed', [A[0, n] for n in range(8)], '| whole', [B[0, n] for n in range(8)], '| open_to_buy', y.m.auth(0).open_to_buy, w.auth(0).open_to_buy)
if __name__ == '__main__':
    first = [account_open(P, 0, at(-1), 30000, 15)] + [tick(at(h)) for h in range(0, 10)] + req(0, at(9, 30), 20000) + req(1, at(9, 31), 20000) + req(2, at(9, 32), 20000) + [tick(at(10)), checkpoint(at(10), 1)]
    clear0 = [clearing(P, 0, 0, at(10, 1), 1, merchant=77, mcc=5411)]
    # requests 1 and 2 were refused for funds (2) before the change; their late repeats use up 40,000 of the network's 50,000
    second = clear0 + [auth_decide(P, 0, 1, at(10, 5), 20000, answer=NEVER), auth_decide(P, 0, 2, at(10, 6), 20000, answer=NEVER)] + req(3, at(10, 10), 20000, NEVER) + [advice(P, 0, 3, at(10, 20), 20000)] + [tick(at(11))] + req(4, at(11, 30), 20000) + [tick(at(12)), checkpoint(at(12), 2)]
    show('second order:', first, second)
