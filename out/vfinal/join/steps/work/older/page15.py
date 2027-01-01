import re,sys
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R=S+'reports/15-docs/'; rows={}
for n in '123456789':
    for k,c,r in re.findall(r'^(\S+) exit (\d+) \d+ s: *(.*)$',open(R+'A'+n).read(),re.M): rows[k]=(c,r)   # the last run of each stands
NOTE={'pay-misread':'60 misreadings, each broken by an example; 7 show on none of the 60 streams, as in the text\'s own run (9 on 36), and the script ends with 1 for that'}
bad=[k for k,(c,_) in rows.items() if c!='0' and k not in NOTE]; print('runs',len(rows),'bad',bad)
if bad and '-f' not in sys.argv: sys.exit(1)
last=lambda f: open(R+f).read().strip().split('\n')
t='## Checks\n\nScripts under `gym/card-year/third-model/`, each run again after the last change of what it reads; the last line of each output. Exit 0 but where said.\n\n| Check | Last line |\n|---|---|\n'+'\n'.join('| `%s` | %s |'%(k,NOTE.get(k,r.replace('|','/')[:170])) for k,(c,r) in rows.items())
t+='\n| `joined_check.py --landed 1,…,15,17,20,21 --read` | errors: none; of 78 lists that skip a landed version I read the 22 that lack 15, and they are right |\n| lines and sections of the text (`lines_check.py`, `sections_check.py` against `449a2433`) | 352 new lines, each with one `shall` and cited; no duplicate, none lost; 731 section references good |\n| Rust | @@RUST@@ |'
old=open(R+'old.txt').read(); o='; '.join('%s: %s examples, %s values, %s predicates'%m for m in re.findall(r'version (\d+) : (\d+) examples, (\d+) values, (\d+) predicates',old))+'; '+re.search(r'faults: \d+',old)[0]
pays=re.search(r'(\d+) runs, (\d+) wrong',open(R+'pay15.txt').read()); pays='%s runs at 15, %s wrong'%pays.groups()
ro=re.search(r'model B (\d+) examples, (\d+) values; (\d+) differ',open(R+'rows.txt').read())
h=open(S+'15-head.md').read()
for a,b in {'@@H14@@':'449a2433','@@HEAD@@':sys.argv[1],'@@OLD@@':o,'@@OLD9@@':open(S+'old9.txt').read().strip(),'@@LATER@@':'all as printed, but for what is a longer table (E58, E61, CX1, CX4, CX5); the pages of 13 and 14 were played with held money taken as 0, since a payment beyond what is owed gives no room from 15 on','@@ROWS@@':'the page has now %s examples and %s values, %s differ on either model'%ro.groups(),'@@PAYOUTS@@':pays,'@@CHECKS@@':t,'@@RUST@@':sys.argv[2]}.items():
    assert a in h,a; h=h.replace(a,b)
assert '@@' not in h
open(J+'steps/15.md','w').write(h.rstrip()+'\n\n## Clock\n\nBegun 31 December, about 22:10, beside the checks of step 14; '+open(S+'clock15.txt').read().strip()+'\n\n'+open(S+'15-annex.md').read())
print('ok')
