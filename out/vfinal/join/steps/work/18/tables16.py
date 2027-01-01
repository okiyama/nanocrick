"""After step 18: the lines that version 17 replaces are those of 16, no longer those of 14; complete_docs.py reads their form.  usage: tables16.py CLONE"""
import sys
W=sys.argv[1]+'/'
def ed(f,*p):
    t=open(W+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t)
D='docs/intent/gym/card-year/'; E='`NC-GYM-CARD-ENGINE-'
ed(D+'rules/stand-in-complete-specs.md',('| `PAYOUT-021` | `STANDIN-105` |','| `OFFER-020` | `STANDIN-105` |'))
ed(D+'engine/engine-specs.md',
('| '+E+'OPS-272` | '+E+'OPS-351`','| '+E+'OPS-335` | '+E+'OPS-351`'),
('| '+E+'TICK-161`, '+E+'TICK-162` | '+E+'TICK-221`','| '+', '.join(E+'TICK-%d`'%n for n in (181,182,201,202))+' | '+E+'TICK-221`'))
ed('gym/card-year/third-model/stand-in-complete/complete_docs.py',
("      # how an older line ends below version 17\n","      # how an older line ends below version 17\nAT_16 = TO_16 + r'|`R` is 16(?:,| and `OFFERS`)'                                       # or holds at 16 and at no later one\n"),
("for i in left if not re.search(TO_16, text.get(i, ''))]","for i in left if not re.search(AT_16, text.get(i, ''))]"),
("for i in sorted(ended - bounded) if not i.startswith('WORLD')]","for i in sorted(ended - bounded) if not i.startswith('WORLD') and not re.search(AT_16, text.get(i, ''))]"),
("is 17(?! or higher| to 19)[^.;]","is 17(?! or higher| to 19| and `LEDGER.opening_day`)[^.;]"))
