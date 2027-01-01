import re,glob,sys
L='/tmp/claude-1000/s/932045526554/scratchpad/join/line12'
now={}
for f in glob.glob(L+'/docs/intent/gym/card-year/*/*-specs.md'):
    for l in open(f):
        k=re.match(r'- \[.\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)',l)
        if k: now[k[1]]=k[2]
def open_at_12(t):
    c=re.match(r'(?:Where|When|If)[^,]*?(?:`R` is|`R` =|rules version[^,]*? is) ([^,;]*(?:, \d+)*(?:,? (?:or|and) \d+)?)',t)
    if not c: return True
    s=c[1]
    if 'higher' in s: return True
    if 'or lower' in s: return int(re.search(r'\d+',s)[0])>=12
    if '12' in s: return True
    return False
if __name__=='__main__':
    n=0
    for i,t in now.items():
        if not i.startswith(sys.argv[1]) or i.startswith('RULES-TOKEN') or not open_at_12(t): continue
        if re.search(r'`R` = [1-9]\b(?!,? )',t[:0]): continue
        if re.search(sys.argv[2],t): n+=1; print(i,t[:int(sys.argv[3])])
    print(n)
