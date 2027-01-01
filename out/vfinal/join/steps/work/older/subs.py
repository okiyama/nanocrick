import re
D='docs/intent/gym/card-year/'
bad=0
def sub(f,*p):
    global bad
    s=open(D+f,encoding='utf-8').read()
    for a,b in p:
        c=s.count(a)
        if c!=1: bad+=1; print('!!',f,c,a[:170])
        else: s=s.replace(a,b)
    open(D+f,'w',encoding='utf-8').write(s)
def line(f,i,a,b):
    "replace a by b inside the requirement line i"
    global bad
    s=open(D+f,encoding='utf-8').read(); k=s.index('**NC-GYM-CARD-'+i+'** —'); e=s.index('\n',k); l=s[k:e]
    if l.count(a)!=1: bad+=1; print('!!',i,l.count(a),a[:120])
    s=s[:k]+l.replace(a,b)+s[e:]
    open(D+f,'w',encoding='utf-8').write(s)
