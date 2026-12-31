"""Requirement lines and design sentences that speak of rules versions and do not name 19, for a reader to hold against what version 19 does.
python3 versions_check.py [exclude|list|higher|none|design] [REV]   lines of one class (without REV the worktree)
A line that is read and right stands in versions_read.json with its text's hash and one word why; only unread or changed ones are shown."""
import re,subprocess,sys,glob,os,json,hashlib
W='/home/julian/Projects/nanocrick-acq-text'; D='docs/intent/gym/card-year'; HERE=os.path.dirname(os.path.abspath(__file__))
V=r'(?:rules[_ ]versions?`?|`?R`?|version)'
def cls(w):
    if re.search(r'\b19\b',w) and not re.search(r'3,000|19[,.]\d{3}',w): return None
    if re.search(r'\b(neither|none of|other than|another|any other|above|no other|only|alone|differ)\b',w) and re.search(rf'{V}\b[^.]{{0,80}}\b(1|2|3|4|5|6|7|8|9)\b',w): return 'exclude'
    if re.search(r'\b\d+(?:, \d+)*,? (?:or|and|to) (?:7|9)\b',w) and re.search(rf'{V}',w): return 'list'
    if re.search(r'\b\d+ or higher|from (?:rules )?version \d+ on\b|version \d+ on\b',w): return 'higher'
    if re.search(rf'{V}[^.]{{0,40}}\b(is|has|of|version|=)\W+(7|9)\b',w): return 'list'
    if not re.search(rf'(?:rules )?version|`R`|`R =|\bR\b',w): return 'none'
def lines(rev=None):
    for p in sorted(glob.glob(f'{W}/{D}/**/*.md',recursive=True)):
        r=os.path.relpath(p,W)
        s=open(p).read() if not rev else subprocess.run(['git','-C',W,'show',f'{rev}:{r}'],capture_output=True,text=True).stdout
        if p.endswith('-specs.md'):
            for l in s.split('\n'):
                m=re.match(r'- \[.\] \*\*NC-GYM-CARD-([A-Z-]+-\d+)\*\* — (.*)',l)
                if m: yield m[1],m[2],r
                elif l.strip() and not l.startswith('#'): yield 'text:'+os.path.basename(p),l,r
        elif 'examples' not in p and 'decisions/' not in p:
            for k,l in enumerate(s.split('\n')):
                if l.strip(): yield f'{os.path.basename(p)}',l,r
if __name__=='__main__':
    want=sys.argv[1] if sys.argv[1:] else 'exclude'; rev=sys.argv[2] if sys.argv[2:] else None
    f=HERE+'/versions_read.json'; read=json.load(open(f)) if os.path.exists(f) else {}
    n=0
    for i,w,r in lines(rev):
        design=not r.endswith('-specs.md'); c=cls(w)
        if (c!=want or design) if want!='design' else (not design or c not in ('exclude','list','higher')): continue
        h=hashlib.sha256(w.encode()).hexdigest()[:10]
        if h in read: continue
        n+=1; print(i,h,'|',w)
    print(n,'to read in class',want)
