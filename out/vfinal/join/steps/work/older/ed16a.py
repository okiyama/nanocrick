import re,sys
D='line16/docs/intent/gym/card-year/'
RX=re.compile(r'^<<<<<<< [^\n]*\n(.*?)^\|{7}[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n',re.S|re.M)
def K(*subs):
    def f(o,b,t):
        for a,c in subs:
            assert o.count(a)==1,(o.count(a),a[:70]); o=o.replace(a,c)
        return o
    return f
k=K()
R={
'rules/approval-life-specs':[k],
'rules/approval-parts-specs':[k,k,k],
'rules/interest-specs':[k]*20,
'rules/rules-specs':[k],
'rules/interest-design':['show'],
'card-year-design':[K(('; no second rate and no other fees |',', and in version 16 a second balance at the rate of an offer, or with deferred interest and its last day; no other fees |'))],
'rules/rules-design':[
 K(('payments that come back), ','payments that come back), `second-rate-design.md` (rules version 16, a second rate and the division of payments), ')),
 K(('and from version 15 on the return of a payment.','from version 15 on the return of a payment, and from version 16 on one offer of the issuer for each account, with a balance and a rate of its own.')),
 K(('"version 15" every run with `R >= 15`, ','"version 15" every run with `R >= 15`, "version 16" every run with `R >= 16`, ')),
 'show',
 K(('from version 15 on more by `A × (PLACES + 25)`,','from version 15 on more by `A × (PLACES + 25)`, with `OFFERS = 1` more by `A × (1 + C)`,')),
 K((', or, in version 17, 17.',', or, in a run with `OFFERS = 1`, 16, or, in version 17, 17.')),
 K(('in version 13 bit 3 `UNMATCHED` (`approval-kinds-design.md` §5)','in version 13 bit 3 `UNMATCHED` (`approval-kinds-design.md` §5); with `OFFERS = 1` bit 4 `IN_OFFER` (`second-rate-design.md` §6.2)')),
 'show',
 K(('(`payments-design.md` §6). This happens','(`payments-design.md` §6). With `OFFERS = 1` the credited amount is divided between two balances whose sum is `posted_balance` (`second-rate-design.md` §6.3). This happens')),
 K(('`b / 100 + f + i` (`interest-design.md` §6.5), and','`b / 100 + f + i` (`interest-design.md` §6.5), with `OFFERS = 1` that of both balances (`second-rate-design.md` §6.7), and')),
 K(('those of version 15 in `payments-examples.md`, ','those of version 15 in `payments-examples.md`, those of version 16 in `second-rate-examples.md`, ')),
 'show',
 K(('in version 15 `PLACES` `2 × C + 51` to 65,535','in version 15 `PLACES` `2 × C + 51` to 65,535; in version 16 `OFFERS` 0 or 1')),
 K(('in version 15 also 20 `PAYMENT_RETURN`, ','in version 15 also 20 `PAYMENT_RETURN`, in version 16 also 16 `RATE_OFFER`, ')),
 K(('a place for each payment and the return of one; ','a place for each payment and the return of one; 16, with these and a second rate; ')),
 K(('the interest of its cycle, in version 11','the interest of its cycle, of both balances and with accrued interest that falls due where there is an offer, in version 11')),
 K(('(a second rate, other fees)','(other fees)')),
],
'engine/engine-specs':[K(('Rules version 15 is that of `../rules/payments-design.md`.','Rules version 15 is that of `../rules/payments-design.md`, and rules version 16 that of `../rules/second-rate-design.md`, whose run parameter `OFFERS` is not 1 at every lower version.'),('holds for all eighteen.','holds for all nineteen.')),k,k,k,k,k],
'engine/engine-design':[K(('[u32; 18]','[u32; 19]'),('15, 17, 20, 21]; // 16, 18 and 19 name no version','15, 16, 17, 20, 21]; // 18 and 19 name no version')),
 K(('what version 14 adds in §18.4, ','what version 14 adds in §18.4, what version 16 adds in §20, ')),k,
 K(('`PLACES`, `RUN_TAG`,','`PLACES`, `OFFERS`, `RUN_TAG`,'),('`PLACES` at `R >= 15` only;','`PLACES` at `R >= 15` only and `OFFERS` at `R >= 16` only;')),k],
'proof/proof-specs':[k,k,k],
'proof/proof-design':['show','show','show'],
'world/world-specs':['show',K((' §23.1, §25.1,',' §23.1, §24.1, §25.1,')),k,k,k,k,K((' §23.1, §25.1,',' §23.1, §24.1, §25.1,')),K(('W35 where it is 15, 17, 20 or 21, ','W35 where it is 15, 17, 20 or 21, W36 where it is 16, 17, 20 or 21, '))],
'world/world-design':['show','show',K((' §23.1, §25.1,',' §23.1, §24.1, §25.1,')),K(('slots more behind all others (§23.3).','slots more behind all others (§23.3), and with `offers_per_account = 1` `A · (1 + C)` slots more behind these (§24.3).')),'show','show',
 K(('`A · (payment_places + 25)` slots (§23).','`A · (payment_places + 25)` slots (§23), and version 16 with offers one record for each and `A · (1 + C)` slots (§24).')),
 k,k,k,k,K((' §23.1, §25.1,',' §23.1, §24.1, §25.1,')),k,k,k,k,K(('one of version 15, 17, 20 or 21 without those of §23.1, ','one of version 15, 17, 20 or 21 without those of §23.1, one of version 16, 17, 20 or 21 without those of §24.1, ')),'show',k,k],
}
if __name__=='__main__':
    write='-w' in sys.argv
    for f,ops in R.items():
        p=D+f+'.md'; s=open(p).read(); hs=list(RX.finditer(s)); assert len(hs)==len(ops),(f,len(hs),len(ops))
        out=[];at=0
        for n,(m,op) in enumerate(zip(hs,ops)):
            out.append(s[at:m.start()]); at=m.end()
            if op=='show':
                out.append(m[0]); print('##',f,n,m[1] if len(m[1])<9000 else m[1][-3500:]) if not write else None
            else:
                try: out.append(op(m[1],m[2],m[3]))
                except AssertionError as e: print('!!',f,n,e); out.append(m[0])
        out.append(s[at:])
        if write: open(p,'w').write(''.join(out))
