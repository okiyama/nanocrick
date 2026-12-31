import subprocess,re,sys,collections,glob
R='/home/julian/Projects/nanocrick-entry-text'
B,H='ace46660','b757be3c'
def files(c): return [f for f in subprocess.run(['git','-C',R,'ls-tree','-r','--name-only',c,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split() if f.endswith('-specs.md')]
def show(c,f): return subprocess.run(['git','-C',R,'show',f'{c}:{f}'],capture_output=True,text=True).stdout
def lines(c):
    out={}; dup=[]
    for f in files(c):
        for l in show(c,f).splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+)\*\* — (.*)$',l)
            if m:
                if m[2] in out: dup.append(m[2])
                out[m[2]]=(m[1],m[3],f)
            elif l.startswith('- ['): print('unparsed',l[:90])
    return out,dup
b,d1=lines(B); h,d2=lines(H)
print(len(b),len(h),'dups',d1,d2,'lost',[x for x in b if x not in h],'marker moved',[x for x in b if x in h and b[x][0]!=h[x][0]])
new=[x for x in h if x not in b]; print('new',len(new),collections.Counter(h[x][0] for x in new))
ch=[x for x in b if b[x][1]!=h[x][1]]; print('changed',len(ch),collections.Counter(b[x][0] for x in ch))
import difflib
kinds=collections.defaultdict(list)
for x in ch:
    a=re.findall(r'\S+|\s',b[x][1]); c=re.findall(r'\S+|\s',h[x][1]); s=difflib.SequenceMatcher(None,a,c,autojunk=False)
    e=tuple((''.join(a[i:j]).strip(),''.join(c[k:l]).strip()) for t,i,j,k,l in s.get_opcodes() if t!='equal')
    kinds[(b[x][0],e)].append(x)
for (m,e),v in sorted(kinds.items(),key=lambda z:(-len(z[1]))): print(f'[{m}]',len(v),e,v if len(v)<4 else v[:3]+['...'])
