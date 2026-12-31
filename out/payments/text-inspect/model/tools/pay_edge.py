"""The edge audit's draw: 30 of the 250 new lines (13 rules, 8 world, 6 proof, 3 engine), random.seed(15)."""
import re,random
exec(open('lines.py').read().split("print('base'")[0])
new=[k for k in b if k not in a]
G={g:sorted(k for k in new if f'CARD-{g}' in k) for g in ('RULES','WORLD','PROOF','ENGINE')}
random.seed(15); S=[k for g,n in (('RULES',13),('WORLD',8),('PROOF',6),('ENGINE',3)) for k in sorted(random.sample(G[g],n))]
if __name__=='__main__':
    import sys
    if sys.argv[1:]==['long']:
        for k in sorted(new,key=lambda k:-len(b[k][1])): print(k[12:],len(b[k][1]),b[k][1].count(' and '),b[k][1].count(';'))
    else:
        for k in S: print(k[12:],'|',b[k][1].replace('NC-GYM-CARD-',''),'\n')
