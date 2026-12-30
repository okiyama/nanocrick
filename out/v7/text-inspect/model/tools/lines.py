"""Requirement lines of base and head: ids unique, none lost, markers, changed lines (word diff), new lines."""
import re, subprocess, sys, difflib
R='/home/julian/Projects/nanocrick-v7-text'; B,Hd='c73a4fde','8836746e'
def files(c): return [f for f in subprocess.run(['git','-C',R,'ls-tree','-r','--name-only',c,'docs/intent/gym'],capture_output=True,text=True).stdout.split() if f.endswith('specs.md')]
def show(c,f): return subprocess.run(['git','-C',R,'show',f'{c}:{f}'],capture_output=True,text=True).stdout
def lines(c):
    d={};dup=[]
    for f in files(c):
        for l in show(c,f).splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)',l)
            if m:
                if m[2] in d: dup.append(m[2])
                d[m[2]]=(m[1],m[3],f.split('/')[-1])
    return d,dup
if __name__=='__main__':
    b,db=lines(B); h,dh=lines(Hd)
    print('base',len(b),'head',len(h),'dups',db,dh,'lost',set(b)-set(h))
    new=[i for i in h if i not in b]; ch=[i for i in b if i in h and b[i][:2]!=h[i][:2]]
    print('new',len(new),'not [ ]:',[i for i in new if h[i][0]!=' '],'shall!=1',[(i,h[i][1].count(' shall ')) for i in new if h[i][1].count(' shall ')!=1])
    print('changed',len(ch),'marker changes',[(i,b[i][0],h[i][0]) for i in ch if b[i][0]!=h[i][0]])
    if 'show' in sys.argv:
        for i in ch:
            x,y=b[i][1].split(' '),h[i][1].split(' '); out=[]
            for op,a1,a2,b1,b2 in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes():
                if op=='equal':
                    s=x[a1:a2]; out.append(' '.join(s) if len(s)<14 else ' '.join(s[:7])+' … '+' '.join(s[-6:]))
                else: out.append('[-'+' '.join(x[a1:a2])+'-]{+'+' '.join(y[b1:b2])+'+}')
            print(f'[{h[i][0]}]',i.replace('NC-GYM-CARD-',''),' '.join(out))
    if 'new' in sys.argv:
        for i in new:
            if 'RULES' not in i: print(i.replace('NC-GYM-CARD-',''),h[i][1])
