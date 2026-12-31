import re,sys
src=open('/tmp/claude-1000/s/932045526554/scratchpad/v13insp.zfdC/bounds.py').read().split("print('-----')")[0]
exec(src.split("for b in 'v6")[0])
seen=set()
for b in 'v8 v9 fop v11 v12'.split():
    r=f'cc/{b}-text'; base=git('merge-base',r,'cc/v7-text').strip(); old,now=lines(base),lines(r)
    for k,t in now.items():
        if old.get(k)==t or (k,t) in seen or not re.match(r'RULES|ENGINE-(TICK|SETTLE)',k): continue
        seen.add((k,t))
        m=re.search(r'`R` is (\d+) or higher',t)
        if not m or int(m[1])>13: continue
        if re.search(r'APPROVAL|approval|SETTLE-0|LIFE-|claim',t) and re.search(r'TICK|settle|rule|invariant|hold',t): print(b,'NEW' if k not in old else 'CHG',k,t[:int(sys.argv[1])])
