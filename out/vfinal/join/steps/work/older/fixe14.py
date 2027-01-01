def ed(f,*prs):
    s=open(f).read()
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: print('ERR',f,s.count(a),a[:80]); continue
        s=s.replace(a,b)
    open(f,'w').write(s)
J='gym/card-year/third-model/joined/'
ed(J+'joined_examples.py',"'stand-in-complete', 'entry-limits', 'card-numbers')]","'stand-in-complete', 'entry-limits', 'card-numbers',\n                                                       'credit-balance')]",
"import disputes_refunds as beside\n","import disputes_refunds as beside\nimport credit_examples as credit\n",
"kinds.REFUSED.append(Refused)\n","kinds.REFUSED.append(Refused)\ncredit.REFUSED = Refused,\n",
"    'stand-in-complete-examples.md': (17,","    'credit-balance-examples.md': (14, credit.sections, lambda s, make: credit.example(s, chipped(make))),\n    'stand-in-complete-examples.md': (17,",
"'card', 'approval-kinds')) else","'card', 'approval-kinds', 'credit')) else")
