"""Random streams for the disputes area, seeded: make(seed) gives {params, records, checks}.
Provisional: built on the draft's recommended option. Julian has not ruled.

A record is a list: ["open", ts, a, limit, cycle_day], ["decide" | "record" | "clear", ts, a, n, amount],
["pay", ts, a, amount, number], ["claim", ts, a, k, n, amount, reason], ["verdict", ts, a, k, verdict, amount],
["raw", hex], ["tick", ts], ["ckpt", ts]. Times are nanoseconds."""
import datetime, random
DAY = 86_400_000_000_000
HOUR = DAY // 24
EPOCH = datetime.date(1970, 1, 1).toordinal()

def due(cut, cd):
    e = cd + 23 if cd <= 5 else cd - 5; u = cut + 21
    while datetime.date.fromordinal(u + EPOCH).day != e: u += 1
    return u

def make(seed):
    r = random.Random(seed)
    A = r.choice([1, 1, 2]); N = r.choice([2, 3, 4]); D = r.choice([1, 2, 3, 4]); cd = r.randint(1, 28)
    days = r.choice([62, 95, 130, 200, 260]); start = datetime.date(2027, 6, 1).toordinal() - EPOCH + r.randint(0, 400)
    first, repeat = r.choice([(3000, 4100)] * 5 + [(4100, 3000), (0, 4100), (3000, 0), (65535, 65535), (3000, 65535), (3000, 65535)])
    p = dict(A=A, START_DAY=start, DAYS=days, N=N, I=4, R=4, D=D, RUN_TAG=1 + seed, LATE_FEE_FIRST=first, LATE_FEE_REPEAT=repeat)
    t0, end = start * DAY, (start + days) * DAY
    ev = []
    for a in range(A):
        if r.random() > .03: ev.append((t0 - HOUR, ["open", a, r.choice([1_000_000, 99_999_999]), cd]))
        closes = [d for d in range(start, start + days) if datetime.date.fromordinal(d + EPOCH).day == cd]
        dues = [due(d + 1, cd) for d in closes]
        def near(days_list):
            """A time around one of the days, on either side of its last midnight, or anywhere."""
            if days_list and r.random() < .7:
                t = (r.choice(days_list) + 1) * DAY + r.choice([-DAY, -HOUR, -1_000_000_000, 0, 1_000_000_000, HOUR, 2 * DAY, 5 * DAY])
            else: t = r.randrange(t0, end)
            return min(max(t, t0), end - 1)
        items, number = {}, 0
        for n in range(N):
            x = r.choice([1, 1500, 2500, 2600, 30_000, 100_000, 300_000, 600_000, r.randint(1, 900_000)])
            t = t0 + r.randrange(0, min(days, r.choice([2, 2, 40, 90])) * DAY); items[n] = x
            if r.random() < .9: ev += [(t, ["decide", a, n, x]), (t, ["record", a, n, x])]
            if r.random() < .95: ev.append((min(end - 1, t + r.choice([0, HOUR, 3 * DAY])), ["clear", a, n, x]))
        for _ in range(r.choice([0, 0, 1, 2, 4, 6])):
            ev.append((near(dues), ["pay", a, r.choice([1, 1000, 2499, 2500, 2600, 3000, 6000, 30_000, r.randint(1, 400_000)])]))
        shared = near(dues)
        for k in range(D):
            for _ in range(r.choice([1, 1, 1, 2])):
                n = r.randrange(N) if r.random() < .4 else k % N
                t = shared if r.random() < .3 else near(dues)
                ev.append((t, ["claim", a, k, n, r.choice([items[n]] * 3 + [items[n] + 1, max(1, items[n] // 2), 1]), r.choice([1, 1, 3])]))
                if r.random() < .75:
                    u = r.choice([t + r.choice([0, HOUR, DAY, 2 * DAY, 5 * DAY, 35 * DAY]), near(dues), t + r.randint(80, 95) * DAY, t - DAY])
                    if r.random() < .3:                                         # a payment around the verdict
                        ev.append((min(max(u + r.choice([-DAY, HOUR, DAY, 2 * DAY]), t0), end - 1), ["pay", a, r.choice([2500, 2500, 3000, 6000, 30_000])]))
                    ev.append((min(max(u, t0), end - 1), ["verdict", a, k, r.choice([1, 1, 1, 2]), r.choice([items[n]] * 3 + [max(1, items[n] // 2), 1000])]))
    if r.random() < .1:                                                         # legs that are dead letters
        ev.append((r.randrange(t0, end), ["claim", 0, 0, 0, 100, 2])); ev.append((r.randrange(t0, end), ["verdict", 0, 0, 3, 100]))
    ev.sort(key=lambda e: e[0])
    gaps = [(g, g + r.choice([2, 10, 40, 70]) * DAY) for g in [r.randrange(t0, end) for _ in range(r.choice([0, 0, 0, 1, 2]))]]
    out, i, numbers = [], 0, {}
    ticks = [t for t in range(t0, end + 1, DAY) if t == end or not any(x < t < y for x, y in gaps)]
    for m, S in enumerate(ticks):
        while i < len(ev) and ev[i][0] < S:
            t, (kind, a, *rest) = ev[i]; i += 1
            if kind == "pay": rest.append(numbers.get(a, 0)); numbers[a] = rest[-1] + 1
            out.append([kind, t, a, *rest])
        out.append(["tick", S])
        if m % 9 == 8 or S == end: out.append(["ckpt", S])
    return dict(seed=seed, params=p, records=out)
