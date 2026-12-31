import subprocess,re,json,collections
G='/home/julian/Projects/nanocrick'
def git(*a): return subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
def lines(rev):
    out={}
    for f in git('ls-tree','-r','--name-only',rev,'docs/intent/gym/card-year').split():
        if f.endswith('specs.md'):
            for l in git('show',f'{rev}:{f}').splitlines():
                m=re.match(r'- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)',l)
                if m: out[m[2].replace('NC-GYM-CARD-','')]=m[3]
    return out
ch={k.replace('NC-GYM-CARD-',''):v for k,v in json.load(open('/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/changed.json')).items()}
new={k.replace('NC-GYM-CARD-','') for k in json.load(open('/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/new.json'))}
OPEN=['RULES-SETTLE-049','RULES-SETTLE-039','ENGINE-SETTLE-076','ENGINE-TICK-033','ENGINE-SETTLE-087','PROOF-1194','RULES-SETTLE-056']
for b in 'v6 v8 v9 fop v11 v12 v14 acq cb standin2 pay entry openings rate numbers statement'.split():
    r=f'cc/{b}-text'; base=git('merge-base',r,'cc/v7-text').strip()
    old,now=lines(base),lines(r)
    c={k for k in now if k in old and old[k]!=now[k]}; n={k for k in now if k not in old}
    both=sorted(c&set(ch)); col=sorted(n&new)
    print(f'== {r} {git("rev-parse","--short",r).strip()} from {base[:8]}: changed {len(c)}, new {len(n)}; changed by both {len(both)}; id collisions {len(col)}', collections.Counter(re.sub(r'-\d+$','',k) for k in col))
    print('   both:',*[k for k in both if not k.startswith('WORLD')],'| WORLD',len([k for k in both if k.startswith('WORLD')]))
    print('   open lines changed there:',*[k for k in OPEN if k in c])
print('-----')
import difflib,sys
want='RULES-LIFE-072 RULES-LIFE-008 RULES-LIFE-105 RULES-LIFE-112 ENGINE-TICK-041 ENGINE-SETTLE-086 RULES-SETTLE-049 RULES-LIMIT-014 RULES-LIMIT-030 RULES-LIMIT-042 RULES-LIMIT-048 RULES-WIRE-083 RULES-WIRE-106 RULES-INV-013 ENGINE-OPS-080 ENGINE-OPS-086 PROOF-1319'.split()
for b in 'v8 v9 fop v11 v12 v14 acq rate'.split():
    r=f'cc/{b}-text'; base=git('merge-base',r,'cc/v7-text').strip(); old,now=lines(base),lines(r)
    for k in want:
        if k in old and old[k]!=now[k]:
            x,y=old[k].split(),now[k].split()
            d=[(' '.join(x[max(0,i1-2):i2]),' '.join(y[max(0,j1-2):j2])) for t,i1,i2,j1,j2 in difflib.SequenceMatcher(None,x,y,autojunk=False).get_opcodes() if t!='equal']
            print(b,k,str(d)[:420])
v13=lines('cc/v13-text')
for b in 'v8 v9 fop v11 v12'.split():
    r=f'cc/{b}-text'; base=git('merge-base',r,'cc/v7-text').strip(); old,now=lines(base),lines(r)
    for k,t in now.items():
        if k not in old and re.search(r'LIFE-0(29|3[23]|57|7[23]|82|87|9[2-5])|LIFE-1(0[1-5]|1[23])|release rule|expiry rule|confirm rule|`R` is (8|9|10|11|12) or higher.*(settlement step|effective TICK).*order',t): print('  new in',b,k,t[:330])
