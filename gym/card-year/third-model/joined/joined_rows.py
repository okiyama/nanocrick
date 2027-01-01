"""The examples of versions-together-examples.md, in which rules of several versions meet, read from the tables of that page.

python3 joined_rows.py            both models, each example at its own version; W, T and U at the later versions as well
python3 joined_rows.py raised     every stated value raised by one, one at a time, on each model: each is noticed"""
import re
import sys
import joined_a
import joined_b
import joined_cases as c
from joined_cases import DEAD, DROPPED, EMITTED, MOST, NEVER

PAGE = c.os.path.join(c.HERE, '../../../../docs/intent/gym/card-year/rules/versions-together-examples.md')
COMMON = dict(N=20, F=4, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100)
ENTRIES = {None: c.CHIP, 'contactless': c.CONTACTLESS, 'keyed': c.KEYED, 'online': c.ONLINE}
KINDS = {'reusable': 4, 'single use': 5}
OUTCOMES = {'dropped': DROPPED, '**emitted**': EMITTED, 'refused': DEAD}
num = lambda s: int(s.replace(',', '').replace('−', '-'))


def reader(cell):
    """The record or the two legs of a row: a function of the Records of the run."""
    n = r'([\d,]+)'
    if m := re.fullmatch(f'`ACCOUNT_OPEN` account 0, limit {n}, cycle day {n}(?:, rate {n})?', cell):
        return lambda k: k.open(0, num(m[1]), num(m[2]), num(m[3] or '0'))
    if m := re.fullmatch(f'`CREDENTIAL` account 0, issue virtual card, (reusable|single use), {n}, last month {n}', cell):
        return lambda k: k.issue(0, 3, KINDS[m[1]], num(m[3]), num(m[2]))
    if m := re.fullmatch(f'`(CLEARING|ADVICE|REVERSAL|LATE_ANSWER)` account 0, request {n}, {n}(?:, part {n}, `more` ([01]))?', cell):
        assert (m[1] == 'CLEARING') == (m[4] is not None), cell
        act = {'CLEARING': 'clear', 'ADVICE': 'advice', 'REVERSAL': 'reversal', 'LATE_ANSWER': 'late'}[m[1]]
        more = (num(m[4]), num(m[5])) if m[4] else ()
        return lambda k: getattr(k, act)(0, num(m[2]), num(m[3]), *more)
    if m := re.fullmatch(f'`REFUND` account 0, refund {n} of request {n}, {n}', cell):
        return lambda k: k.refund(0, num(m[1]), num(m[2]), num(m[3]))
    if m := re.fullmatch(f'`REFUND` account 0, refund {n} of no request, {n}', cell):
        return lambda k: k.refund(0, num(m[1]), None, num(m[2]))
    if m := re.fullmatch(f'`RATE_OFFER` account 0, (?:promotional at {n}|deferred), least {n}, window {n}, further {n}', cell):
        return lambda k: k.offer(0, 1 if m[1] else 2, num(m[1] or '0'), *(num(m[i]) for i in (2, 3, 4)))
    if m := re.fullmatch(f'`DISPUTE_CLAIM` account 0, dispute {n} about request {n}, {n}, posted on (1|2|5|10) January, statement ([01])(?:, reason ([1-4]))?', cell):
        return lambda k: k.claim(0, num(m[1]), num(m[2]), num(m[3]), num(m[4]), num(m[5]), reason=num(m[6] or '3'))
    if m := re.fullmatch(f'`DISPUTE_VERDICT` account 0, dispute {n}, (for|against) the cardholder, {n}', cell):
        return lambda k: k.verdict(0, num(m[1]), num(m[3]), 1 + (m[2] == 'against'))
    if m := re.fullmatch(f'`PAYMENT` account 0, payment {n}, {n}', cell):
        return lambda k: k.pay(0, num(m[1]), num(m[2]))
    if m := re.fullmatch(f'`PAYMENT_RETURN` account 0, payment {n}, {n} of (\\d+ \\w+ \\d+:\\d+)', cell):
        return lambda k: k.bounce(0, num(m[1]), num(m[2]), m[3])
    if m := re.fullmatch('`PAYOUT_REQUEST` account 0', cell):
        return lambda k: k.ask_payout(0)
    if m := re.fullmatch(f'`REFUND_TAKE_BACK` account 0, refund {n}, {n}, reason ([123])', cell):
        return lambda k: k.take_back(0, num(m[1]), num(m[2]), num(m[3]))
    m = re.fullmatch(f'request: account 0, request {n}, {n}(?:, (estimate)|, extends request {n})?(?:, `answer_ms` (never|{n}))?(?:, (contactless|keyed|online))?'
                     '(?:, (first token|virtual card|by the card itself; its `AUTH_RECORD` by the virtual card))?( with a wrong value)?', cell)
    ms = 0 if not m[5] else NEVER if m[5] == 'never' else num(m[5])
    mark = (1, 0) if m[3] else (2, num(m[4])) if m[4] else (0, 0)
    cls = {None: 0, 'first token': 1, 'virtual card': 3}.get(m[8])

    def ask(k):
        made = lambda cls: k.ask(0, num(m[1]), num(m[2]), ENTRIES[m[7]], ms, cls, wrong=bool(m[9]), mark=mark)
        return made(cls) if cls is not None else [made(0)[0], made(3)[1]]
    return ask


