"""The tables of the proof leaf's section 19 that are made from the models' own lists, and the number of its streams."""
import os
import sys
M = '/home/julian/Projects/nanocrick-pay-text/gym/card-year/third-model/payments'
MUTANTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'parts', 'mutants.md')


def cents(v):
    return f'{abs(v):,}'


def fill():
    sys.dont_write_bytecode = True
    sys.path.insert(0, M)
    import pay_check as c
    streams = sum('Run: ' in s for s in c.ex.sections())
    rows = ['| Case | Day | Given | Field changed | Reported |', '|---|---|---|---|---|']
    for name, day, before, ingress, edits, want in c.PLANTED:
        what = []
        for (slot, f), v in edits.items():
            f = f.replace('balance0', 'balance of the day')
            what.append(f'{slot} `{f}` {"+" if v > 0 else "−"}{cents(v)}' if ' ' not in f else f'{slot}, {f} {"+" if v > 0 else "−"}{cents(v)}')
        given = 'the ingress' if ingress else 'the image of ' + before if before else 'the image alone'
        told = ', '.join(w.replace('INV-00', 'V').replace('INV-0', 'V') for w in (want or 'nothing').split())
        rows.append(f'| {name} | {day} | {given} | {"; ".join(what)} | {told} |')
    return {'NSTREAMS': str(streams), 'PLANTED_TABLE': '\n'.join(rows), 'MUTANT_TABLE': open(MUTANTS, encoding='utf-8').read().rstrip('\n')}
