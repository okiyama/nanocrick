import json,random,subprocess,re
exec(open('edge2.py').read().split("base='/home")[0])
N,O=json.load(open('newids.json'))
mine=re.findall(r'^((?:RULES|WORLD|PROOF|ENGINE)-\S+)',subprocess.run(['python3','edge.py'],capture_output=True,text=True).stdout,re.M)
th=['RULES-PAY-%s'%x for x in '007, 013, 016, 022, 037, 043, 044, 045, 046, 069, 114, 128, 134, 151, 183'.split(', ')]+['WORLD-%s'%x for x in '605 615 620 633 660 664'.split()]+['PROOF-%s'%x for x in '1439 1442 1453 1455 1457'.split()]+['ENGINE-OPS-103','ENGINE-OPS-104','ENGINE-TICK-055','ENGINE-TICK-059']
L=sorted(i for i in N if i not in mine and i not in th); print(len(mine),len(th),len(L),'missing',[i for i in mine+th if i not in N])
from collections import Counter; print(Counter(i.split('-')[0] for i in L))
random.seed(17)
for i in sorted(random.sample(L,30)): print(i,'*' if i not in O else '',new[i][1],'\n')
