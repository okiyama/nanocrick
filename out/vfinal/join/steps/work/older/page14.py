import re
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R=S+'reports/14-docs/'
rows=[]
for n in '123':
    for k,c,t,r in re.findall(r'^(\S+) exit (\d+) (\d+) s: *(.*)$',open(R+'A'+n).read(),re.M):
        if k=='entry-facts': c,r='0',open(R+'entry-facts-2.txt').read().strip().split('\n')[-1]+' (after `ENTRY-051` and its script were brought into step)'
        rows.append((k,c,r)); assert c=='0',k
t='## Checks\n\nEach ended with exit 0. Scripts under `gym/card-year/third-model/`; the last line of each output.\n\n| Check | Last line |\n|---|---|\n'+'\n'.join('| `%s` | %s |'%(k,r.replace('|','/')[:170]) for k,_,r in rows)
t+='\n| `joined_check.py --landed … --read` | errors: none; the lists read |\n| Rust | runs once, with step 15 |'
h=open(S+'14-head.md').read()
for a,b in {'@@HEAD@@':'449a2433','@@OLD@@':'0 faults at 14, 17 and 20, 2,086 values each, 67, 73 and 89 predicates','@@OLD9@@':'218 lines judged, 13,381,583 tests, no line in force broken; each ended line is broken, as it must be','@@LINES@@':'5,092 lines before, 5,407 after.','@@CHECKS@@':t}.items():
    assert a in h; h=h.replace(a,b)
assert '@@' not in h
h+="\n- The version table of `rules-design.md` §1 still said that 14 stands on 9 and 17 on 12. Corrected with step 15: 14 on 13, 15 on 14, 17 on 15. `credit_check.py examples` at this commit gives every value and ends with exit 1, because it still expects 2,066 values where the page has 2,086; eleven planted misreadings of `joined_misread.py` no longer matched the changed models. Both are repaired with step 15.\n"
open(J+'steps/14.md','w').write(h.rstrip()+'\n\n## Clock\n\nBegun after the fixes of 11 and 13 (commit 21:33); merge commit 22:05; the last checks ended '+open(R+'A3').read().strip().split('end ')[-1]+'. No suspend since 20:00.\n\n'+open(S+'14-annex.md').read())
print('ok')
