# pre.py CLONE build|run : a copy of `card-year` for every M-HOLD mutant of the list, then each against its named test, in one turn.
import sys,subprocess,os,shutil,re
c=sys.argv[1]; L=c+'/gym/card-year/mutants/mutants.txt'; B=c+'/bins'; exe=c+'/target/debug/card-year'
ms=[]
for e in re.split(r'\n(?=mutant )',open(L).read()):
    if not e.startswith('mutant M-HOLD-'): continue
    g=lambda k:(re.search(r'^%s (.*)$'%k,e,re.M) or [None,None])[1]
    f,r=e.split('\nfind\n')[1].split('\nreplace')
    lines=lambda x:'\n'.join(l[1:] for l in x.split('\n') if l.startswith('|'))
    ms.append((g('mutant'),g('file'),g('test'),g('silent'),lines(f),lines(r)))
assert len(ms)==24
os.makedirs(B,exist_ok=True)
if sys.argv[2]=='build':
    subprocess.run(['cargo','build','-q','-p','nc-gym-card','--bins'],cwd=c,check=True); shutil.copy2(exe,B+'/none')
    for i,f,t,s,a,b in ms:
        p=c+'/'+f; src=open(p).read(); assert src.count(a)==1,i
        open(p,'w').write(src.replace(a,b))
        o=subprocess.run(['cargo','build','-p','nc-gym-card','--bins'],cwd=c,capture_output=True,text=True)
        open(p,'w').write(src)
        w=[l for l in o.stderr.split('\n') if 'unused' in l or 'never used' in l]
        print(i,'built' if o.returncode==0 else 'BROKEN '+'\n'.join(l for l in o.stderr.split('\n') if l.startswith('error'))[:600],w,flush=True)
        if o.returncode==0: shutil.copy2(exe,B+'/'+i)
else:
    def run(i,t):
        os.path.exists(exe) and os.unlink(exe); shutil.copy2(B+'/'+i,exe)
        k,g,n=t.split(); x=[e for e in open(c+'/tests.txt').read().split('\n') if e.startswith(g+' ')][0].split()[1]
        o=subprocess.run([c+'/'+x,'--exact',n],cwd=c+'/gym/card-year',capture_output=True,text=True,timeout=600)
        m=re.search(r'panicked at.*\n(?:.*\n){0,25}',o.stdout+o.stderr)
        ok='1 passed' in o.stdout; assert ok or '1 failed' in o.stdout,(o.stdout,o.stderr)
        return ok,(m[0] if m else '')
    bad=0
    for i,f,t,s,a,b in ms:
        clean,_=run('none',t); ok,why=run(i,t); good=clean and not ok; bad+=not good
        keep=[l for l in why.split('\n') if 'not ' in l or 'differ' in l or 'panicked' in l or 'FAIL' in l or 'slot' in l]
        print('red ' if good else 'BAD ',i,t.split()[2],'|',' / '.join(keep)[:700],flush=True)
        if s:
            ok,why=run(i,s); bad+=not ok; print('silent ok' if ok else 'BAD silent',i,s.split()[2],why[:500])
    print('bad',bad); sys.exit(bool(bad))
