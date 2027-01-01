R='docs/intent/gym/card-year/rules/'
def sub(f,*prs):
    s=open(f,encoding='utf-8').read()
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:90]); continue
        s=s.replace(a,b)
    open(f,'w',encoding='utf-8').write(s)
sub(R+'rules-design.md',
 ("the merchant's cancellation; no ATICA message is claimed for it |\n","the merchant's cancellation; no ATICA message is claimed for it |\n| 11 | `REFUND` (version 9) | REFUND | the amount given back (`refunds-design.md` §4) | the merchant's refund; no ATICA message is claimed for it |\n"),
 ("AUTH, APPROVAL and, in version 2, LEDGER are the kinds a record can address.","AUTH, APPROVAL and, in version 2, LEDGER are the kinds a record can address; in version 9 REFUND is one more (`refunds-design.md` §5.1)."),
 ("Otherwise nothing is wri","@@"),
 ("- **The cap** is the whole minimum payment that was missed, not the part of it still unpaid. It is the minimum of `z`, never that of the next statement.","- **The cap** is the whole minimum payment that was missed, not the part of it still unpaid. It is the minimum of `z`, never that of the next statement. In version 9 it is what refunds have left of that minimum (`refunds-design.md` §7.4)."),
 ("The due test of a day comes before that day's cycle close, so it reads","In version 9 the test asks for less than `z.minimum_due` when refunds have lowered what is left of the statement (`refunds-design.md` §7.4).\n\nThe due test of a day comes before that day's cycle close, so it reads"))
s=open(R+'rules-design.md',encoding='utf-8').read().replace('@@','Otherwise nothing is wri'); open(R+'rules-design.md','w',encoding='utf-8').write(s)
sub(R+'interest-design.md',("`STANDIN-072`, `LIFE-051`,","`STANDIN-072`, `LIFE-040`, `LIFE-051`,"),("`LIFE-059`, `LIFE-072` and `LIFE-096`. The lines","`LIFE-059`, `LIFE-070`, `LIFE-072` and `LIFE-096`. The lines"))
sub('gym/card-year/third-model/refunds/refunds_interest.py',
 ("self.S, self.fresh = S, []","self.S, self.fresh, self.given = S, [], None"),
 ("""        \"\"\"Of the amount x that this step posted to s, what the refunds of the cycle have not given back.\"\"\"""","""        \"\"\"Of the amount x that this step posted to s, what the refunds of the cycle have not given back. now: the refunds of the
        cycle that is open when the step begins, also on the days after a close in it.\"\"\""""),
 ("        u = 0 if self.S","        if self.given is None:\n            self.given = now\n        u = 0 if self.S"),
 ("self.kept(s, x, now) for s, x","self.kept(s, x, self.given) for s, x"))
