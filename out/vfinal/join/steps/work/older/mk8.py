S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
h=open(S+'8-head.md',encoding='utf-8').read()
ch='''| `standin_docs.py lines`, `facts`, `planted` | ok |
| `change_docs.py lines`, `facts` | ok |
| `interest_check.py examples`, `vectors`, `planted` | 69 of 69 in both models, 2,391 values; 110 vectors, 0 differences; every planted image is found by its invariant alone; `raised`: 0 of 1,897 not noticed |
| `parts_check.py`, `standin_check.py`, `change_check.py`: `examples` | 47 of 47, 72 of 72, 33 of 33, each in both models |
| `interest_prose.py`, `parts_prose.py` | right; 0 of 441 and 0 of 693 raised numbers not noticed |
@@MIS@@'''
import sys
h=h.replace('@@CHECKS@@',ch).replace('@@MIS@@',sys.argv[1]).replace('@@END@@',sys.argv[2]).replace('@@MODELS@@',sys.argv[3])
a=open(S+'reports/8-rules.md',encoding='utf-8').read().split('\n',1)[1]; b=open(S+'reports/8-world-proof.md',encoding='utf-8').read().split('\n',1)[1]
d=lambda t:'\n'.join('#'+l if l.startswith('#') else l for l in t.split('\n'))
open(J+'steps/8.md','w',encoding='utf-8').write(h+'\n## Annex: `rules/`, the list of the helper\n'+d(a)+'\n## Annex: `world/` and `proof/`, the list of the helper\n'+d(b))
