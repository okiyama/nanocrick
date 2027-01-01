"""Step 16: lines of the versions before and after 16 that a run with offers replaces, and the numbers of version 16 in them."""
import re,sys,glob
R='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/rules/'
T={p:open(p,encoding='utf-8').read() for p in glob.glob(R+'*-specs.md')}
def line(i,*pairs):
    hit=[(p,m) for p,t in T.items() for m in re.finditer(rf'^- \[[ x]\] \*\*NC-GYM-CARD-RULES-{i}\*\*.*$',t,re.M)]
    assert len(hit)==1,(i,len(hit)); p,m=hit[0]; t=m[0]
    for a,b in pairs:
        assert t.count(a)==1,(i,t.count(a),a); t=t.replace(a,b)
    T[p]=T[p][:m.start()]+t+T[p][m.end():]
RUN=' of an account without a running offer'
line('DISP-097',('for an open account whose running cycle is charged','for an open account without a running offer (`OFFER-055`) whose running cycle is charged'))
line('DISP-098',('for an open account whose running cycle is free','for an open account without a running offer (`OFFER-055`) whose running cycle is free'))
for i,o in (('PAY-055','`OFFER-061`, `OFFER-062`'),('PAY-056','`OFFER-063`')):
    line(i,("of an account's last statement `statement(a, m − 1)` and",f"of the last statement `statement(a, m − 1)` of an account without a running offer ({o}) and"))
line('DISP-121',('for each account, a past-due mark','for each account, one whose `OFFER.state` is 1 or 2 left out (`OFFER-099`), a past-due mark'))
line('LIFE-152',('keep bits 4 to 7 zero','keep bits 4 to 7 zero, bit 4 aside where `OFFERS` is 1 (`OFFER-031`)'))
line('STANDIN-116',('keep bits 4, 6 and 7 zero','keep bits 4, 6 and 7 zero, bit 4 aside where `OFFERS` is 1 (`OFFER-031`)'))
NOT=' and `OFFERS` is not 1, '
for i,r in (('LIFE-099','is 7 to 16'),('LIFE-197','is 13 to 16'),('STANDIN-164','is 17 or higher'),('STANDIN-169','is 17 or higher'),('STANDIN-179','is 17 or higher'),
            ('PAY-008','is 15 or higher'),('PAY-086','is 15 or higher'),('PAY-087','is 15 or higher'),('PAY-090','is 15 or higher'),('PAY-081','is 15 or higher'),('PAY-082','is 15 or higher')):
    line(i,(f'Where the run parameter `R` {r}, ',f'Where the run parameter `R` {r}'+NOT))
for i in ('PAY-098','PAY-177'):
    line(i,('those that the recount of `PAY-100` gives','those that the recount of `PAY-100`, or that of `OFFER-136`, gives'))
line('PAY-100',('of every account shall equal','of every account, one whose `OFFER.state` is 1 or 2 left out (`OFFER-135`), shall equal'))
line('PAY-180',('of each cut statement shall equal','of each cut statement of an account that `PAY-100` does not leave out shall equal'))
line('PAY-017',('is 15 or 16, ','is 15, '))
line('PAY-004',('of rules version 15 and is','of rules version 15 or higher and is'))
T[R+'rules-specs.md']=T[R+'rules-specs.md'].replace('(`OVER_CLEARED` alone), bit 4 (`IN_OFFER`) aside where the run parameter `OFFERS` is 1.','(`OVER_CLEARED` alone).')
for i in ('LIFE-162','STANDIN-138','ENTRY-039'):
    line(i,('for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others','for a `PAYMENT` and a `PAYMENT_RETURN` those that `PAY-031` names and no others, and, where `OFFERS` is 1, for a `RATE_OFFER` those that `OFFER-026` names'))
line('PAY-047',('bytes 32 to 35 and 40 to 59 of PAYMENT slots and all bytes of HISTORY slots, and these only as the lines that `PAYOUT-062` refers to or a PAY line states',
                'bytes 32 to 35 and 40 to 59 of PAYMENT slots and all bytes of HISTORY slots, and, where `OFFERS` is 1, those that `OFFER-083` adds, and these only as the lines that `PAYOUT-062` refers to or a PAY or an OFFER line states'))
if '--dry' not in sys.argv:
    for p,t in T.items(): open(p,'w',encoding='utf-8').write(t)
