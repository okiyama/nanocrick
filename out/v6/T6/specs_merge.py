"""specs_merge.py write WORKTREE | check WORKTREE. Each requirement line by id: marker from cc/v5, text from the line, but
version 5's text where version 5 changed it; the lines of reopened.txt (id<TAB>...) are then opened. Headings and prose: git merge-file."""
import os, sys, tempfile, subprocess
from specs3 import *
what,W=sys.argv[1],sys.argv[2]; ts,(b,o,t)=load()
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'reopened.txt')
RE={P+l.split('\t')[0] for l in open(R) if l.strip()} if os.path.exists(R) else set()
res={}
for i in {**o,**t}:
    if i not in t: res[i]=o[i][:2]
    elif i not in o: res[i]=t[i][:2]
    else:
        text=o[i][1] if o[i][1]!=b[i][1] else t[i][1]
        assert not(o[i][1]!=b[i][1] and t[i][1]!=b[i][1]),i
        res[i]=(o[i][0],text)
    if i in RE: assert res[i][0]=='x',('not x',i); res[i]=(' ',res[i][1])
assert RE<=set(res),RE-set(res)
def sub(s): return '\n'.join((lambda m: f'- [{res[m[2]][0]}] **{m[2]}** — {res[m[2]][1]}' if m else l)(L.match(l)) for l in s.split('\n'))
bad=0; files=sorted(ts[2])
for f in files:
    if what=='write' and f in ts[1]:
        with tempfile.TemporaryDirectory() as d:
            for n,s in (('o',ts[1][f]),('b',ts[0][f]),('t',ts[2][f])): open(f'{d}/{n}','w').write(sub(s))
            r=subprocess.run(['git','merge-file','-p','--diff3','-L','v5','-L','base','-L','line',f'{d}/o',f'{d}/b',f'{d}/t'],capture_output=True,text=True)
            print(f.split('/')[-1],'conflicts left',r.returncode); open(f'{W}/{f}','w').write(r.stdout)
    if what=='check':
        s=open(f'{W}/{f}').read(); hl=[L.match(l) for l in s.split('\n') if L.match(l)]; h={m[2]:(m[1],m[3]) for m in hl}
        want={i:res[i] for i in {**o,**t} if (o.get(i) or t[i])[2]==f}
        wrong=[i for i in {**h,**want} if h.get(i)!=want.get(i)]; bad+=len(wrong)+len(hl)-len(h)+s.count('<<<<<<<')
        print(f.split('/')[-1],len(h),'x',sum(v[0]=='x' for v in h.values()),'twice',len(hl)-len(h),'not as resolved',wrong[:9])
if what=='check': print('ids',len(res),'reopened',len(RE),'bad',bad)
sys.exit(bool(bad))
