#!/usr/bin/env python3
"""one.py CLONE ID[=target:test].. : each mutant of mutants.txt by itself: its test without it, then with it (and its silent test), built by cargo."""
import re,subprocess,sys
c,*ids=sys.argv[1:]
E={}
for e in re.split(r'\n(?=mutant )',open(c+'/gym/card-year/mutants/mutants.txt').read()):
    if not e.startswith('mutant '): continue
    g=lambda k:(re.search(r'^%s (.*)$'%k,e,re.M) or [None,None])[1]
    f,r=e.split('\nfind\n')[1].split('\nreplace'); L=lambda x:'\n'.join(l[1:] for l in x.split('\n') if l.startswith('|'))
    E[g('mutant')]=(g('file'),g('test').split()[1:],(g('silent')or'').split()[1:],L(f),L(r))
def run(t):
    k=['--lib'] if t[0]=='lib' else ['--test',t[0]]
    o=subprocess.run(['cargo','test','-p','nc-gym-card',*k,'--','--exact',t[1]],cwd=c,capture_output=True,text=True)
    s=o.stdout+o.stderr; r='ok' if '1 passed' in s else 'FAILED' if '1 failed' in s else 'NOTHING RAN '+s[-900:]
    m=re.search(r"panicked at .*\n(?:.*\n){0,60}",s); return r,(m[0] if m else '')
for a in ids:
    i,_,o=a.partition('='); f,t,q,x,y=E[i]
    if o: t=o.split(':',1)
    p=c+'/'+f; s=open(p).read(); assert s.count(x)==1,i
    print('##',i,t,'| clean:',run(t)[0],flush=True)
    open(p,'w').write(s.replace(x,y))
    try:
        r,w=run(t); print('   mutated:',r,'\n'.join(l[:420] for l in w.split('\n') if re.search('panick|FAILED|differ|not |left|right|exit|epoch',l))[:1800],flush=True)
        if q: print('   silent:',q,run(q)[0],flush=True)
    finally: open(p,'w').write(s)
