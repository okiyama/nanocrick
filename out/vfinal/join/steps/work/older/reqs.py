import re,subprocess,sys
D='docs/intent/gym/card-year/'
def lines(ref,repo='/home/julian/Projects/nanocrick-line'):
    r={}
    fs=subprocess.run(['git','-C',repo,'ls-tree','-r','--name-only',ref,D],capture_output=True,text=True).stdout.split()
    for f in fs:
        if f.endswith('-specs.md'):
            for l in subprocess.run(['git','-C',repo,'show',ref+':'+f],capture_output=True,text=True).stdout.split('\n'):
                m=re.match(r'- \[.\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
                if m: r[m[1]]=m[2]
    return r
def bound(t):
    """(lowest, highest) version a line binds, highest None when open"""
    b=re.search(r"(?:`R` is|rules version(?: of the \w+)? is|`rules_version` is|rules versions?) (\d+)(?: (or higher|or lower|to \d+|or \d+))?",t[:260])
    if not b: return (1,None)
    n=int(b[1]); s=b[2] or ''
    if s=='or higher': return (n,None)
    if s=='or lower': return (1,n)
    if s.startswith('to '): return (n,int(s[3:]))
    if s.startswith('or '): return (n,int(s[3:]))
    return (n,n)
