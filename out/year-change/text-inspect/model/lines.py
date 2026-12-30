import re, subprocess, collections, sys
R='/home/julian/Projects/nanocrick-year-change-text'; C='docs/intent/gym/card-year/'
F=['rules/rules-specs.md','rules/approval-life-specs.md','rules/mid-year-rule-specs.md','rules/stand-in-specs.md','engine/engine-specs.md','world/world-specs.md','proof/proof-specs.md']
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True).stdout
def lines(rev, files=None):
    out={}; dup=[]
    fs = files or [f for f in git('ls-tree','-r','--name-only',rev,C).split() if f.endswith('-specs.md')]
    for f in fs:
        for l in git('show',f'{rev}:{f}').splitlines():
            m=re.match(r'- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+)\*\* — (.*)',l)
            if m:
                if m[2] in out: dup.append(m[2])
                out[m[2]]=(m[1],m[3],f)
    return out,dup
if __name__=='__main__':
    b,db=lines('792f11d5'); h,dh=lines('a4af7ff3')
    new=[i for i in h if i not in b]; lost=[i for i in b if i not in h]; ch=[i for i in b if i in h and h[i][:2]!=b[i][:2]]
    print('base',len(b),'head',len(h),'dups',db,dh,'new',len(new),'lost',lost,'changed',len(ch),'marker changed',[i for i in ch if b[i][0]!=h[i][0]])
    print('new not [ ]',[i for i in new if h[i][0]!=' '],'shall!=1',[i for i in new if h[i][1].count(' shall ')!=1])
    print(collections.Counter(re.sub(r'-\d+$','',i) for i in new)); print(sorted(ch))
    design=''.join(git('show',f'a4af7ff3:{f}') for f in git('ls-tree','-r','--name-only','a4af7ff3',C).split() if f.endswith('.md') and not f.endswith('-specs.md'))
    def expand(t):
        s=set(re.findall(r'NC-GYM-CARD-[A-Z]+(?:-[A-Z]+)?-\d+',t)); return s
    short=set()
    ids=expand(design)
    print('new ids never cited in full in a design doc:',[i for i in new if i not in ids])
    allcit=expand(design+''.join(v[1] for v in h.values())); print('cited, not existing',[i for i in allcit if i not in h][:20])
    page=open('/home/julian/Projects/nanocrick-notes/out/year-change/text/FOR-INSPECTOR.md').read(); sec=page[page.index('## The bounded lines'):]
    got={}
    for m in re.finditer(r'\*\*([A-Z]+(?:-[A-Z]+)?-\d+)\*\* `\[(.)\]`\n\n- before: (.*)\n- after: (.*)',sec): got['NC-GYM-CARD-'+m[1]]=(m[2],m[3],m[4])
    print('page list equals diff:',set(got)==set(ch),[i for i in got if i in b and (b[i][1]!=got[i][1] or h[i][1]!=got[i][2])])
    for br in sys.argv[1:]:
        o,_=lines(br); on=[i for i in o if i not in b]; both=sorted(set(on)&set(new)); same=[i for i in both if o[i][1]==h[i][1]]
        print(br,git('rev-parse','--short',br).strip(),'new there',len(on),'collide',len(both),'(same words:',len(same),')',collections.Counter(re.sub(r'-\d+$','',i) for i in both)); 
        for p in sorted({re.sub(r'-\d+$','',i) for i in both}):
            n=[int(i.rsplit('-',1)[1]) for i in both if i.startswith(p+'-') and re.sub(r'-\d+$','',i)==p]; print('   ',p,min(n),'..',max(n),len(n))
        o2=[i for i in ch if i in o and o[i][1]!=b[i][1]]; print('    lines this lane bounded that the other changed too:',o2)
