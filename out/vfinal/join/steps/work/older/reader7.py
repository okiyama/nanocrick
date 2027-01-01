R='docs/intent/gym/card-year/'
def sub(f,*prs):
    s=open(R+f,encoding='utf-8').read()
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:90]); continue
        s=s.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(s)
sub('rules/approval-parts-design.md',
 ("Nothing follows one that leaves nothing to claim.","No part and no further reversal follows one that leaves nothing to claim. The advice of an approval by the network can (B19)."),
 ("It does not say which message came first.","It does not say which message came first.\n- **A charge after a full reversal, when the network had approved.** `OVER_CLEARED` is not set beside `NO_APPROVAL` (`LIFE-091`). A purchase of 30,000 that was taken back before its advice and then charged with 12,000 has `NO_APPROVAL` alone, the mark of any purchase whose advice came late. With an approval by the issuer it has `OVER_CLEARED` and `AFTER_END`. Only `reversed_amount` beside `posted` tells the two apart."),
 ("`AFTER_END`, `OVER_CLEARED` and bit 4 of `legs` mark what a cardholder may contest","`AFTER_END`, `OVER_CLEARED`, `NO_APPROVAL` and bit 4 of `legs` mark what a cardholder may contest"))
sub('rules/rules-design.md',("| 1 | `OPEN` | approved, holding `request_amount` |","| 1 | `OPEN` | approved, holding `request_amount`; from version 7 on what is left of it to clear |"))
