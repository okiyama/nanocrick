import re,subprocess,collections,sys
R='/home/julian/Projects/nanocrick'; D='docs/intent/gym/card-year/'
def git(*a): return subprocess.run(['git','-C',R,*a],capture_output=True,text=True,errors='replace').stdout
for b,p in [l.split() for l in open('br.txt')]:
    mb=git('merge-base',p,'cc/'+b).strip(); print('==',b)
    for f in ('world/world-design.md','proof/proof-design.md'):
        for l in git('diff','-U0',mb,'cc/'+b,'--',D+f).splitlines():
            if not l.startswith('+'): continue
            m=re.match(r'\+\| (\d+(?: to \d+)?|W\d+|D\d+|X\d+|P\d|`[A-Z_]+`|[A-Z]\d+(?:, in part)?|last|—) \| ([^|]*)\|([^|]*)\|',l)
            if m: 
                s=m[0][1:]
                if f[0]=='p' and re.match(r'\| —',s): continue
                if len(s)>95: s=s[:95]
                print('  ',f[0],s)
        for l in git('diff','-U0',mb,'cc/'+b,'--',D+f).splitlines():
            if l.startswith('+'):
                for m in re.finditer(r'.{30}\brank (\d+).{20}|.{30}\bconcerns? (\d+).{25}',l): print('    ~',f[0],m[0])
