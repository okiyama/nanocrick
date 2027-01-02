"""helpers of step 19: every replaced text occurs exactly as often as stated"""
import re,sys
C=sys.argv[1]+'/docs/intent/gym/card-year/'; BAD=[0]
def rd(f): return open(C+f,encoding='utf-8').read()
def wr(f,t): open(C+f,'w',encoding='utf-8').write(t)
def miss(*a): BAD[0]+=1; print('!!',*a)
def ed(f,*p,within=None):
    t=rd(f); a0,b0=0,len(t)
    if within:
        if '\n'+within not in t: return miss(f,'no section',within)
        a0=t.index('\n'+within)+1; b0=t.find('\n## ',a0); b0=len(t) if b0<0 else b0
    s=t[a0:b0]
    for a,b,*n in p:
        if s.count(a)!=(n[0] if n else 1): miss(f,within and within[:22],s.count(a),a[:140]); continue
        s=s.replace(a,b)
    wr(f,t[:a0]+s+t[b0:])
def line(f,i,*p,pre='RULES-'):
    t=rd(f); m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-%s%s\*\*.*$'%(pre,i),t,re.M)
    if not m: return miss(f,i,'no such line')
    l=m[0]
    for a,b in p:
        if l.count(a)!=1: miss(i,l.count(a),a[:130]); continue
        l=l.replace(a,b)
    wr(f,t[:m.start()]+l+t[m.end():])
def body(f,i,text,pre='RULES-'):
    """the whole wording of a line anew"""
    t=rd(f); m=re.search(r'^(- \[.\] \*\*NC-GYM-CARD-%s%s\*\* — ).*$'%(pre,i),t,re.M)
    if not m: return miss(f,i,'no such line')
    wr(f,t[:m.end(1)]+text+t[m.end():])
def drop(f,i,pre='RULES-'):
    t=rd(f); m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-%s%s\*\*.*\n'%(pre,i),t,re.M)
    if not m: return miss(f,i,'no such line')
    wr(f,t[:m.start()]+t[m.end():])
def after(f,i,*new,pre='RULES-'):
    t=rd(f); m=re.search(r'^- \[.\] \*\*NC-GYM-CARD-%s%s\*\*.*\n'%(pre,i),t,re.M)
    if not m: return miss(f,i,'no such line')
    wr(f,t[:m.end()]+''.join('- [ ] **NC-GYM-CARD-%s%s** — %s\n'%(pre,*x) for x in new)+t[m.end():])
