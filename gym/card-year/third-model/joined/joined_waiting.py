"""The examples that wait for a model with every rule: W01 to W11 of entry-limits-waiting-examples.md, whose page is read, and T1 to T14 and
U1 of stand-in-complete-examples-waiting.md, whose cells are sentences and stand here as rows.

python3 joined_waiting.py          both models, at the page's own version and at version 21 as well
python3 joined_waiting.py rows     the tables in the form of the examples of the two pages, and then the comparison: a value is right in the
                                   tables when nothing differs
python3 joined_waiting.py raised   every stated value raised by one, one at a time: each is noticed"""
import re
import sys
import joined_a
import joined_b
import joined_cases as c
from joined_cases import CHIP, DEAD, DROPPED, EMITTED, MOST, NEVER

RULES = c.os.path.join(c.HERE, '../../../../docs/intent/gym/card-year/rules')
COMMON = dict(HOLD_DAYS=7, STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100,
              N=20, DAYS=31, STANDIN_DAY2_SUM=75_000, STANDIN_DAY3_SUM=75_000, STANDIN_DAY4_SUM=75_000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
TWENTY = dict(ENTRY_MAX_SWIPED=50_000, ENTRY_MAX_KEYED=20_000, ENTRY_MAX_ON_FILE=100_000, ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100)
FIELDS = 'state', 'hold', 'posted'
num = lambda s: int(s.replace(',', '').replace('−', '-'))
ONLINE = 6, 0


def tables():
    """W01 to W11 as cases: {name: [(time, record or None, outcomes, state)]}"""
    text = open(c.os.path.join(RULES, 'entry-limits-waiting-examples.md'), encoding='utf-8').read()
    out = {}
    for sec in re.split(r'^## (?=W\d+\.)', text, flags=re.M)[1:]:
        single, rows, named = 'single use' in sec, [], 0
        rows.append(('31 Dec 23:00', lambda k: k.open(0, 1_000_000, 15), DROPPED))
        rows.append(('31 Dec 23:00', lambda k, kind=4 + single: k.issue(0, 3, kind, 3, 10_000), DROPPED))
        for when, what, left, *rest in re.findall(r'^\| (\d+ Jan \d\d:\d\d) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \|$', sec, re.M):
            kind, _, tail = what.partition(' ')
            if kind == 'declined':
                x = num(tail.split(': ')[1])
                named += 1
                rows.append((when, lambda k, n=named, x=x: k.ask(0, n, x, ONLINE, cls=3), DROPPED, DROPPED))
                rows.append((when, {('AUTH', 0, 'decision_log'): 9}))  # the step before took the entry of request 0
            elif kind != 'step':
                head, _, x = tail.partition(': ')
                named = int(re.match(r'\d+', head)[0])
                if kind == 'approved' and 'itself' in head:
                    rows.append((when, lambda k, n=named, x=num(x): [k.ask(0, n, x, ONLINE)[0], k.ask(0, n, x, ONLINE, cls=3)[1]], EMITTED, DROPPED))
                elif kind == 'approved':
                    rows.append((when, lambda k, n=named, x=num(x): k.ask(0, n, x, ONLINE, cls=3), EMITTED, DROPPED))
                elif kind == 'reversal':
                    rows.append((when, lambda k, n=named, x=num(x): k.reversal(0, n, x), DROPPED))
                else:
                    p, x, more = re.match(r'(\d+), ([\d,]+), (more|final)', x).groups()
                    rows.append((when, lambda k, n=named, p=int(p), x=num(x), more=more == 'more': k.clear(0, n, x, p, int(more)), DROPPED))
            state = {('AUTH', 0, 'card_left'): num(left)}
            if kind == 'step':
                state.update({('APPROVAL', 0, f, named): num(v) for f, v in zip(FIELDS, rest)})
            rows.append((when, state))
        out[sec[:3]] = rows
    return out


X, T0 = 20_000, '1 Jan 09:30'
ask = lambda n=0, x=X, ms=0, **k: lambda r: r.ask(0, n, x, ms=ms, **k)
back = lambda n=0, x=X: lambda r: r.reversal(0, n, x)
report = lambda n=0, x=X: lambda r: r.advice(0, n, x)
late = lambda n=0, x=X: lambda r: r.late(0, n, x)
P = lambda n=0, **f: {('APPROVAL', 0, k, n): v for k, v in f.items()}
S = lambda **f: {('AUTH', 0, k): v for k, v in f.items()}
G = lambda **f: {('LEDGER', 0, k): v for k, v in f.items()}
W = lambda **f: {('WORLD', 0, k): v for k, v in f.items()}
SECOND = lambda day, h, m=0: (c.ns('%d Jan %02d:%02d' % (day, h, m)) - c.ns('1 Jan 00:00')) // 10**9 + 86_400
JAN = lambda day: '%d Jan ' % day
OPENED = ('31 Dec 23:00', lambda k: k.open(0, 50_000, 15), DROPPED)
YES, NET, NO = (EMITTED, DROPPED), (EMITTED, DROPPED), (DROPPED, DROPPED)
FREED = {**P(state=5, response=1, legs=33, hold=0, settled_s=122_400, posted=0), **S(open_to_buy=50_000), **G(confirmed_holds=0)}
T = {
    'T1': [OPENED, (T0, ask(), *YES), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 10:00', FREED)],
    'T2': [OPENED, (T0, ask(), *YES), ('1 Jan 10:00', {**P(state=1, hold=X), **S(open_to_buy=30_000)}), ('1 Jan 10:20', back(), DROPPED),
           ('1 Jan 11:00', {**P(state=5, legs=33, hold=0, settled_s=126_000), **S(open_to_buy=50_000)})],
    'T3': [OPENED, (T0, back(), DROPPED), ('1 Jan 09:31', ask(), *YES), ('1 Jan 10:00', FREED)],
    'T4': [OPENED, (T0, ask(), *YES), ('8 Jan 23:00', {**P(state=1, hold=X), **S(open_to_buy=30_000)}), ('9 Jan 00:00', {**P(state=4, hold=0), **S(open_to_buy=50_000)})],
    'T5': [OPENED, (T0, ask(), *YES), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 10:00', FREED), ('3 Jan 12:20', lambda k: k.clear(0, 0, X), DROPPED),
           ('3 Jan 13:00', {**P(state=5, posted=X, flags=6), **G(posted_balance=X), **S(open_to_buy=30_000)})],
    'T6': [OPENED, (T0, ask(x=60_000), *NO), ('1 Jan 09:30:40', back(x=60_000), DROPPED), ('1 Jan 10:00', {**P(state=3, response=2, hold=0), **S(open_to_buy=50_000)})],
    'T7': [OPENED, (T0, ask(ms=NEVER), *NET), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 10:00', {**P(state=0, response=6, legs=33, hold=0), **S(open_to_buy=50_000)}),
           ('1 Jan 10:30', report(), DROPPED), ('1 Jan 11:00', {**P(state=5, legs=37, hold=0, flags=0), **S(open_to_buy=50_000, standin_count=1, standin_sum=X)})],
    'T8': [OPENED, (T0, ask(ms=NEVER), *NET), ('1 Jan 10:30', report(), DROPPED), ('1 Jan 11:00', {**P(state=1, response=6, hold=X), **S(open_to_buy=30_000)}),
           ('1 Jan 11:20', back(), DROPPED), ('1 Jan 12:00', {**P(state=5, response=6, hold=0), **S(open_to_buy=50_000)})],
    'T9': [OPENED, (T0, ask(ms=9_000), *NET), ('1 Jan 09:30:09', late(), DROPPED), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 09:40', ask(1, 40_000), *NO),
           ('1 Jan 09:40', S(decision_log=0x2C, holds_window=X)), ('1 Jan 10:00', {**P(state=5, response=12, hold=0), **S(open_to_buy=50_000), **W(recon_breaks=0)})],
    'T10': [OPENED, (T0, ask(x=20_001, ms=NEVER), *NO), ('1 Jan 09:30:40', back(x=20_001), DROPPED), ('1 Jan 10:00', {**P(state=3, response=7, hold=0), **S(open_to_buy=50_000)})],
    'T11': [OPENED, (T0, ask(ms=NEVER), *NET), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 12:30', ask(1, 100), *YES),
            ('2 Jan 00:00', {**P(state=0, flags=32), **W(standin_breaks=1), **S(standin_block=0)}), ('2 Jan 09:30', report(), DROPPED),
            ('2 Jan 10:00', {**P(state=5, flags=32, hold=0), **W(standin_breaks=1), **S(open_to_buy=49_900)})],
    'T12': [OPENED, *((T0, ask(n, 100), *YES) for n in range(16)), ('1 Jan 09:31', ask(16, 100, 9_000), *NO), ('1 Jan 09:31:40', back(16, 100), DROPPED),
            ('1 Jan 10:00', {**P(16, state=3, response=15, hold=0), **S(standin_block=1)}), ('5 Jan 00:00', {**W(standin_breaks=1), **S(standin_block=0), **P(16, state=3, flags=0)})],
    'T13': [OPENED, (T0, ask(ms=NEVER), *NET), ('1 Jan 09:30:40', back(), DROPPED), ('1 Jan 09:35', ask(1, ms=NEVER), *NET), ('1 Jan 09:35', S(standin_count=2, standin_sum=40_000)),
            ('1 Jan 10:30', lambda k: [k.advice(0, 0, X), k.advice(0, 1, X)], DROPPED, DROPPED),
            ('1 Jan 11:00', {**P(0, state=5, hold=0), **P(1, state=1, hold=X), **S(open_to_buy=30_000, standin_count=2, standin_sum=40_000)})],
    'T14': [OPENED, (T0, ask(ms=NEVER), *NET), ('5 Jan 00:00', {**P(state=0, response=6, flags=32, hold=0), **W(standin_breaks=1), **S(standin_block=0, open_to_buy=50_000)}),
            ('20 Jan 00:00', {**P(state=0, flags=32, hold=0), **S(open_to_buy=50_000)})],
    'U1': [OPENED, (T0, ask(ms=9_000, wrong=True), DEAD, DEAD), ('1 Jan 09:30:09', late(), DROPPED),
           ('1 Jan 09:30:09', S(decision_log=0, standin_count=0, standin_sum=0, standin_block=0, network_next=0, window_next=0, holds_window=0)),
           ('1 Jan 10:00', {**P(state=0, response=0, legs=0, hold=0), **S(open_to_buy=50_000)}),
           ('1 Jan 10:30', ask(), *YES), ('1 Jan 11:00', {**P(state=1, response=1, hold=X), **S(open_to_buy=30_000)})],
}


def cases(R):
    out = {n: ({**COMMON, **TWENTY, 'R': max(R, 20)}, None, rows) for n, rows in tables().items()}
    out.update({n: ({**COMMON, **(TWENTY if R >= 20 else {}), 'R': R}, None, rows) for n, rows in T.items()})
    return out


WORDS = {   # category_code: how a row names the record
    1: 'ACCOUNT_OPEN', 4: 'CLEARING', 7: 'ADVICE', 8: 'REVERSAL', 11: 'REFUND', 12: 'CREDENTIAL', 17: 'LATE_ANSWER'}


def said(r, legs, at):
    """The record of a row in the words of the pages, from its bytes."""
    code, x = r[20], int.from_bytes(r[24:32], 'little')
    n = (int.from_bytes(r[68:72], 'little') - at.P0) % at.N
    amount = format(x, ',')
    if code == 1:
        return '`ACCOUNT_OPEN` account 0, limit %s, cycle day %d' % (amount, r[64])
    if code == 12:
        return '`CREDENTIAL` account 0, issue virtual card, %s, %s, last month %d' % ('single use' if r[65] == 5 else 'reusable', amount, r[66])
    if code == 4:
        return '`CLEARING` account 0, request %d, %s, part %d, `more` %d' % (n, amount, r[80], r[81])
    if code == 11:
        return '`REFUND` account 0, refund %d of request %d, %s' % (int.from_bytes(r[16:20], 'little') - at.Q0, n, amount)
    if code not in (2, 3):
        return '`%s` account 0, request %d, %s' % (WORDS[code], n, amount)
    number = 'first token' if legs[0][32:40] == joined_a.number(1, 1, 0).to_bytes(8, 'little') else 'virtual card'
    ms, cls = int.from_bytes(r[80:84], 'little'), [any(q[32:40]) for q in legs]
    return 'request: account 0, request %d, %s' % (n, amount) + (', `answer_ms` ' + ('never' if ms == NEVER else format(ms, ',')) if ms else '') \
        + ({2: ', contactless', 4: ', keyed', 6: ', online'}.get(r[84], '')) + (', ' + number if all(cls) else ', by the card itself; its `AUTH_RECORD` by the virtual card' if any(cls) else '') \
        + (' with a wrong value' if r[84] == 1 and legs[0][88:96] != c.evidence_a.value(legs[0]) else '')


def printed(cases):
    kinds = dict(AUTH=lambda g, n: 1, LEDGER=lambda g, n: g.L0, APPROVAL=lambda g, n: g.P0 + n, WORLD=lambda g, n: 0, REFUND=lambda g, n: g.Q0 + n)
    for name, (par, _, rows) in cases.items():
        k = c.Records({**c.RUN, **par})
        print('\n### %s\n\n| When | Record | Outcome |\n|---|---|---|' % name)
        for when, what, *out in rows:
            if isinstance(what, dict):
                cells = {}
                for (kind, _, f, *n), v in what.items():
                    v = hex(v) if f == 'decision_log' else format(v, ',').replace('-', '−')
                    cells.setdefault('%s %d' % (kind, kinds[kind](k.g, *(n or [0]))), []).append('`%s` %s' % (f, '`%s`' % v if '0x' in v else v))
                print('| **%s** | **state** | %s |' % (when, '; '.join('%s: %s' % (h, ', '.join(v)) for h, v in cells.items())))
                continue
            recs = what(k)
            recs = [recs] if isinstance(recs, bytes) else recs
            for r in recs if recs[0][20] == 7 else recs[:1]:
                print('| %s | %s | %s |' % (when, said(r, recs, k.g), {DROPPED: 'dropped', EMITTED: '**emitted**', DEAD: 'refused'}[out[0]]))


def main(cmd=''):
    makes = [('A', lambda p: joined_a.Model(**p)), ('B', lambda p: joined_b.Model(**p))]
    if cmd == 'rows':
        return printed(cases(17)) is None and main()
    if cmd == 'raised':
        n, silent = 0, []
        for name, (par, quiet, rows) in cases(17).items():
            for i, row in enumerate(rows):
                for key, v in row[1].items() if isinstance(row[1], dict) else ():
                    n += 1
                    changed = rows[:i] + [(row[0], {**row[1], key: v + 1})] + rows[i + 1:]
                    if not c.play(makes[0][1], (par, quiet, changed))[1]:
                        silent.append((name, row[0], key))
        print(n, 'values raised by one;', len(silent), 'not noticed', silent)
        return not silent
    bad = 0
    for R in (17, 20, 21):
        for which, make in makes:
            got = {name: c.play(make, case) for name, case in cases(R).items()}
            wrong = [(name, *e) for name, (_, err) in got.items() for e in err]
            print('version', R, 'model', which, len(got), 'examples,', sum(n for n, _ in got.values()), 'values;', len(wrong), 'differ')
            for w in wrong[:12]:
                print('   ', *w)
            bad += len(wrong)
    return not bad


if __name__ == '__main__':
    sys.exit(not main(*sys.argv[1:]))
