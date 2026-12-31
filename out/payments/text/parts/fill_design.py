"""Writes payments-design.md from its template: the table of lines, what passes every invariant, and the comparison of years."""
import os
import re
H = os.path.dirname(os.path.abspath(__file__))
D = '/home/julian/Projects/nanocrick-pay-text/docs/intent/gym/card-year/rules/'
read = lambda n: open(os.path.join(H, n), encoding='utf-8').read()
keys = re.findall(r'^- \[ \] (\w+) — ', read('pay-specs.tpl'), re.M)
N = {k: n + 1 for n, k in enumerate(keys)}
GROUPS = (  # title, section, first key, last key
    ('The version, the parameter, the size of the table, and what is equal to version 8', '1, 4.1, 4.2', 'accept', 'id_hist'),
    ('The two records and what is tested of them', '4.3', 'r_pay', 'crc_ret'),
    ('What a record does to its place', '5', 'in_new', 'in_kept'),
    ('Fields and ranges', '4.4 to 4.7', 'l_pay', 'l_range'),
    ('The order of a step, credit and return', '6.1 to 6.3', 'order', 'tick_idle'),
    ('Closed days, the tests and the cycle close', '6.4, 6.5, 8.5', 'day', 'close_zero'),
    ('The test of the minimum made again, and its fee', '7', 'again', 'again_not'),
    ('Interest made again, the claim, and that the kept figures are enough', '8', 'days_up', 'enough'),
    ('Held money, the room and the bound', '9', 'held', 'bound'),
    ('The statement as text and the report of a run', '10, 5.3', 's_back', 's_report'),
    ('Restart', '11', 'restart', 'restart'),
    ('Invariants, and who can evaluate which', '12', 'i_v2', 'i_two'),
    ('The worked examples', '`payments-examples.md`', 'examples', 'p44'))
rows, nxt = ['| Lines | About | Section |', '|---|---|---|'], 1
for title, sec, a, b in GROUPS:
    assert N[a] == nxt and N[b] >= N[a], (a, N[a], nxt)
    nxt = N[b] + 1
    ids = f'`NC-GYM-CARD-RULES-PAY-{N[a]:03}`' + (f' to `NC-GYM-CARD-RULES-PAY-{N[b]:03}`' if a != b else '')
    rows.append(f'| {ids} | {title} | {sec} |')
assert nxt == len(keys) + 1
s = read('payments-design.tpl')
for word, text in (('LINES', '\n'.join(rows)), ('MISREADINGS_THAT_PASS', read('passes.md').strip()), ('YEARS_TABLE', read('years.md').strip())):
    assert len(re.findall(rf'^{word}$', s, re.M)) == 1, word
    s = re.sub(rf'^{word}$', lambda m: text, s, flags=re.M)
from version import fifteen  # noqa: E402
open(D + 'payments-design.md', 'w', encoding='utf-8').write(fifteen(s))
if __name__ == '__main__':
    print(len(keys), 'lines,', len(GROUPS), 'groups')
