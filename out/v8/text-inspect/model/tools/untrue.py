from lines import *
import re, collections
b,_=lines(B)
pat=re.compile(r'(?:\b5, 7 (?:and|or) 8\b|\b2 to 5, 7 (?:and|or) 8\b|\bneither 5 nor 7|versions? 5, 7|\b7 (?:and|or) 8\b|, 7 (?:and|or) 8\b)')
c=collections.Counter(); 
for k,(f,m,t) in b.items():
    if 'CARD' in k and pat.search(t): c[f.split('/')[-1]]+=1
print('requirement lines with a list that lacks 6',sum(c.values()),dict(c))
for f in files(B):
    if 'card-year' in f and not f.endswith('specs.md'):
        n=[i for i,l in enumerate(show(B,f).split('\n'),1) if pat.search(l)]
        if n: print(f.split('card-year/')[-1],len(n),n)
print([k[12:] for k,(f,m,t) in b.items() if 'CARD' in k and re.search(r'\b7 (?:and|or) 8\b',t) and not re.search(r'5, 7 (?:and|or) 8|5 and 7',t)])
