S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
import json,re
d=json.load(open(J+'id-plan.json'))['branches']
t=open(S+'plan2.txt').read().strip().split('\n\n')
log=open(S+'all5.log').read()
rows=['| Version | Branch | Own ids | Ids that move | Kinds, concerns, W, ranks that move | Places changed | To read |','|---|---|---|---|---|---|---|']
tot=[0,0,0]
for b,e in d.items():
    own=sum(i['count'] for i in e['ids'].values()); mv=sum(i['count'] for i in e['ids'].values() if i['count'] and i['old']!=i['new'])
    dn=sum(sum(x!=y for x,y in zip(k['old'],k['new'])) for k in e['dense'].values())
    m=re.search(r'%s: join/%s = \w+, (\d+) places changed, (\d+) to read'%(b,b),log)
    tot[0]+=own;tot[1]+=mv;tot[2]+=dn
    rows.append('| %s | `%s` | %d | %d | %d | %s | %s |'%(e['version'] if e['version']!=6.5 else 'year change',b,own,mv,dn,*(m.groups() if m else ('?','?'))))
rows.append('| | **all** | **%d** | **%d** | **%d** | | |'%tuple(tot))
open(J+'ID-PLAN.md','w').write(open(S+'idplan.head').read()+'## How much moves\n\nPlaces are counted with those that a branch inherited from the one below it.\n\n'+'\n'.join(rows)+'\n\n## Shared facets: own ids → final ids (end of the block)\n\n'+t[0]+'\n\n## Rules facets\n\n'+t[1]+'\n\n## Dense numbers and sections\n\n'+t[2]+'\n\nA dash in a dense column of a branch that is still being written means "nothing committed yet", not "none planned". When such a branch adds a kind or a concern, everything behind them that has not landed moves up; in the twenty minutes between two runs of `plan` this evening four branches got their first ones.\n')
print('\n'.join(rows))
