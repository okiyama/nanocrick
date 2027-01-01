"""Section references in the text that a clone adds to BASE: does every section exist?
usage: WORK=.. CLONE=c19 BASE=<commit> python3 sections_check.py"""
import re,subprocess,os,glob
W=os.environ['WORK']+'/'+os.environ['CLONE']; D='docs/intent/gym/card-year'
git=lambda *a: subprocess.run(['git','-C',W,*a],capture_output=True,text=True,check=True).stdout
docs={os.path.relpath(p,W):open(p).read() for p in glob.glob(f'{W}/{D}/**/*.md',recursive=True)}
heads={p:set(re.findall(r'^#+ (\d+(?:\.\d+)*)\.? ',s,re.M)) for p,s in docs.items()}
base={os.path.basename(p):p for p in docs}; bad=[]; n=0
for p in docs:
    add=[l[1:] for l in git('diff','-U0',os.environ['BASE'],'--',p).split('\n') if l.startswith('+') and not l.startswith('+++')]
    if p.endswith('-specs.md'): home=base[os.path.basename(p).replace('-specs','-design')] if os.path.basename(p).replace('-specs','-design') in base else p
    else: home=p
    for l in add:
        cur=home
        for m in re.finditer(r'`(?:[\w./-]*/)?([\w-]+\.md)`|§(\d+(?:\.\d+)*)(?: to §?(\d+(?:\.\d+)*))?|[.;|]\s',l):
            if m[1]: cur=base.get(m[1])
            elif m[2]:
                n+=1
                for r in (m[2],m[3]):
                    if r and cur and r not in heads[cur] and r not in heads[home]: bad.append((os.path.basename(p),os.path.basename(cur),r,l[max(0,m.start()-60):m.end()+20]))
            else: cur=home
print(n,'references;',len(bad),'to check'); print(*bad,sep='\n')
