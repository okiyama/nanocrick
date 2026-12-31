"""The smallest streams found for misreadings of joined_misread.py that no worked example notices, each worked by hand from the text first.

python3 joined_least.py     each on both joined models, and on the model with its misreading, which has to differ
python3 joined_least.py rows     their tables in the form of the examples
Amounts in cents; interest sums in cent days."""
import sys
import joined_a
import joined_b
import joined_misread as misread
import joined_waiting
from joined_cases import CONTACTLESS, DROPPED, EMITTED, KEYED, NEVER, ONLINE, play

A0, P, L = ('AUTH', 0), lambda f, n=0: ('APPROVAL', 0, f, n), lambda f: ('LEDGER', 0, f)
opened = ('31 Dec 23:00', lambda k: k.open(0, 100_000, 15), DROPPED)
late = lambda t, n, x, **more: (t, lambda k: k.ask(0, n, x, ms=NEVER, **more), EMITTED)
part = lambda t, n, x, no=0, more=1: (t, lambda k: k.clear(0, n, x, no, more), DROPPED)
advice = lambda t, n, x: (t, lambda k: k.advice(0, n, x), DROPPED)
reversal = lambda t, n, x: (t, lambda k: k.reversal(0, n, x), DROPPED)

LEAST = {   # the misreading: (sentence and working, case)
    'the first part ends every approval by the network': (
        'LIFE-086: 20,000 advised, a part of 12,000 that is not the last: 8,000 stay held, and 100,000 - 12,000 - 8,000 = 80,000 are left',
        (dict(R=7), None, [opened, late('1 Jan 09:30', 0, 20_000), advice('1 Jan 09:40', 0, 20_000), part('1 Jan 10:30', 0, 12_000),
                           ('1 Jan 11:30', {P('state'): 1, P('hold'): 8_000, P('posted'): 12_000, P('flags'): 0, (*A0, 'open_to_buy'): 80_000})])),
    'a reversal that waited for the advice ends the approval': (
        'LIFE-119, LIFE-086: 5,000 of 20,000 taken back before the advice: the advice opens 20,000 and the same step leaves 15,000 held',
        (dict(R=7), None, [opened, late('1 Jan 09:30', 0, 20_000), reversal('1 Jan 09:35', 0, 5_000), advice('1 Jan 09:40', 0, 20_000),
                           ('1 Jan 10:30', {P('state'): 1, P('hold'): 15_000, P('flags'): 0, (*A0, 'open_to_buy'): 85_000})])),
    'the refund comes off the money of the step first': (
        'REFUND-086, -085: day 1 ends with 5,000 posted: 5,000. One step at 3 Jan 01:00 posts 3,000, credits 2,000 and closes day 2: u = min(3,000, 8,000 - 2,000) '
        '= 3,000, so day 2 adds 8,000 - 2,000 - 3,000 = 3,000: 8,000 in all. The misreading takes u = 1,000 and has 10,000',
        (dict(R=9, F=1), ('2 Jan 23:00', '3 Jan 01:00'), [
            opened, ('1 Jan 09:30', lambda k: k.ask(0, 0, 10_000), EMITTED), part('1 Jan 10:30', 0, 5_000), ('2 Jan 00:30', {L('interest_sum'): 5_000}),
            part('2 Jan 23:30', 0, 3_000, 1), ('2 Jan 23:40', lambda k: k.refund(0, 0, 0, 2_000), DROPPED),
            ('3 Jan 01:30', {L('interest_sum'): 8_000, L('posted_balance'): 6_000, ('REFUND', 0, 'new_part', 0): 2_000})])),
    'a purchase charged before its advice bears no interest': (
        'LIFE-080, INTEREST-031: the charge posts 20,000 without an approval, and the day adds what is posted, whoever approved it',
        (dict(R=8), None, [opened, late('1 Jan 09:30', 0, 20_000), part('1 Jan 10:30', 0, 20_000, 0, 0),
                           ('2 Jan 00:30', {P('flags'): 1, L('posted_balance'): 20_000, L('interest_sum'): 20_000})])),
    'no-approval counts as not posted': (
        'REFUND-041: 20,000 are posted, so a refund of 5,000 finds something posted, with or without an approval: marks 0, and all 5,000 are of the running cycle',
        (dict(R=9, F=1), None, [opened, late('1 Jan 09:30', 0, 20_000), part('1 Jan 09:40', 0, 20_000, 0, 0), ('1 Jan 10:20', lambda k: k.refund(0, 0, 0, 5_000), DROPPED),
                                ('1 Jan 11:30', {P('flags'): 1, ('REFUND', 0, 'state', 0): 1, ('REFUND', 0, 'marks', 0): 0, ('REFUND', 0, 'new_part', 0): 5_000})])),
    'a bad token marks the block': (
        'STANDIN-125: the request with the number of a token that was never issued gets 9 and the issuer sees no purchase: the block goes on, and on 2 Jan is at its second day '
        'with its 10,000. The misreading ends it at midnight',
        (dict(R=17), None, [opened, late('1 Jan 09:30', 0, 10_000), ('1 Jan 09:32', lambda k: k.ask(0, 1, 100, CONTACTLESS, cls=1), DROPPED),
                            ('1 Jan 09:33', {(*A0, 'decision_log'): 0x96, (*A0, 'standin_block'): 1}),
                            ('2 Jan 00:30', {(*A0, 'standin_block'): 2, (*A0, 'standin_sum'): 10_000})])),
    'the block is compared after reversals': (
        'STANDIN-151: the network approved 20,000 and the issuer knows the purchase of 20,000, of which 5,000 were taken back: 20,000 of 20,000, no break',
        (dict(R=17), None, [opened, late('1 Jan 09:30', 0, 20_000), ('1 Jan 09:31', lambda k: k.late(0, 0, 20_000), DROPPED), reversal('1 Jan 09:32', 0, 5_000),
                            ('1 Jan 10:30', {P('state'): 1, P('hold'): 15_000}), ('5 Jan 00:30', {(*A0, 'standin_block'): 0, ('WORLD', 0, 'standin_breaks'): 0})])),
    'a late yes uses points': (
        'STANDIN-132, ENTRY-013: the network answered a typed purchase of 10,000, and the yes that comes after it uses none of the points either',
        (dict(R=20), None, [opened, ('1 Jan 09:30', lambda k: k.ask(0, 0, 10_000, KEYED, ms=NEVER), EMITTED), ('1 Jan 09:31', lambda k: k.late(0, 0, 10_000), DROPPED),
                            ('1 Jan 09:32', {(*A0, 'decision_log'): 0xC, (*A0, 'entry_points'): 0})])),
    'a reversal is not given back': (
        'ENTRY-029: the hold of 8,000 ends, nothing is posted, and the virtual card has its 10,000 again (W01 of entry-limits-waiting-examples.md)',
        (dict(R=20), None, [opened, ('31 Dec 23:00', lambda k: k.issue(0, 3, 4, 3, 10_000), DROPPED), ('1 Jan 09:30', lambda k: k.ask(0, 0, 8_000, ONLINE, cls=3), EMITTED),
                            ('1 Jan 10:20', {(*A0, 'card_left'): 2_000}), reversal('1 Jan 10:30', 0, 8_000),
                            ('1 Jan 11:30', {P('state'): 5, (*A0, 'card_left'): 10_000})])),
}


def main(cmd=''):
    if cmd == 'rows':
        return joined_waiting.printed({k: case for k, (_, case) in LEAST.items()}) is None
    ok = True
    plants = {p[0]: p for p in misread.A}
    waiting = joined_waiting.cases(20)
    for name, (working, case) in LEAST.items():
        n = {w: play(lambda par, m=m: m.Model(**par), case) for w, m in (('A', joined_a), ('B', joined_b))}
        wrong = play(misread.planted('A', plants[name][3:]), case)[1]
        ok &= not any(bad for _, bad in n.values()) and bool(wrong)
        make = misread.planted('A', plants[name][3:])
        print('%s\n  %s\n  A and B: %d values, %d differ; with the misreading:' % (name, working, n['A'][0], sum(len(b) for _, b in n.values())))
        for what, _, got, _, want in wrong:
            print('    %s: %s, not %s' % (' '.join(map(str, what[1:])), got, want))
        print('  of the examples that wait, noticed by:', ', '.join(k for k, c in waiting.items() if play(make, c)[1]) or 'none', flush=True)
        for w, (_, bad) in n.items():
            for b in bad:
                print('   ', w, *b)
    return ok


if __name__ == '__main__':
    sys.exit(not main(*sys.argv[1:]))
