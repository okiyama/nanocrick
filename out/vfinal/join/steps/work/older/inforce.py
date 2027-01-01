import re,sys,glob
V=int(sys.argv[1]); pat=re.compile(sys.argv[2]); W=int(sys.argv[3]); skip=sys.argv[4:] 
def rng(s):
    m=re.search(r'`R` is (\d+) or higher and lower than (\d+)',s)
    if m: return int(m[1]),int(m[2])-1
    m=re.search(r'`R` is (\d+) or higher',s)
    if m: return int(m[1]),99
    m=re.search(r'`R` is (\d+) to (\d+)',s)
    if m: return int(m[1]),int(m[2])
    m=re.search(r'`R` is (\d+) or lower',s)
    if m: return 1,int(m[1])
    m=re.search(r'`R` is lower than (\d+)',s)
    if m: return 1,int(m[1])-1
    m=re.search(r'`R` is (\d+) or (\d+)',s)
    if m: return int(m[1]),int(m[2])
    m=re.search(r'`R` is (\d+)',s)
    if m: return int(m[1]),int(m[1])
    return 1,99
for f in sorted(glob.glob('docs/intent/gym/card-year/**/*specs.md',recursive=True)):
    if any(x in f for x in skip): continue
    for m in re.finditer(r'^- \[(.)\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)$',open(f).read(),re.M):
        a,b=rng(m[3][:160])
        if a<=V<=b and pat.search(m[3]):
            s=m[3].replace('the run parameter ','').replace('the card year shall','CYS').replace('when a CHECKPOINT is accepted in any stream (a barrier)','@B')
            s=re.sub(r'when the settlement step of an effective TICK.*?or `START_NS` when that is 0\)','@CLOSED-DAY',s); s=re.sub(r' \(`[a-z0-9]+` at bytes? [^)]*\)','',s)
            print(m[2].replace('RULES-',''),s[:W])
