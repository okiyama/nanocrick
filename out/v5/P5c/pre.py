# pre.py CLONE TARGET build|run : a program for every M-LIMIT mutant of the list, then each against its named test, in one turn.
# TARGET/tests.txt holds `<target> <test binary>` lines of the unmutated build. Mutants whose test links the library itself get a
# test binary of their own in TARGET/bins.
import sys,subprocess,os,shutil,re
c,T=sys.argv[1:3]; L=c+'/gym/card-year/mutants/mutants.txt'; B=T+'/bins'; exe=T+'/debug/card-year'
os.environ['CARGO_TARGET_DIR']=T
ms=[]
for e in re.split(r'\n(?=mutant )',open(L).read()):
    if not e.startswith('mutant M-LIMIT-'): continue
    g=lambda k:(re.search(r'^%s (.*)$'%k,e,re.M) or [None,None])[1]
    f,r=e.split('\nfind\n')[1].split('\nreplace')
    lines=lambda x:'\n'.join(l[1:] for l in x.split('\n') if l.startswith('|'))
    ms.append((g('mutant'),g('file'),g('test'),g('silent'),lines(f),lines(r)))
assert len(ms)==39
only=sys.argv[4].split(',') if len(sys.argv)>4 else None
if only: ms=[m for m in ms if m[0] in only]
os.makedirs(B,exist_ok=True)
own=lambda t: t.split()[1] in ('lib','change')
def testbin(target):
    a=['--lib'] if target=='lib' else ['--test',target]
    o=subprocess.run(['cargo','test','--no-run','-p','nc-gym-card',*a],cwd=c,capture_output=True,text=True)
    m=re.search(r'Executable (?:unittests )?\S+ \((.*?)\)',o.stderr); return o,(m and m[1])
if sys.argv[3]=='build':
    if not only:
        subprocess.run(['cargo','build','-q','-p','nc-gym-card','--bins'],cwd=c,check=True); shutil.copy2(exe,B+'/none')
        with open(T+'/tests.txt','w') as out:
            for t in ('lib','change','proof-compare','proof-kill'):
                o,x=testbin(t); shutil.copy2(x,B+'/test-'+t); print(t,B+'/test-'+t,file=out)
    for i,f,t,s,a,b in ms:
        p=c+'/'+f; src=open(p).read(); assert src.count(a)==1,i
        open(p,'w').write(src.replace(a,b))
        if own(t): o,x=testbin(t.split()[1]); x=x if o.returncode==0 else None
        else: o=subprocess.run(['cargo','build','-p','nc-gym-card','--bins'],cwd=c,capture_output=True,text=True); x=exe
        open(p,'w').write(src)
        w=[l for l in o.stderr.split('\n') if 'unused' in l or 'never used' in l]
        print(i,'built' if o.returncode==0 else 'BROKEN '+o.stderr[-1500:],w,flush=True)
        if o.returncode==0: shutil.copy2(x,B+'/'+i)
else:
    tests=dict(l.split() for l in open(T+'/tests.txt'))
    def run(i,t):
        k,g,n=t.split(); x=tests[g]
        if own(t): x=x if i=='none' else B+'/'+i
        else: os.path.exists(exe) and os.unlink(exe); shutil.copy2(B+'/'+i,exe)
        o=subprocess.run([x,'--exact',n],cwd=c+'/gym/card-year',capture_output=True,text=True,timeout=600)
        m=re.search(r'panicked at.*\n(?:.*\n){0,25}',o.stdout+o.stderr)
        ok='1 passed' in o.stdout; assert ok or '1 failed' in o.stdout,(i,o.stdout,o.stderr)
        return ok,(m[0] if m else '')
    bad=0; seen={}
    for i,f,t,s,a,b in ms:
        if t not in seen: seen[t]=run('none',t)[0]
        ok,why=run(i,t); good=seen[t] and not ok; bad+=not good
        keep=[l for l in why.split('\n') if 'not ' in l or 'differ' in l or 'panicked' in l or 'FAIL' in l or 'slot' in l]
        print('red ' if good else 'BAD ',i,t.split()[2],'| clean',seen[t],'|',' / '.join(keep)[:700],flush=True)
        if s:
            ok,why=run(i,s); bad+=not ok; print('silent ok' if ok else 'BAD silent',i,s.split()[2],why[:500])
    print('bad',bad); sys.exit(bool(bad))
