import re,sys
D='docs/intent/gym/card-year/'
log=[]
def rd(f): return open(D+f,encoding='utf-8').read()
def wr(f,s): open(D+f,'w',encoding='utf-8').write(s)
# lists that end in 9
def ranges(l):
    l=re.sub(r'((?:\b\d, )+)8 (or|and) 9\b(?!,? (?:and|or) 10)',r'\g<1>8, 9 \2 10',l)
    l=re.sub(r'(?<!, )\b8 or 9\b(?! or 10)','8, 9 or 10',l)
    l=re.sub(r'(?<!, )\b8 and 9\b(?! and 10)','8, 9 and 10',l)
    l=re.sub(r'\bneither 8 nor 9\b','none of 8, 9 and 10',l)
    l=re.sub(r'\b(versions?) ([2-7]) to 9\b',r'\1 \2 to 10',l)
    return l
nine=lambda l: re.sub(r'(rules version|rules version is|`rules_version` is|is) 9\b(?! or)',r'\1 9 or 10',re.sub(r'(rules version|rules version is|`rules_version`(?: is)?|is|than) not 9\b',r'\1 neither 9 nor 10',l))
keep_range={'WORLD-816','WORLD-732','WORLD-808','PROOF-1636'}
single={'WORLD-%d'%n for n in (767,768,837,796,797,798,799,800,801,802,803,805,806,807,808,836,809,810,811,814,815,817,835)}|{'PROOF-1605'}
for f in ['world/world-specs.md','proof/proof-specs.md','engine/engine-specs.md']:
    out=[]
    for l in rd(f).split('\n'):
        m=re.match(r'- \[.\] \*\*NC-GYM-CARD-(?:ENGINE-)?([A-Z]+-\d+)\*\*',l); i=m[1] if m else ''
        n=l
        if i not in keep_range and not l.startswith('Design: ') : n=ranges(l)
        if i in single: n=nine(n)
        if n!=l: log.append((f,i,l,n))
        out.append(n)
    wr(f,'\n'.join(out))
for f in ['world/world-design.md','proof/proof-design.md','engine/engine-design.md']:
    out=[]
    for l in rd(f).split('\n'):
        n=l
        if not re.search(r'same bytes at versions 8 and 9|comparisons of versions 8 and 9|\*\*Versions 8 and 9\.|kinds 84 to 94, all',l): n=ranges(l)
        if n!=l: log.append((f,'',l,n))
        out.append(n)
    wr(f,'\n'.join(out))
import difflib
for f,i,a,b in log:
    A,B=re.findall(r'\S+',a),re.findall(r'\S+',b)
    for k,p,q,r,t in difflib.SequenceMatcher(None,A,B,False).get_opcodes():
        if k!='equal': print(f.split('/')[1],i,'|',' '.join(B[max(0,r-5):t+3]))
