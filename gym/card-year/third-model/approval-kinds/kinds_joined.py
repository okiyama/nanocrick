"""Version 13 beside every other version, on the two joined models (../joined/joined_a.py and joined_b.py).  Standard library only.

python3 kinds_joined.py     plays the 82 examples of approval-kinds-examples.md at versions 13, 17 and 20, each request with a chip, and from
                            version 15 on each payment at its place and no money held,
                            J1 to J3 at their own version, and the examples of versions 12, 17, 20 and 21 with version 13 below them"""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
for d in ('approval-parts', 'joined', '', 'front-of-path'):
    sys.path.insert(0, os.path.join(HERE, '..', d) if d else HERE)
import joined_a as J
import joined_b
u, seal = J.u, J.seal


def chip(rec):
    """A request without a presentation reads the chip."""
    r = bytearray(rec)
    if u(r, 20, 2) in (2, 3) and r[22] == 1 and r[84] == 0:
        r[84], r[85] = 1, 1
        r[88:96] = J.evidence_a.value(bytes(r))
        return seal(r)
    return bytes(rec)


class Played:
    """The model with the chip put into a request on its way, and taken out of what an example compares."""
    def __init__(self, make, at, par):
        """at: the version that plays an example of version 13."""
        par = {**par, 'R': at if par['R'] == 13 else par['R']}
        for name in ('ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS') if par['R'] < 13 else ():
            par.pop(name, None)
        object.__setattr__(self, 'm', make(par))
        object.__setattr__(self, 'egress', [])

    def push(self, rec):
        rec, n = bytes(rec), len(self.m.egress)
        self.m.push(chip(rec) if self.m.R >= 10 else rec)
        if len(self.m.egress) > n:
            self.egress.append(rec[:22] + b'\2' + rec[23:])

    def __getattr__(self, name):
        return getattr(self.m, name)

    def __setattr__(self, name, v):
        object.__setattr__(self, name, v) if name == 'egress' else setattr(self.m, name, v)


def with_chip(make, at=13):
    return lambda par: Played(make, at, par)


def beside(sec, make):
    """One of J1 to J3 -> (values compared, mismatches)"""
    import joined_cases as cases
    import kinds_examples as own
    head = re.search(r'^Run: (.*)$', sec, re.M)[1]
    par = {**own.BASE, 'F': 4, **{k: own.num(v) for k, v in re.findall(r'`(\w+) = ([\d,]+)`', head)}}
    if 'four ceilings' in head:
        par.update(cases.ENTRY_OFF)
    k, m, err, count = cases.Records(par), make(par), [], 0
    given, wanted = own.tables(sec)
    rows = [(k.g.START_NS - own.HOUR, k.open(0, 50_000, 28), 'dropped')]
    for at, what, out in given[1:]:
        slot, x = (int(own.num(v)) for v in re.search(r'slot (\d+), (?:issue.*limit )?([\d,]*\d)', what).groups())
        n = slot - k.g.P0
        if what.startswith('`CREDENTIAL`'):
            recs = [k.issue(0, 3, 4, 3, x)]
        elif what.startswith('`AUTH_'):
            card = 'virtual card' in what
            recs = [bytearray(r) for r in k.ask(0, n, x, cases.KEYED if card else cases.CHIP, 9_000 if 'answer_ms' in what else 0, 3 * card)]
            first = re.search(r'extending number (\d+)', what)
            for r in recs:
                r[97] = 2 if first else 1
                r[98:100] = int(first[1] if first else 0).to_bytes(2, 'little')
        else:
            recs = [k.advice(0, n, x) if what.startswith('`ADVICE`') else k.clear(0, n, x)]
        rows += [(own.when(at), r, out) for r in recs]
    want = {own.when(at): cell for at, cell in wanted[1:]}
    t, i = k.g.START_NS, 0
    while t <= max(want):
        while i < len(rows) and rows[i][0] < t:
            r = bytearray(rows[i][1])
            r[:16] = (1 + i).to_bytes(8, 'little') + rows[i][0].to_bytes(8, 'little')
            if u(r, 20, 2) in (2, 3) and r[85] & 1:
                r[88:96] = J.evidence_a.value(bytes(r))
            told = len(m.egress), len(m.dlq)
            m.push(seal(r))
            got = 'dead' if len(m.dlq) > told[1] else 'approved, emitted' if len(m.egress) > told[0] else 'dropped'
            count += 1
            if got != (rows[i][2] if u(r, 20, 2) != 3 else 'dropped'):
                err.append((i, got, rows[i][2]))
            i += 1
        m.push(own.A.TICK(t))
        for part in want.get(t, '').split('; '):
            for f, v in re.findall(r'`(\w+)` (−?[\d,]*\d)', part):
                h = int(part.split(':')[0].split()[1])
                kind = part.split()[0]
                o, w, s = J.F[kind]['byte38' if f == 'standin_count' else f]
                value = int.from_bytes(m.slot(h)[o:o + w], 'little', signed=bool(s))
                count += 1
                if value & (31 if f == 'standin_count' and m.R >= 17 else -1) != own.num(v):
                    err.append((t // own.HOUR % 24, h, f, value, v))
        t += own.HOUR
    return count, err


def main():
    import kinds_examples as own
    import joined_examples as pages
    from joined_check import FREE
    bad = 0
    for which, module in ('A', J), ('B', joined_b):
        make = lambda par: module.Model(**par)
        own.REFUSED.append(module.Refused)
        for at in 13, 17, 20:
            there = pages.placed(lambda par: FREE[which](**par)) if at >= 15 else make
            played = [(s.split(':')[0], *own.example(s, with_chip(there, at))) for s in own.sections()]
            bad += sum(bool(e) for *_, e in played)
            print('model %s, version %d: %d examples, %d values' % (which, at, len(played), sum(n for _, n, _ in played)), *[(s, e[:2]) for s, _, e in played if e])
        text = open(own.EXAMPLES, encoding='utf-8').read()
        for sec in re.findall(r'^## (J\d+:.*?)(?=^## |\Z)', text, re.M | re.S):
            n, err = beside(sec, make)
            bad += bool(err)
            print('model', which, sec.split(':')[0], n, 'values', *err)
        got = pages.play('tokens-examples.md', lambda par: make({**par, 'R': 13 if par['R'] == 12 else par['R']}))
        bad += any(g[2] for g in got)
        print('model %s, tokens-examples.md at version 13: %d played, %d values' % (which, len(got), sum(g[1] for g in got)), *[(g[0], g[2][:2]) for g in got if g[2]])
    return bad


if __name__ == '__main__':
    sys.exit(bool(main()))
