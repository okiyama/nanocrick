"""The mutation kinds of world-design.md on the named set `resolved` of rules version 21, and the properties W2 to W40 judged on what
they write.  The kinds 1 to 64 and 95 to 105 are here, with the readings of section 29.6; 116 to 124 and 194 to 202 are those of
numbers_world.py.  The kinds of the versions 7 to 9, 17 and 20 are in none of the two: the model has no records for them.

    python3 numbers_mutations.py [n [kind ...]]      every kind on up to n targets (40), with drawn values; for a kind that offers a
                                                     list of values, each of them at least once

A kind has to break every property that its table names for the target, and kind 98 none at all.  What it breaks beside them is
shown and is no fault.

    python3 numbers_mutations.py together            all kinds once in one request: whether each still finds a target"""
import collections
import functools
import random
import sys
import numbers_world as nw
from numbers_a import Model, seal, u
import numbers_a
from front_a import CLAIMED, PROVEN, REFUSED, result
from model_a import date
fw = nw.fw
fits = numbers_a.fits = functools.lru_cache(100_000)(numbers_a.fits)      # every stream here asks for the same numbers
TICK, BARRIER, END, NS, DAY = 0xFC, 0xFF, 0xFE, 10**6, 86_400_000
MOST = 99_999_999
RANK = {1: 2, 2: 3, 3: 3, 4: 4, 5: 5, 6: 6, 7: 7, 12: 8}
MESSAGES = [1], [2, 3], [4], [5], [6], [7], [12]


def behind(par, recs):
    """Every record as it stands behind the resolver, and the list."""
    m, out = Model(**par), []
    for i, r in enumerate(recs):
        r = m.resolve(r)
        got = m.settles(r)
        if got:
            m.note(*got, i)
        out.append(r)
    return out, m


def control(r):
    return r[22] in (TICK, BARRIER, END)


def reserved(r):
    return bool(r[44] & 0xFE or r[45] or any(r[46:48]) or any(r[48:64]))


