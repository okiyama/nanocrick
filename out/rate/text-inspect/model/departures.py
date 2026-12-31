"""The two departures with a missing TICK, rebuilt; each beside the same stream with every TICK."""
from forks import *
R9 = 'Run: rate 2,400, `DAYS = 275` (`C = 10`), `N = 12`, late fees 3,000 and 4,100. '
def pair(title, body, gap):
    print('\n##', title)
    for t, g in (('every TICK', ''), ('the TICK missing', gap)):
        tot, fee, out = line(run(Model, R9 + body + g)); print(f'  {t}: interest {tot}, late fees {fee}'); [print('     ', x) for x in out[5:]]
off = offer.format('deferred')
base = off + ' Purchases: 50,000 at 10 Jan 12:00; 20,000 at 5 Apr 12:00. Payments: 2,500 at 20 Feb 12:00, 2,500 at 20 Mar 12:00, 2,500 at 20 Apr 12:00, 2,500 at 20 May 12:00, '
pair('1. 22,500 on 2 June, the first day of the last two cycles; the offer finished by plan on 20 July', base + '22,500 at 2 Jun 10:00, 17,500 at 20 Jul 12:00, 2,500 at 20 Aug 12:00.', ' No TICK after 1 Jun 00:00 and before 3 Jun 01:00, and one then.')
pair('1b. the same, and the minimum of the statement of 1 June paid once more', base + '22,500 at 2 Jun 10:00, 2,500 at 20 Jun 12:00, 15,000 at 20 Jul 12:00, 2,500 at 20 Aug 12:00.', ' No TICK after 1 Jun 00:00 and before 3 Jun 01:00, and one then.')
class Earlier(Model):
    "the turn begins a cycle earlier"
    def _last_two(m, a, d): return Model._last_two(m, a, d) or Model._last_two(m, a, d + 31)
b2 = base.replace('2,500 at 20 May 12:00, ', '22,500 at 20 May 12:00, ') + '2,500 at 20 Jun 12:00, 17,500 at 20 Jul 12:00, 2,500 at 20 Aug 12:00.'
g2 = ' No TICK after 1 Jul 00:00 and before 4 Jul 00:00.'
print('\n## 2. the statement of 1 July cut on 4 July, due on 24 August, after the end of 1 August')
for t, c in (('the text', Model), ('as comment 53(b)-2 would have it', Earlier)):
    m = run(c, R9 + b2 + g2); tot, fee, out = line(m); print(f'  {t}: interest {tot}, late fees {fee}; due day of the statement of 1 July {iso(m.statement(0, 6).due_day)}'); [print('     ', x) for x in out[4:]]
