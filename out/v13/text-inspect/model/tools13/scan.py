import re,subprocess,json,sys
def lines(rev):
    out={}
    for f in subprocess.run(['git','-C','clone','ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year'],capture_output=True,text=True).stdout.split():
        if f.endswith('specs.md'):
            for l in subprocess.run(['git','-C','clone','show',f'{rev}:{f}'],capture_output=True,text=True).stdout.splitlines():
                m=re.match(r'- \[(.)\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\* — (.*)',l)
                if m: out[m[2]]=(m[1],m[3],f.split('/')[-1])
    return out
b,h=lines('8836746e'),lines('c73777bb')
same={k:v for k,v in h.items() if b.get(k)==v}
pat=re.compile(sys.argv[1]); no=re.compile(sys.argv[2]) if len(sys.argv)>2 else None
low=re.compile(r'`R` is (\d+)( to (\d+))?( or lower| or higher)?')
for k,(mk,t,f) in same.items():
    if not pat.search(t) or no and no.search(t): continue
    m=low.search(t)
    if m:
        hi=int(m[3]) if m[3] else (int(m[1]) if not m[4] or 'lower' in m[4] else 99)
        if hi<13: continue
    print(k,f'[{mk}]',re.sub(r'\(an accepted TICK whose[^)]*\)[^)]*\)|\(`[ui]\d+` at byte \d+\)|, the `u64` at byte 8 of the WORLD slot before the TICK\)','',t)[:int(sys.argv[3]) if len(sys.argv)>3 else 420])