def judge(p, par, recs, n):
    """-> the properties W2 to W40 that the stream breaks, by sections 7, 7.1, 18.5, 20.5 and 29.5."""
    bad, seen = set(), collections.Counter()
    res, m = behind(par, recs)
    A, N, I, P0 = par['A'], par['N'], par['I'], m.P0
    step, first, last = p['P'] * 1000 * NS, p['start'] * DAY * NS, (p['end'] + 1) * DAY * NS
    auth, ledger = lambda s: 1 <= s <= A, lambda s: A < s <= 2 * A
    owner = lambda s: 1 + (s - P0) // N if P0 <= s < P0 + A * N else None
    T = lambda r: u(r, 8, 8)
    ticks = [i for i, r in enumerate(recs) if r[22] == TICK]
    amount = lambda r: int.from_bytes(r[24:32], 'little', signed=True)
    account = lambda i: u(res[i], 64, 4) if u(res[i], 16, 4) else None      # of a leg, or None when it finds none
    count = collections.Counter(u(r, 20, 2) for r in recs if not control(r))

    # each record by itself
    for i, r in enumerate(recs):
        k = u(r, 20, 2)
        if not r[44] & 1 or m.host(r) == 4:
            bad.add('W2')
        if control(r):
            if reserved(r) or r[23] or any(r[16:22]) or any(r[24:40]) or any(r[64:]):
                bad.add('W3')
            continue
        if r[22] != 1 or r[23] != 0xA0 or reserved(r) or k not in RANK or (u(r, 32, 8) != 0) != (k in (1, 2, 3, 12)):
            bad.add('W3')
        zero = {1: r[65:], 2: r[86:88] + r[96:], 3: r[86:88] + r[96:], 4: r[80:], 5: r[70:], 6: r[64:], 7: r[80:], 12: r[67:68] + r[72:]}.get(k, b'')
        if any(zero):
            bad.add('W3')
        if not 1 <= amount(r) <= MOST:
            bad.add('W12')
    if any(T(b) < T(a) for a, b in zip(recs, recs[1:])):
        bad.add('W4')

    # the clock
    if len(ticks) != (last - first) // step + 1 or any(T(recs[i]) != first + k * step or u(recs[i], 0, 8) != k + 1 for k, i in enumerate(ticks)):
        bad.add('W5')
    window, k = [], 0                                       # the number of ticks before each record
    for i, r in enumerate(recs):
        window.append(k)
        k += r[22] == TICK
        if not control(r) and not (T(r) < first + k * step and (k == 0 or T(r) >= first + (k - 1) * step)):
            bad.add('W5')
    barriers = [i for i, r in enumerate(recs) if r[22] == BARRIER]
    due = {i + 1 for i in ticks if T(recs[i]) % (DAY * NS) == 0}
    if due != set(barriers) or any(T(recs[i]) != T(recs[i - 1]) for i in barriers) or [u(recs[i], 0, 8) for i in barriers] != list(range(1, len(barriers) + 1)):
        bad.add('W6')
    if [r[22] for r in recs[-3:]] != [TICK, BARRIER, END] or T(recs[-1]) != last or u(recs[-1], 0, 8) or sum(r[22] == END for r in recs) != 1:
        bad.add('W7')
    head = [r for i, r in enumerate(recs) if not window[i] and r[22] != TICK]
    if [(u(r, 20, 2), u(r, 16, 4), T(r)) for r in head] != [(1, a, first - step) for a in range(1, A + 1)] or count[1] != A:
        bad.add('W8')

    # messages
    said, lost = [], []                                     # lost: (position, request number, issuer) of the requests without account
    runs, at = [], None
    for i, r in enumerate(recs):
        if control(r):
            at = None
            continue
        if at is None or u(r, 0, 8) != at:
            runs.append([])
            at = u(r, 0, 8)
        runs[-1].append(i)
    counts, reqs = {}, {}                                   # account -> (its last request number, position); approval slot -> [positions]
    for run in runs:
        legs = [recs[i] for i in run]
        said.append(u(legs[0], 0, 8))
        if [u(r, 20, 2) for r in legs] not in MESSAGES or any(q[8:20] + q[24:40] + q[64:] != legs[0][8:20] + legs[0][24:40] + legs[0][64:] for q in legs):
            bad.add('W9')
        i, r = run[0], legs[0]
        if u(r, 20, 2) not in (2, 3):
            continue
        a = account(i)
        if a is None:
            lost.append((i, u(r, 68, 4), u(r, 32, 8) // 10**9 % 10**5))
            if u(r, 68, 4) >= N:
                bad.add('W10')
            continue
        q = (u(res[i], 68, 4) - P0) % N
        was, since = counts.get(a, (-1, -1))
        if q <= was or any(not any(since < j < i and x == g and iss == 1 + (a - 1) % I for j, x, iss in lost) for g in range(was + 1, q)):
            bad.add('W10')
        counts[a] = q, i
        reqs.setdefault(u(res[i], 68, 4), []).append(i)
    if said != list(range(1, len(said) + 1)):
        bad.add('W10')

    # slots, and what a clearing or an advice names
    mcc, cleared, told, paid, limits, opened = {}, set(), set(), collections.Counter(), set(), {}
    refused = 0
    for i, (r, q) in enumerate(zip(recs, res)):
        k = 0 if control(r) else u(r, 20, 2)
        if k == 1:
            low, high = p['limit_bands'][0][1:]
            if amount(r) < low or amount(r) > high or (amount(r) - low) % p['limit_step'] or not p['cycle_day'][0] <= r[64] <= p['cycle_day'][1]:
                bad.add('W13')
            opened.setdefault(u(r, 16, 4), (i, r[64]))
        if k in (1, 6, 12) and not auth(u(r, 16, 4)):
            bad.add('W11')
        if k == 5 and (not auth(u(r, 64, 4)) or u(r, 16, 4) != A + u(r, 64, 4)):
            bad.add('W11')
        if k in (2, 3, 4, 7):
            shop = u(r, 72, 4), u(r, 76, 2)
            if shop[0] >= p['M'] or shop[1] not in [c[0] for c in p['categories']] or mcc.setdefault(*shop) != shop[1]:
                bad.add('W13')
            if k > 3 or account(i) is not None:
                a = owner(u(q, 68, 4))
                if a is None or u(q, 64, 4) != a or u(q, 16, 4) != (a if k == 2 else u(q, 68, 4)) or u(q, 78, 2) != 1 + (a - 1) % I:
                    bad.add('W11')
        if k in (2, 3) and account(i) is not None:
            if not fw.formed(q):
                bad.add('W28')
            elif k == 2:
                refused += result(q) == REFUSED
        if k in (4, 7):
            named = [j for j in reqs.get(u(r, 68, 4), []) if j < i]
            if k == 4:
                if not named or T(res[named[-1]]) >= T(r) or res[named[-1]][24:32] + res[named[-1]][64:80] != r[24:32] + r[64:80] or u(r, 68, 4) in cleared:
                    bad.add('W14')
                cleared.add(u(r, 68, 4))
                ends = [t for t in ticks if named and t > named[-1]]
                if ends:                                    # the first boundary at 00:00 that is far enough behind the window's end
                    b = window[ends[0]] * step
                    b = -(-(b + p['hold'] * DAY * NS) // (DAY * NS)) * (DAY * NS) // step
                    if b < len(ticks) and ticks[b] < i:
                        bad.add('W19')
            else:
                asks = [j for j in reqs.get(u(r, 68, 4), []) if u(recs[j], 20, 2) == 2]
                if not asks or asks[0] > i or u(res[asks[0]], 80, 4) <= p['timer'] or res[asks[0]][24:32] != r[24:32] or u(r, 68, 4) in told:
                    bad.add('W21')
                told.add(u(r, 68, 4))
            if named and fw.formed(res[named[-1]]) and result(res[named[-1]]) == REFUSED:
                bad.add('W28')
        if k == 5 and auth(u(r, 64, 4)):
            a = u(r, 64, 4)
            if u(r, 68, 2) != min(paid[a], 65_535):
                bad.add('W17')
            paid[a] += 1
            at, day = opened.get(a, (len(recs), 0))
            closes = next((d for d in range(p['start'], p['end'] + 1) if date(d).day == day), None)
            if at > i or closes is not None and window[i] <= (closes + 1 - p['start']) * DAY * NS // step or closes is None and 1 <= day <= 28:
                bad.add('W18')
        if k == 6 and auth(u(r, 16, 4)):
            a = u(r, 16, 4)
            if a in limits or opened.get(a, (len(recs),))[0] > i or not p['limit_range'][0] <= amount(r) <= p['limit_range'][1]:
                bad.add('W20')
            limits.add(a)
    if refused != n['requests_forged'] - n['requests_forged_claimed']:
        bad.add('W28')

    # the order at one instant
    def place(i):
        r = res[i]
        k = u(r, 20, 2)
        if r[22] == TICK or r[22] == BARRIER:
            return (r[22] == BARRIER,)
        if r[22] == END:
            return (99,)
        if k not in RANK or k in (2, 3) and account(i) is None:
            return None
        return (RANK[k],) + {1: (u(r, 16, 4),), 2: (u(r, 64, 4), u(r, 68, 4)), 3: (u(r, 64, 4), u(r, 68, 4)), 4: (u(r, 68, 4),), 5: (u(r, 64, 4), u(r, 68, 2)),
                             6: (u(r, 16, 4),), 7: (u(r, 68, 4),), 12: (u(r, 16, 4), nw.cls(r), r[64])}[k]
    line = [(T(r), at) for r, at in zip(recs, map(place, range(len(recs)))) if at is not None]
    if any(a[0] == b[0] and a[1] > b[1] for a, b in zip(line, line[1:])):
        bad.add('W15')
    if (count[2], count[4], count[5], count[7]) != (n['requests'], n['clearings'], n['payments'], n['advices']):
        bad.add('W16')

    # numbers
    word, places, given = collections.defaultdict(list), {}, {}
    unknown = numbered = issued = ended = 0
    for i, r in enumerate(recs):
        k, v = 0 if control(r) else u(r, 20, 2), u(r, 32, 8)
        if k in (1, 12):
            a, c = u(r, 16, 4), nw.cls(r)
            form = auth(a) and fits(v, (0,) if k == 1 else (1, 2, 3), 1 + (a - 1) % I)
            if k == 12:
                issued, ended = issued + (r[64] == 1), ended + (r[64] == 2)
                if not form or not m.credential_ok(r):
                    bad.add('W31')
                word[a, c].append(r[64])
            if not form:
                bad.add('W40')
            elif k == 1 or r[64] == 1:
                if (a, c) in places or v in given:
                    bad.add('W40')
                places.setdefault((a, c), v)
                given.setdefault(v, a)
            elif places.get((a, c)) != v:
                bad.add('W40')
        if k in (2, 3):
            c = nw.cls(r)
            if u(r, 16, 4) or u(r, 64, 4) or u(r, 68, 4) >= N or not fits(v, range(4), v // 10**9 % 10**5):
                bad.add('W40')
            if k == 2:
                unknown += account(i) is None
                numbered += c > 0
    if any(w not in ([1], [1, 2]) for w in word.values()) or (issued, ended, numbered) != (n['credentials_issued'], n['credentials_ended'], n['requests_numbered']):
        bad.add('W31')
    if unknown != n['requests_unresolved']:
        bad.add('W40')
    return bad


# -- the kinds 1 to 64 and 95 to 105: sections 8.3 and 18.6 with the readings of 29.6 --------------------------------------------------------
class Stream:
    """The base, and what the targets are said by."""
    def __init__(self, p):
        self.p, (self.recs, self.par, self.n) = p, nw.generate(p)
        recs, p = self.recs, self.p
        self.res, m = behind(self.par, recs)
        self.P0, self.A, self.N, self.slots = m.P0, m.A, m.N, m.slot_count
        self.of = collections.defaultdict(list)
        for i, r in enumerate(recs):
            self.of[{TICK: 'tick', BARRIER: 'barrier', END: 'end'}.get(r[22]) or u(r, 20, 2)].append(i)
        self.asks = self.of[2]
        self.found = [i for i in self.asks if u(self.res[i], 16, 4)]
        self.acc = {i: u(self.res[i], 64, 4) for i in self.found}
        self.app = {i: u(self.res[i], 68, 4) for i in self.found}
        self.at = {s: i for i, s in self.app.items()}
        self.cleared = {u(recs[i], 68, 4): i for i in self.of[4]}
        self.data = sorted(i for k, v in self.of.items() if isinstance(k, int) for i in v)
        self.heads = [i for i in self.data if u(recs[i], 20, 2) != 3]
        self.by = collections.defaultdict(list)
        for i in self.found:
            self.by[self.acc[i]].append(i)
        self.is_ = {w: [i for i in self.found if result(self.res[i]) == w] for w in (PROVEN, CLAIMED, REFUSED)}
        self.owner = {u(r, 32, 8): u(r, 16, 4) for r in recs if r[22] == 1 and u(r, 20, 2) in (1, 12)}
        self.end = p['start'] * DAY * NS, (p['end'] + 1) * DAY * NS

    def tick(self, i):
        """The place directly after the next TICK."""
        return next(t for t in self.of['tick'] if t > i) + 1

    def legs(self, i):
        return [i, i + 1] if u(self.recs[i], 20, 2) == 2 else [i]

    def next_request(self, i):
        return next((j for j in self.by[self.acc[i]] if j > i), None)

    def late(self, i):
        return u(self.recs[i], 80, 4) > self.p['timer']

    def opening(self, a):
        return self.of[1][a - 1]


NAMES = """duplicate_leg duplicate_message drop_leg swap_legs swap_messages split_by_tick split_by_checkpoint corrupt_record corrupt_tick
corrupt_checkpoint clear_crc_flag amount_out_of_range unknown_kind wrong_slot_kind slot_out_of_plan wrong_account request_number_repeated
request_number_beyond_log request_number_foreign orphan_clearing early_clearing bad_timestamp status_alert status_poison status_unknown
reserved_nonzero layout_unknown layout_catalogue checkpoint_repeated control_nonzero wrong_issuer clearing_above_approval drop_opening
payment_repeated payment_numbers_exchanged payment_number_ahead payment_number_unusable payment_amount_out_of_range payment_wrong_account
payment_bad_timestamp payment_after_tick payment_before_opening payment_without_opening payment_before_statement payment_flood
clearing_after_expiry limit_repeated limit_changed limit_out_of_range limit_bad_timestamp limit_payload_nonzero limit_before_opening
request_repeated_after_limit advice_lost advice_repeated advice_late advice_before_request advice_changed advice_payload_nonzero
advice_bad_timestamp advice_stray answer_legs_differ late_request_answered answered_request_late""".split()
KINDS = {**dict(enumerate(NAMES, 1)), **fw.KINDS, **nw.OLDER, **nw.KINDS}
OFFERS = {12: 5, 13: 3, 15: 2, 22: 4, 25: 3, 26: 4, 27: 4, 28: 5, 30: 6, 31: 2, 38: 5, 40: 4, 49: 5, 50: 4, 60: 4, **fw.OFFERS, **nw.tw.OFFERS}
FIXED = {1: 'W9', 2: 'W4 W10', 3: 'W9', 4: 'W9', 5: 'W4', 6: 'W9', 7: 'W9', 8: 'W2', 9: 'W2', 10: 'W2', 11: 'W2', 12: 'W12', 13: 'W3', 17: 'W10', 18: 'W10',
         19: 'W14', 20: 'W10', 21: 'W4', 22: 'W5', 23: 'W3', 24: 'W3', 25: 'W3', 26: 'W3', 27: 'W3', 28: 'W3', 29: 'W4 W6', 30: 'W3', 31: 'W11', 32: 'W14',
         33: 'W8', 34: 'W4 W10 W17', 35: 'W17', 36: 'W17', 37: 'W17', 38: 'W12', 39: 'W11', 40: 'W5', 41: 'W4 W5', 42: 'W4 W5 W8 W18', 43: 'W8 W18',
         44: 'W4 W5 W18', 45: 'W9', 46: 'W4 W5 W6 W19', 47: 'W4 W10 W20', 48: 'W4 W10 W20', 49: 'W20', 50: 'W5', 51: 'W3', 52: 'W4 W5 W8 W20', 53: 'W4 W10',
         54: 'W16', 55: 'W4 W16 W21', 56: 'W4 W5', 57: 'W4 W21', 58: 'W21', 59: 'W3', 60: 'W5', 61: 'W4 W16 W21', 62: 'W9', 63: 'W9', 64: 'W9',
         16: 'W9 W40', 95: 'W28', 96: 'W28', 97: 'W28', 98: '', 102: 'W28', 104: 'W9', 105: 'W9',
         116: 'W40', 117: 'W31', 118: 'W40', 120: 'W9 W40', 122: 'W9 W31 W40', 123: 'W9 W31 W40', 194: 'W40', 195: 'W40', 196: 'W40', 197: 'W10 W40', 198: 'W40', 199: 'W40',
         200: 'W40', 201: 'W40', 202: 'W40'}


def targets(s, k):
    of, recs = s.of, s.recs
    amount = lambda i: u(recs[i], 24, 8)
    own = lambda i: u(recs[i], 16, 4)
    number = lambda i: u(recs[i], 68, 2)
    if k in (1, 13, 14, 15): return s.heads
    if k in (2, 12, 22): return sorted(s.asks + of[4])
    if k in (3, 4, 62): return s.asks
    if k == 5:
        lines = collections.defaultdict(list)
        for i in sorted(s.found + of[4]):
            lines[s.acc.get(i) or u(recs[i], 64, 4)].append(i)
        s.follows = {i: j for v in lines.values() for i, j in zip(v, v[1:]) if u(recs[j], 8, 8) > u(recs[i], 8, 8)}
        return sorted(s.follows)
    if k in (6, 7):
        last = {s.tick(i) - 1: i for i in s.asks}           # the last request of every window that has one
        return [i for t, i in sorted(last.items()) if k == 6 or recs[t + 1][22] == BARRIER and t != of['tick'][-1]]
    if k in (8, 11, 23, 24, 25, 26, 27, 28): return s.data
    if k == 9: return of['tick'][1:]
    if k in (10, 29): return of['barrier'][:-1]
    if k == 30: return sorted(of['tick'][1:] + of['barrier'][:-1])
    if k == 16: return s.found
    if k == 17: return [i for v in s.by.values() for i in v[1:]]
    if k == 18:
        n = lambda i: s.app[i] - s.P0 - (s.acc[i] - 1) * s.N
        return [i for i in s.found if n(i) + 31 < s.N and s.next_request(i) and n(s.next_request(i)) < n(i) + 16]
    if k == 19: return [i for i in s.found if s.app[i] in s.cleared]
    if k == 20: return [i for i in s.found if s.app[i] not in s.cleared and s.tick(i) - 1 != of['tick'][-1]]
    if k == 21: return of[4]
    if k == 31: return s.found
    if k == 32: return [i for i in of[4] if amount(i) + 100 <= MOST]
    if k == 33: return of[1]
    if k == 35: return [i for i in of[5] if any(j > i and own(j) == own(i) for j in of[5])]
    if k == 36: return [i for i in of[5] if number(i) + 16 <= 65_534]
    if k == 45: return [i for i in of[5] if number(i) + 43 <= 65_534]
    if k in (34, 37, 38, 39, 40, 41, 43): return of[5]
    if k in (42, 44): return [i for i in of[5] if not any(j < i and own(j) == own(i) for j in of[5])]
    if k == 46: return [i for i in of[4] if term(s, i) is not None and term(s, i) != of['tick'][-1]]
    if k in (47, 48, 49, 50, 51, 52): return of[6]
    if k == 53: return [i for i in of[6] if any(j < i for j in s.by[own(i)])]
    if k == 56: return [i for i in of[7] if s.cleared.get(own(i), -1) > i]
    if k == 61: return [i for i in of[7] if any(not s.late(j) for j in s.by[u(recs[i], 64, 4)])]
    if 54 <= k <= 60: return of[7]
    if k in (63, 64): return [i for i in s.asks if s.late(i) == (k == 63)]
    if k == 96: return [i for a in s.by for i in [j for j in s.is_[PROVEN] if s.acc[j] == a][1:]]
    if k == 99: return [i for i in s.is_[PROVEN] if amount(i) < MOST]
    if k == 102: return sorted(s.is_[PROVEN] + s.is_[CLAIMED])
    if k == 103: return s.found
    if k == 105: return s.is_[REFUSED]
    return s.is_[PROVEN]


def term(s, i):
    """The TICK that ends the term of the request that the clearing names, or None."""
    t = s.of['tick'].index(s.tick(s.at[u(s.recs[i], 68, 4)]) - 1)
    a_day = DAY // (s.p['P'] * 1000)
    t = -(-t // a_day) * a_day + s.p['hold'] * a_day
    return s.of['tick'][t] if t < len(s.of['tick']) else None


def moved(recs, where, legs, take=()):
    """The stream with these records put in front of position `where`, and the ones at `take` taken out."""
    out = []
    for i, r in enumerate(recs):
        if i == where:
            out += legs
        if i not in take:
            out.append(r)
    return out


def mutated(s, k, i, v, rng):
    """Kind k from 1 to 105 on the target at i with the drawn value v -> (records, what the table says that it breaks)."""
    p, recs, r, legs = s.p, list(s.recs), s.recs[i], s.legs(i)
    put, two = fw.put, lambda x: x.to_bytes(8, 'little', signed=x < 0)
    four = lambda x: x.to_bytes(4, 'little')
    says = set(FIXED.get(k, '').split())
    amounts = 0, -1, MOST + 1, 2**63 - 1, -2**63
    times = 0, s.end[0] - s.p['P'] * 1000 * NS - 1, s.end[1], 2**64 - 1

    def every(off, b, which=None):
        for j in legs if which is None else which:
            recs[j] = put(recs[j], off, b)
    other = lambda a: (lambda x: x if x < a else x + 1)(1 + rng.randrange(s.A - 1))
    j = rng.choice(legs)
    if k == 1: recs.insert(j + 1, recs[j])
    if k in (2, 34, 47, 55): recs = moved(recs, s.tick(i), [recs[q] for q in legs])
    if k == 3: del recs[j]
    if k == 4: recs[i:i + 2] = recs[i + 1], recs[i]
    if k == 5:
        o = s.follows[i]
        a, b = [recs[q] for q in legs], [recs[q] for q in s.legs(o)]
        recs = recs[:i] + b + recs[i + len(a):o] + a + recs[o + len(b):]
    if k == 6: recs = moved(recs, s.tick(i), [recs[i + 1]], [i + 1])
    if k == 7: recs = moved(recs, s.tick(i) + 1, [recs[i + 1]], [i + 1])
    if k in (8, 9, 10):
        q = j if k == 8 else i
        bit = rng.randrange(1023)
        bit += bit >= 352
        x = bytearray(recs[q])
        x[bit // 8] ^= 1 << bit % 8
        recs[q] = bytes(x)
    if k == 11: recs[i] = r[:40] + bytes(5) + r[45:]
    if k in (12, 38, 49): every(24, two((0, -1, 65_536, 2**63 - 1, -2**63)[v] if k == 49 else amounts[v]))
    if k == 13: recs[j] = put(recs[j], 20, ((0, 14, 65_535)[v]).to_bytes(2, 'little'))
    if k in (14, 15):
        c = u(recs[j], 20, 2)
        f, z = {2: (0, 1), 3: (0, 1), 4: (s.P0, s.A * s.N), 7: (s.P0, s.A * s.N), 5: (1 + s.A, s.A)}.get(c, (1, s.A))
        x = rng.randrange(s.slots - z)
        recs[j] = put(recs[j], 16, four((x if x < f else x + z) if k == 14 else (s.slots, 2**32 - 1)[v]))
        says = {'W9', 'W40'} if c in (2, 3) else {'W11'}
    if k == 16: recs[i] = put(r, 16, four(other(s.acc[i])))
    if k == 17: every(68, recs[s.by[s.acc[i]][s.by[s.acc[i]].index(i) - 1]][68:72])
    if k == 18: every(68, four(u(r, 68, 4) + 16 + rng.randrange(16)))
    if k == 19:
        every(32, recs[s.opening(other(s.acc[i]))][32:40])
        says = {'W14'} | ({'W28'} if result(s.res[i]) == PROVEN else set())
    if k == 20:
        q, t = s.res[i], s.tick(i)
        recs.insert(t, seal(r[:8] + recs[t - 1][8:16] + q[68:72] + b'\4\0' + r[22:32] + bytes(8) + r[40:64] + q[64:80] + bytes(48)))
    if k in (21, 57): recs = moved(recs, s.at[u(r, 68, 4)], [r], [i])
    if k in (22, 40, 50, 60): every(8, times[v].to_bytes(8, 'little'))
    if k in (23, 24, 25): recs[i] = put(r, 22, bytes([{23: 2, 24: 0xEE}.get(k) or (0, 0x7F, 0xFD)[v]]))
    if k == 26: recs[i] = put(r, *((44, b'\3'), (45, b'\1'), (46, b'\1'), (48 + rng.randrange(16), b'\1'))[v])
    if k == 27: recs[i] = put(r, 23, bytes([(0, 6, 0x7F, 0xA1)[v]]))
    if k == 28: recs[i] = put(r, 23, bytes([1 + v]))
    if k == 29: recs = moved(recs, s.tick(i), [r])
    if k == 30: recs[i] = put(r, *((16, b'\1'), (20, b'\1'), (24, b'\1'), (32, b'\1'), (23, b'\xa0'), (64, b'\1'))[v])
    if k == 31: every(78, ((0, u(r, 78, 2) % 65_535 + 1)[v]).to_bytes(2, 'little'))
    if k == 32: every(24, two(u(r, 24, 8) + 1 + rng.randrange(100)))
    if k == 33: del recs[i]
    if k == 35:
        o = next(q for q in s.of[5] if q > i and recs[q][16:20] == r[16:20])
        recs[i], recs[o] = put(r, 68, recs[o][68:70]), put(recs[o], 68, r[68:70])
    if k == 36: every(68, (u(r, 68, 2) + 1 + rng.randrange(16)).to_bytes(2, 'little'))
    if k == 37: every(68, b'\xff\xff')
    if k == 39: every(16, four(s.A + other(u(r, 64, 4))))
    if k == 41: recs = moved(recs, s.tick(i), [r], [i])
    if k == 42: recs = moved(recs, s.opening(u(r, 64, 4)), [r], [i])
    if k == 43: del recs[s.opening(u(r, 64, 4))]
    if k == 44: recs = moved(recs, s.of['barrier'][0] + 1, [r], [i])
    if k == 45: recs[i + 1:i + 1] = [put(put(r, 24, two(MOST)), 68, (u(r, 68, 2) + x).to_bytes(2, 'little')) for x in range(1, 44)]
    if k == 46: recs = moved(recs, term(s, i) + 1, [r], [i])
    if k == 48:
        x = 1 + rng.randrange(65_534)
        recs = moved(recs, s.tick(i), [put(r, 24, two(x if x < u(r, 24, 8) else x + 1))])
    if k == 51: every(64 + rng.randrange(64), b'\1')
    if k == 52: recs = moved(recs, s.opening(u(r, 16, 4)), [r], [i])
    if k == 53:
        q = max(q for q in s.by[u(r, 16, 4)] if q < i)
        recs = moved(recs, s.tick(i), recs[q:q + 2])
    if k == 54: del recs[i]
    if k == 56: recs = moved(recs, s.tick(s.cleared[u(r, 68, 4)]), [r], [i])
    if k == 58: every(24, two(2 if u(r, 24, 8) == 1 else 1))
    if k == 59: every(80 + rng.randrange(48), b'\1')
    if k == 61:
        q = next(q for q in s.by[u(r, 64, 4)] if not s.late(q))
        recs = moved(recs, s.tick(max(i, q)), [put(put(r, 16, four(s.app[q])), 68, four(s.app[q]))])
    if k == 62: recs[i + 1] = put(recs[i + 1], 80, four(0 if u(r, 80, 4) else 2**32 - 1))
    if k in (63, 64): recs[i + 2:i + 2] = [put(q, 80, four(0 if k == 63 else 2**32 - 1)) for q in recs[i:i + 2]]
    if k >= 95:
        # version 10's edit on the resolved legs; the fields that name the account are then put back
        old, q = [seal(x) for x in s.res[i:i + 2]], s.res[i]
        near = max([x for x in s.is_[PROVEN] if x < i and s.acc[x] == s.acc[i]], default=None)
        some = ([s.res[near], s.res[near + 1]] if k == 96 else []) + old
        want = [x for x, y in enumerate(some) if u(y, 20, 2) == 2]
        got = [j for j in range(1000) if j < 2]
        new = None
        for pick in got:                                    # the target that is ours
            one, total = fw.mutated(p, some, k, v, pick)
            if one[:len(some) - 2] == some[:-2] and one != some or k == 98:
                new = one[len(some) - 2:]
                break
        assert new and want, (k, i)
        recs[i:i + 2] = [seal(x[:16] + bytes(4) + x[20:64] + bytes(4) + r[68:72] + x[72:]) for x in new]
        shop = lambda x: (u(x, 72, 4), u(x, 76, 2))
        cleared, x = s.app[i] in s.cleared, recs[i]
        elsewhere = [shop(y)[1] for z, y in enumerate(s.recs) if y[22] == 1 and u(y, 20, 2) in (2, 4, 7) and z != i and shop(y)[0] == shop(x)[0]]
        if k == 99: says = {'W28'} | ({'W14'} if cleared else set())
        if k == 100: says = {'W28'} | ({'W14'} if cleared else set()) | ({'W13'} if elsewhere and elsewhere[0] != shop(x)[1] else set())
        if k == 101: says = ({'W14'} if cleared else set()) | ({'W13'} if elsewhere else set())
        if k == 103: says = {'W28'} if v < 6 else {'W3'}
    return recs, says


def later(s, k, i, v):
    """What the tables of 20.6 and 29.6 say of the kinds that have a condition: 119, 121 and 124."""
    r = s.recs[i]
    if k == 119:
        a, c = s.acc[i], nw.cls(r)
        nxt = nw.Digits(s.p).of[a - 1, 1 + c % 3]
        held = any(j < i and s.recs[j][32:40] == nxt.to_bytes(8, 'little') for j in s.of[12])
        return {'W28'} if held and r[85] & 1 and result(s.res[i]) == PROVEN else set() if held else {'W40'}
    used = any(j > i and s.recs[j][32:40] == r[32:40] for j in s.found) or any(j > i and s.recs[j][32:40] == r[32:40] for j in s.of[12])
    more = {'W40'} if used else set()
    return more | ({'W10', 'W31'} if k == 121 else {'W31'} | ({'W3'} if v in (4, 6) else set()))


def touched(s, k, i):
    """What an application touches, by the column of that name: messages by their first record, control records by themselves."""
    r, more = s.recs[i], []
    a = u(r, 64, 4)
    if k == 5: more = [s.follows[i]]
    if k == 17: more = [max(j for j in s.by[s.acc[i]] if j < i)]
    if k in (21, 57): more = [s.at[u(r, 68, 4)]]
    if k == 35: more = [next(q for q in s.of[5] if q > i and s.recs[q][16:20] == r[16:20])]
    if k in (42, 43): more = [s.opening(a)]
    if k == 52: more = [s.opening(u(r, 16, 4))]
    if k == 53: more = [max(j for j in s.by[u(r, 16, 4)] if j < i)]
    if k == 56: more = [s.cleared[u(r, 68, 4)]]
    if k == 61: more = [next(j for j in s.by[a] if not s.late(j))]
    head = lambda j: j - 1 if s.recs[j][22] == 1 and u(s.recs[j], 20, 2) == 3 else j
    return {head(j) for j in [i, *more]}


def together(seed=1):
    """Every kind once in one request under mutation seed 1, as `hostile-resolved` has them, with the draws of sections 3.1 and 8.2: the
    targets that are left for each kind, those that an application before it touched taken out."""
    s, left, seen = Stream(nw.resolved), {}, set()
    of = {k: targets(s, k) if k <= 105 else nw.targets_of(s.p, s.recs, k) for k in KINDS}
    where = {k: {i: touched(s, k, i) for i in v} for k, v in of.items()}
    for k in KINDS:
        free = [i for i in sorted(of[k]) if not where[k][i] & seen]
        left[k] = len(free)
        if free:
            seen |= where[k][free[nw.Draw(seed, 9, k, 0).below(len(free))]]
    low = sorted((n, k) for k, n in left.items())
    print('all', len(KINDS), 'kinds once in one request, mutation seed', seed, '- the fewest targets left for a kind', [(KINDS[k], n) for n, k in low[:6]])
    return low[0][0] > 0


def run(tries=40, kinds=()):
    s, rng, ok = Stream(nw.resolved), random.Random(21), True
    base = judge(s.p, s.par, s.recs, s.n)
    print('resolved breaks', sorted(base) or 'none', '- records', len(s.recs), 'requests', len(s.asks), 'that find their account', len(s.found))
    total = short = 0
    for k in kinds or KINDS:
        broke, named, wrong, n = collections.Counter(), collections.Counter(), 0, 0
        there = targets(s, k) if k <= 105 else None
        offers = OFFERS.get(k, 1)
        picks = range(max(tries, offers)) if there is None else [x for _ in range(-(-offers // max(1, len(there)))) for x in rng.sample(there, min(len(there), max(tries, offers)))]
        for t, i in enumerate(picks):
            v = t % offers
            if k <= 105:
                new, says = mutated(s, k, i, v, rng)
                size = len(there)
            else:
                new, size, i = nw.mutated(s.p, s.recs, k, i * 7, v)
                says = set(FIXED[k].split()) if k in FIXED else later(s, k, i, v)
                if t >= size:
                    break
            got = judge(s.p, s.par, new, s.n)
            broke.update(got or ['none'])
            named.update(says or ['none'])
            n += 1
            if not says <= got or k == 98 and got:
                wrong += 1
                if wrong < 3:
                    print('   kind', k, 'target', i, 'value', v, 'should break', sorted(says), 'breaks', sorted(got))
        total, short, ok = total + n, short + wrong, ok and n > 0 and not wrong
        print('kind', k, KINDS[k], '- targets', size, 'tried', n, '- named', dict(sorted(named.items())), '- broken', dict(sorted(broke.items())), '- short', wrong)
    print('kinds', len(kinds or KINDS), 'applications', total, 'that do not break what is named', short)
    return ok and not base


if __name__ == '__main__':
    if sys.argv[1:] == ['together']:
        sys.exit(not together())
    args = [int(x) for x in sys.argv[1:]]
    sys.exit(not run(args[0] if args else 40, args[1:]))
