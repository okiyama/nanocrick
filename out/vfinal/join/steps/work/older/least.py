"""The misreadings of joined_misread.py that no worked example of their own version notices, each with the example of versions-together-examples.md
that does.

python3 joined_least.py     each example on both joined models, and on the model with its misreading, which has to differ"""
import sys
import joined_a
import joined_b
import joined_misread as misread
import joined_rows
from joined_cases import play

LEAST = {
    'the first part ends every approval by the network': 'M1', 'a reversal that waited for the advice ends the approval': 'M2',
    'a purchase charged before its advice bears no interest': 'M3', 'the refund comes off the money of the step first': 'M4',
    'no-approval counts as not posted': 'M5', 'a bad token marks the block': 'M6', 'the block is compared after reversals': 'M7',
    'a late yes uses points': 'M8', 'a reversal is not given back': 'W01'}


def main():
    ok, plants, cases = True, {p[0]: p for p in misread.A}, joined_rows.cases()
    for name, example in LEAST.items():
        n = {w: play(lambda par, m=m: m.Model(**par), cases[example]) for w, m in (('A', joined_a), ('B', joined_b))}
        make = misread.planted('A', plants[name][3:])
        wrong = play(make, cases[example])[1]
        ok &= not any(bad for _, bad in n.values()) and bool(wrong)
        print('%s: %s\n  A and B: %d values, %d differ; with the misreading:' % (example, name, n['A'][0], sum(len(b) for _, b in n.values())))
        for what, _, got, _, want in wrong:
            print('    %s: %s, not %s' % (' '.join(map(str, what[1:])), got, want))
        print('  noticed by:', ', '.join(k for k, c in cases.items() if play(make, c)[1]), flush=True)
    return ok


if __name__ == '__main__':
    sys.exit(not main())