def state(cell, g):
    """{(kind, account, field, number): value} of a row of state."""
    out = {}
    for part in cell.split('; '):
        head, rest = part.split(': ', 1)
        kind, h = head.split()
        n = int(h) - {'STATEMENT': g.S0, 'APPROVAL': g.P0, 'REFUND': g.Q0, 'DISPUTE': g.D0, 'PAYOUT': g.Y0, 'PAYMENT': g.M0, 'OFFER': g.O0, 'OFFER_STATEMENT': g.Z0}.get(kind, int(h))
        pairs = re.findall(r'`(\w+)` (?:`(0x[0-9a-f]+)`|(−?[\d,]*\d))', rest)
        assert ', '.join('`%s` %s' % (f, '`%s`' % x if x else v) for f, x, v in pairs) == rest and kind == g.kind(int(h)), cell
        out.update({(kind, 0, f, n): int(x, 16) if x else num(v) for f, x, v in pairs})
    return out


def cases(R=0):
    """{name: case}, each at its own version; those of at least N = 20 at version R where that is given."""
    text, out, common = open(PAGE, encoding='utf-8').read(), {}, {}
    for sec in re.split(r'^## ', text, flags=re.M)[1:]:
        for ex in re.split(r'^### ', sec, flags=re.M)[1:]:
            name = ex.split('. ')[0]
            if not re.fullmatch(r'[MWTUX]\d+|(CD|PB|RO|OA)\d+', name):
                continue
            run = re.search(r'^Run: (.*)$', ex, re.M)
            par = {} if run else dict(COMMON)
            par.update({k: num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', run[1] if run else re.search(r'The run has (`R = \d+`)', sec)[1])})
            if R and not run:
                par['R'] = R
            gap = re.search(r'No TICK after (.*?\d\d:\d\d) and before (.*?\d\d:\d\d)\.', run[1]) if run else None
            g, rows, legs = c.Geometry(**{**c.RUN, **par}), [], None
            for when, what, outcome in re.findall(r'^\| (\**\d+ \w{3} [\d:]+\**) \| (.*?) \| (.*) \|$', ex, re.M):
                when = when.strip('*')
                if what == '**state**':
                    rows.append((when, state(outcome, g)))
                else:
                    asks = what.startswith('request')
                    rows.append((when, reader(what), OUTCOMES[outcome], *[DEAD if outcome == 'refused' else DROPPED] * asks))
            out[name] = (par, gap and gap.groups(), rows)
    assert len(out) == 79, sorted(out)
    return out


def main(cmd=''):
    makes = [('A', lambda p: joined_a.Model(**p)), ('B', lambda p: joined_b.Model(**p))]
    bad = 0
    if cmd == 'raised':
        for which, make in makes:
            n, silent = 0, []
            for name, (par, quiet, rows) in cases().items():
                for i, row in enumerate(rows):
                    for key, v in row[1].items() if isinstance(row[1], dict) else ():
                        n += 1
                        if not c.play(make, (par, quiet, rows[:i] + [(row[0], {**row[1], key: v + 1})] + rows[i + 1:]))[1]:
                            silent.append((name, row[0], key))
            bad += len(silent)
            print('model', which, n, 'values raised by one;', len(silent), 'not noticed', silent)
        return not bad
    for R in 0, 18, 20, 21:
        for which, make in makes:
            got = {name: c.play(make, case) for name, case in cases(R).items() if not R or 'N' in case[0] and (R > 18 or name[0] in 'TU')}
            wrong = [(name, *e) for name, (_, err) in got.items() for e in err]
            print('at their own version' if not R else 'version %d' % R, 'model', which, len(got), 'examples,', sum(n for n, _ in got.values()), 'values;', len(wrong), 'differ')
            for w in wrong[:12]:
                print('   ', *w)
            bad += len(wrong)
    return not bad


if __name__ == '__main__':
    sys.exit(not main(*sys.argv[1:]))
