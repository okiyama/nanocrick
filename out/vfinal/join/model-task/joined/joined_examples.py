"""Plays the worked examples of every version from 4 to 7 on a joined model: played(make) -> {file: [(example, values, mismatches)]}.

The readers are the authors'. That of the examples of version 7 (../approval-parts/parts_examples.py) knows no answer time, no
ADVICE, no answer of the network and no version 6. It is loaded here once more, with the builders of joined_a.py, the four stand-in
parameters and the places of its text below read for these; each place has to stand there once."""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('approval-parts', 'year-change', 'stand-in', 'mid-year-rule')]
import change_examples as year
import joined_a as A
import joined_b as B
import limit_examples as limit
import standin_examples as standin

STANDIN = dict(STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5)
READ = [("answers[u(r, 68, 4)] = 1 if out.startswith('approved') else",    # an approval by the network has code 6
         "answers[u(r, 68, 4)] = 6 if out == 'approved by the network, emitted' else 1 if out.startswith('approved') else"),
        ("            if num(r) == 6:\n                continue                                    # these models have no version 6\n", ""),
        ("    for sec in alone():\n", "    for sec in with_standin():\n"),  # raised(): parts_check.py raises the numbers of the others
        ("cells >= 3 and '|---'", "cells >= 2 and '|---'"),                  # the slot too
        ("(dead-lettered, reason|declined, code) $", "(dead-lettered, reason|declined, code|declined by the network, code) $")]
RULED = 'P24', 'B19'


def reader():
    """parts_examples.py, for models that have stand-in."""
    path = os.path.join(HERE, '..', 'approval-parts', 'parts_examples.py')
    text = open(path, encoding='utf-8').read()
    for old, new in READ:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    mod = type(sys)('parts_examples_joined')
    mod.__file__ = path
    exec(compile(text, path, 'exec'), mod.__dict__)
    without = mod.record

    def record(cell, t):
        if cell.startswith('`ADVICE`'):
            slot, x = re.fullmatch(r'`ADVICE`: slot (\d+), ([\d,]+)', cell).groups()
            return [A.ADVICE(1, int(slot), mod.num(x), t)]
        late = re.fullmatch(r'`AUTH_DECIDE`, then `AUTH_RECORD`, `answer_ms` (never|[\d,]+): slot (\d+), ([\d,]+)', cell)
        if late:
            ms, slot, x = late.groups()
            ms = A.NEVER if ms == 'never' else mod.num(ms)
            return [leg(1, int(slot), mod.num(x), t, answer_ms=ms) for leg in (A.DECIDE, A.RECORD)]
        assert 'answer_ms' not in cell, cell
        return without(cell, t)
    mod.record, mod.A, mod.with_standin = record, A, lambda: [s for s in mod.sections() if s.split(':')[0] in RULED]
    mod.BASE.update(STANDIN)
    mod.refusals(B)
    return mod


parts = reader()


def ruled():
    """The two examples in which a part and a reversal come before the advice."""
    return parts.with_standin()


def broken(sec, make):
    return bool(parts.example(sec, make)[1])


def played(make):
    first = ruled()
    out = {'approval-parts-examples.md': [(s.split(':')[0], *parts.example(s, make)) for s in first + [s for s in parts.sections() if s not in first]],
           'stand-in-examples.md': [(s.split('.')[0], *standin.example(s, make)) for s in standin.sections()],
           'year-change-examples.md': [(s.split('.')[0], *year.example(s, make)) for s in year.sections()],
           'mid-year-rule-examples.md': [(s.split(':')[0], *limit.example(s, make)) for s in limit.sections()]
           + [('Y3, Y13, Y14', *limit.year(make)), ('sentences', *limit.prose(make))]}
    stated = {'stand-in-examples.md': standin.VALUES, 'year-change-examples.md': year.VALUES}
    for name, values in stated.items():
        got = {n: c for n, c, _ in out[name]}
        if got != values:
            out[name].append(('the number of values', 0, sorted(set(got.items()) ^ set(values.items()))))
    return out
