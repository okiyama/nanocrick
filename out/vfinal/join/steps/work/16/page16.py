import re,sys
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R=S+'reports/16-docs/'; rows={}
for n in '12345':
    try: a=open(R+'A'+n).read()
    except FileNotFoundError: continue
    for k,c,r in re.findall(r'^(\S+) exit (\d+) \d+ s: *(.*)$',a,re.M): rows[k]=(c,r)
NOTE={'parts-prose':'Ends with 1: its range takes in the section of version 15, since `5808332c`. Repaired with the fixes of 14 and 15'}
bad=[k for k,(c,_) in rows.items() if c!='0' and k not in NOTE]; print('runs',len(rows),'bad',bad)
if bad and '-f' not in sys.argv: sys.exit(1)
for k in ('misread','misread-two'): rows.pop(k,None)
t='## Checks\n\nScripts under `gym/card-year/third-model/`; the last line of each output. Exit 0 but where said.\n\n| Check | Last line |\n|---|---|\n'+'\n'.join('| `%s` | %s |'%(k,NOTE.get(k,r.replace('|','/')[:170])) for k,(c,r) in rows.items())
t+='\n| `joined_check.py --landed 1,…,17,20,21 --read` | errors: none |\n| Lines and sections of the text against `442f1bf1` | 277 new lines, each with one `shall`; no duplicate, none lost; 786 section references, one reported and right |\n| Rust | Once at the end of the turn, on the head of step 18; see that page |'
h=open(S+'16-head.md').read()
M={'@@HEAD@@':'fdccdfd1','@@OLD@@':'33 examples, 2,618 values at each; 62, 68 and 83 predicates of the old lines; faults 0',
'@@LATER@@':'all as printed, but for what is a longer table (E58, E61, CX1, CX4, CX5). Two rows that named 16 as a version that does not exist name 18 now (X4, S119)',
'@@ROWS@@':'64 examples stand on the page now, 1,031 values, 0 differ on either model',
'@@MISREAD@@':'seven are broken by an example or by one of 40 streams. **Three are noticed by nothing:** the minimum kept as printed after a refund (`OFFER-122`), the order in which a new part comes off (`OFFER-124`), and a refund that names an unposted purchase of the offer (*Words*). These three sentences rest on my reading alone.',
'@@RUNS@@':'200 runs at 16, 100 each at 17, 20 and 21, 0 wrong','@@LANE@@':'200 streams, 0 wrong','@@CHECKS@@':t}
for a,b in M.items():
    assert a in h,a; h=h.replace(a,b)
assert '@@' not in h
open(J+'steps/16.md','w').write(h.rstrip()+'\n\n## Clock\n\nBegun 1 January 2027, 00:50; committed 02:05, the last checks done 02:11. No suspend in that time by the kernel log.\n\n'+open(S+'16-annex.md').read())
p=J+'ID-PLAN.md'; x=open(p).read(); open(p,'w').write(x)
print('ok')
