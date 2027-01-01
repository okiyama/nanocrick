"""Editing helpers: sub(id, old, new) inside one requirement line, txt(file, old, new) anywhere, both exactly once; save() writes."""
import glob,re,sys
D='docs/intent/gym/card-year/'
T={p:open(p,encoding='utf-8').read() for p in glob.glob(D+'**/*.md',recursive=True)}
O=dict(T); ERR=[]
IX={}
for p in T:
    if p.endswith('specs.md'):
        for m in re.finditer(r'^- \[.\] \*\*(NC-GYM-CARD-(?:RULES-)?([A-Z-]+\d+))\*\*',T[p],re.M): IX[m[2]]=p
def line(i):
    p=IX[i]; t=T[p]; m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-(?:RULES-)?%s\*\*.*$'%i,t,re.M); return p,m
def sub(i,*prs):
    if i not in IX: ERR.append(('no id',i)); return
    p,m=line(i); s=m[0]
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: ERR.append((i,s.count(a),a[:90])); continue
        s=s.replace(a,b)
    T[p]=T[p][:m.start()]+s+T[p][m.end():]
def suball(i,a,b):
    p,m=line(i); s=m[0]
    if a not in s: ERR.append((i,0,a)); return
    T[p]=T[p][:m.start()]+s.replace(a,b)+T[p][m.end():]
def whole(i,new,box=' '):
    p,m=line(i); full=re.match(r'- \[(.)\] (\*\*\S+\*\*) — ',m[0]); T[p]=T[p][:m.start()]+f'- [{full[1]}] {full[2]} — '+new+T[p][m.end():]
def after(i,*new):
    """new: 'DISP-155', text pairs, written as lines after line i"""
    p,m=line(i); pre='NC-GYM-CARD-' if 'engine/' in p or 'world/' in p or 'proof/' in p else 'NC-GYM-CARD-RULES-'
    s=''.join(f'\n- [ ] **{pre}{a}** — {b}' for a,b in zip(new[::2],new[1::2]))
    T[p]=T[p][:m.end()]+s+T[p][m.end():]
    for a in new[::2]: IX[a]=p
def txt(f,a,b,n=1):
    p=D+f
    if T[p].count(a)!=n: ERR.append((f,T[p].count(a),a[:90])); return
    T[p]=T[p].replace(a,b)
def save():
    if ERR:
        for e in ERR: print('ERR',e)
        sys.exit(1)
    k=0
    for p in T:
        if T[p]!=O[p]: open(p,'w',encoding='utf-8').write(T[p]); k+=1
    print('files written',k)
