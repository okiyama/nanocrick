"""Plays the tables of entry-limits-waiting-examples.md: giving back to a virtual card with reversals and clearing in parts, for which
this tree has no rules yet.  One account, one virtual card, and the five rules of rules version 7 for an approval (confirm, post,
release, expire; flags are left out).  A row that says "step" gives the state, hold and posted of the approval named last.

python3 entry_waiting.py         every value of the tables
python3 entry_waiting.py raised  raises every value by one, one at a time: each is noticed"""
import datetime
import os
import re
import sys
PAGE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../docs/intent/gym/card-year/rules/entry-limits-waiting-examples.md')
LIMIT, TERM = 10_000, 7 * 24
PENDING, OPEN, CLEARED, _, EXPIRED, REVERSED = range(6)
num = lambda s: int(s.replace(',', '').replace('−', '-'))


class Approval:
    def __init__(self, x, taken):
        self.x, self.taken, self.state, self.hold, self.posted, self.parts, self.last, self.back, self.since = x, taken, PENDING, 0, 0, {}, False, 0, 0

    def step(self, hour):
        """-> what the virtual card gets back"""
        use = self.hold + self.posted
        if self.state == PENDING:
            self.state, self.hold, self.since = OPEN, self.x, hour
            use += self.x                                   # a confirmation moves nothing
        self.posted = sum(self.parts.values())
        if self.state == OPEN:
            self.hold = 0 if self.last else max(0, max(0, self.x - self.back) - self.posted)
            if not self.hold:
                self.state = CLEARED if self.posted else REVERSED
            elif hour % 24 == 0 and hour - self.since >= TERM:
                self.state, self.hold = EXPIRED, 0
        return use - self.hold - self.posted


def play(section):
    left, all_, hour, named, seen = LIMIT, {}, 0, None, []
    for when, what, *want in re.findall(r'^\| (\d+ Jan \d\d:\d\d) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \|$', section, re.M):
        d, clock = when.split(' Jan ')
        at = int(d) * 24 + int(clock[:2]) + int(clock[3:]) / 60
        while hour + 1 <= at:                               # the steps up to this row
            hour += 1
            left += sum(a.step(hour) for a in all_.values())
        kind, _, rest = what.partition(' ')
        if kind != 'step' and kind != 'declined':
            head, _, tail = rest.partition(': ')
            named = int(re.match(r'\d+', head)[0])
        if kind == 'approved':
            all_[named] = Approval(num(tail), 'itself' not in head)
            assert not all_[named].taken or num(tail) <= left
            left -= num(tail) * all_[named].taken
        elif kind == 'reversal':
            all_[named].back = max(all_[named].back, num(tail))
        elif kind == 'part':
            k, x, more = re.match(r'(\d+), ([\d,]+), (more|final)', tail).groups()
            all_[named].parts.setdefault(int(k), num(x))
            all_[named].last |= more == 'final'
        a = all_[named]
        seen.append((when, what, [left] + ([a.state, a.hold, a.posted] if kind == 'step' else []), [num(w) for w in want if w.strip()]))
    return seen


def wrong(section):
    return [row for row in play(section) if row[2] != row[3]]


def main(cmd):
    text = open(PAGE, encoding='utf-8').read()
    sections = re.split(r'^## (?=W\d+\.)', text, flags=re.M)[1:]
    if cmd == 'raised':
        n, silent = 0, []
        for s in sections:
            for g in re.finditer(r'(?<=\| )−?[\d,]+(?= \|)', s):
                n += 1
                if not wrong(s[:g.start()] + str(num(g[0]) + 1).replace('-', '−') + s[g.end():]):
                    silent.append((s[:4], g[0]))
        print(n, 'values raised by one;', len(silent), 'not noticed', silent)
        return not silent
    bad = [(s[:3], *w) for s in sections for w in wrong(s)]
    print(len(sections), 'examples,', sum(len(r[3]) for s in sections for r in play(s)), 'values;', len(bad), 'differ', *bad, sep=' ')
    return not bad


if __name__ == '__main__':
    sys.exit(not main((sys.argv[1:] or [''])[0]))
