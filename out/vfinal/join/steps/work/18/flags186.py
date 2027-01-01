"""After step 18: IN_OFFER is set aside in the two lines that hold at 16 and above, and not in PROOF-186 (versions 1 to 5).  usage: flags186.py CLONE"""
import sys
P=sys.argv[1]+'/docs/intent/gym/card-year/proof/'
def ed(f,*p):
    t=open(P+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(P+f,'w',encoding='utf-8').write(t)
A=', bit 4 (`IN_OFFER`) aside where the manifest gives `offers_per_account` 1.'
ed('proof-specs.md',
('is 1, 2, 3, 4 or 5, when an approval has a flag set'+A,'is 1, 2, 3, 4 or 5, when an approval has a flag set.'),
('has `OVER_CLEARED` set or has `AFTER_END` set without `NO_APPROVAL`.','has `OVER_CLEARED` set or has `AFTER_END` set without `NO_APPROVAL`'+A),
('has other `flags` than 0, 1, 5, 32, 33 and 37.','has other `flags` than 0, 1, 5, 32, 33 and 37'+A))
ed('proof-design.md',
('no approval flag but `IN_OFFER` (`NC-GYM-CARD-PROOF-186`)','no approval flag (`NC-GYM-CARD-PROOF-186`, versions 1 to 5)'),
('but only beside `NO_APPROVAL` (`NC-GYM-CARD-PROOF-1507`) |','but only beside `NO_APPROVAL` (`NC-GYM-CARD-PROOF-1507`); from 17 on bit 5 (`UNREPORTED`) as well (`NC-GYM-CARD-PROOF-2222`); where accounts have offers, `IN_OFFER` is set aside in the last two |'))
