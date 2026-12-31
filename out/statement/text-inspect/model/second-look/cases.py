"""Cases of the second look on my model: my B2 example, the disputes text's E90 as a correction, two edges, one payment that is still too small."""
import sys; sys.dont_write_bytecode = True
from stated_v22b import *
def run(title, text, every=False):
    p, ev, st = build(text); m, _ = play(p, ev, st, every=every); l = m.ledger(0); print('\n' + title); print('  ', text[:300])
    for c, r in enumerate(m.judgement(0)):
        z, g = m.statement(0, c), m.page(0, c)
        if z.new_balance or c > 1: print(f'   S{c}: new {z.new_balance:,} min {z.minimum_due:,} | right {r.b:,} required {r.need:,} p {r.p:,} q {r.q:,} | charged {m.charged(0, c):,} holds {r.hold:,} lost {r.lost} {m.counts_as(0, c)} | waived {g.waived} fees_back {g.fees_back} on {DM(g.corrected_day) if g.corrected_day else "-"} interest_back {g.interest_back}')
    print('   end: owed', f'{l.posted_balance:,}', 'grace', l.grace); return m
R0 = 'rate 0, `DAYS = 100` (`C = 4`). Purchases: 400,000 on 20 Jan. Payments: '
if __name__ == '__main__':
    C = 'correction for S1 with 4,000 from 24 Feb to 26 Feb on 26 Mar.'
    run('B2 (J66): 3,956 on 20 March, five cents on 28 March', R0 + '4,000 on 26 Feb; 3,956 on 20 Mar; 5 on 28 Mar. Credits: ' + C)
    run('B2 with four cents: still 1 short... 3,960', R0 + '4,000 on 26 Feb; 3,956 on 20 Mar; 4 on 28 Mar. Credits: ' + C)
    run('B2 with three cents', R0 + '4,000 on 26 Feb; 3,956 on 20 Mar; 3 on 28 Mar. Credits: ' + C)
    run('B2, five cents on 2 April (after the cut)', R0 + '4,000 on 26 Feb; 3,956 on 20 Mar; 5 on 2 Apr. Credits: ' + C)
    run('E90 as a correction', 'rate 7,300, `DAYS = 64` (`C = 3`). Purchases: 50,000 on 1 Jan. Payments: 50,000 on 3 Feb. Credits: correction for S0 with 50,000 from 20 Jan to 3 Feb on 3 Feb.')
    run('E90 without the mistake', 'rate 7,300, `DAYS = 64` (`C = 3`). Purchases: 50,000 on 1 Jan. Payments: 50,000 on 20 Jan. Credits: none.')
    J = 'rate 2,400, `DAYS = 100` (`C = 4`). Purchases: 100,000 on 20 Jan; 50,000 on 5 Feb. Payments: '
    run('J1', J + '100,000 on 26 Feb; 50,000 on 24 Mar. Credits: correction for S1 with 100,000 from 24 Feb to 26 Feb on 5 Mar.')
    run('1,500 of the 2,500 entered late', J + '1,500 on 26 Feb. Credits: correction for S1 with 1,500 from 24 Feb to 26 Feb on 5 Mar.')
    run('1,000 entered late by the issuer, 1,500 paid late by the cardholder', J + '1,000 on 26 Feb; 1,500 on 28 Feb. Credits: correction for S1 with 1,000 from 24 Feb to 26 Feb on 5 Mar.')
    run('more paid than owed at the test, with a correction (150,000 for 50,000)', J + '100,000 on 26 Feb; 150,000 on 20 Mar. Credits: correction for S1 with 100,000 from 24 Feb to 26 Feb on 26 Mar.')
    run('more paid than owed: in credit before the correction, late payment on top', J + '250,000 on 26 Feb. Credits: correction for S1 with 250,000 from 24 Feb to 26 Feb on 5 Mar.')
    run('the same in time', J + '250,000 on 24 Feb. Credits: none.')
    m = run('a purchase posted at a cut\'s midnight', 'rate 0, `DAYS = 100` (`C = 4`). Purchases: request for 30,000 on 1 Feb 12:00, cleared as 30,000 on 1 Feb 12:00. Payments: none. Credits: none.'); print([m.figures(0, c)['buys'] for c in range(4)], [m.approval(0, 0).settled_s])
