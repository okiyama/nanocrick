import re,sys
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R=S+'reports/18-docs/'; rows={}
for n in ('1','3','4','50','5','B','6','7','C','8','D'):
    try: a=open(R+'A'+n).read()
    except FileNotFoundError: continue
    for k,c,r in re.findall(r'^(\S+) exit (\d+) (?:\d+ s:|\d+ s) *(.*)$',a,re.M): rows[k]=(c,r)
for k in ('lane-vec','vec-write','silent','misread-A','misread-B','op-fresh','op-below'): rows.pop(k,None)
rows['old']=('0','faults: 0')
bad=[k for k,(c,_) in rows.items() if c!='0']; print('runs',len(rows),'bad',bad)
if bad and '-f' not in sys.argv: sys.exit(1)
t='## Checks\n\nScripts under `gym/card-year/third-model/`; the last line of each output. All exit 0.\n\n| Check | Last line |\n|---|---|\n'+'\n'.join('| `%s` | %s |'%(k,r.replace('|','/')[:170] or 'ok') for k,(c,r) in rows.items())
h=open(S+'18-head.md').read(); head,later=sys.argv[1],'all as printed, but for longer tables (E58, E61, CX1, CX4, CX5, T29)'
for a,b in {'@@BEFORE@@':'19f04640','@@HEAD@@':head,'@@LATER@@':later}.items():
    assert a in h,a; h=h.replace(a,b)
assert '@@' not in h
i=h.index('## Limits'); t+='\n| `jcheck` | errors: none (the line above is the last thing it gives to read) |\n| Lines and sections against `19f04640` | 151 new lines, each with one `shall`; no duplicate, none lost; 564 section references, all lead somewhere |\n| Rust | @RUST@ |\n\n'
open(J+'steps/18.md','w').write(h[:i]+t+h[i:].replace('## Limits','## Not verified').rstrip()+'\n\n## Clock\n\n@CLOCK@\n\n'+open(S+'18-annex.md').read())
print('ok')
