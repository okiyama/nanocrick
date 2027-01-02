"""Step 19: the folder acquirers/.  usage: lane.py CLONE"""
import sys,os,shutil
J=sys.argv[1]+'/gym/card-year/third-model/acquirers/'; BAD=[0]
def ed(f,*p):
    t=open(J+f,encoding='utf-8').read()
    for a,b,*n in p:
        if t.count(a)!=(n[0] if n else 1): BAD[0]+=1; print('!!',f,t.count(a),a[:120]); continue
        t=t.replace(a,b)
    open(J+f,'w',encoding='utf-8').write(t)
ed('acquirers_check.py',('regular in turn: version 19 beside version 9 on the same stream without the banks (ACQUIRER-006)','regular in turn: version 19 beside version 18 on the same stream without the banks (ACQUIRER-006)'),
 ("make({**d, 'R': 9}), make(d)","make({**d, 'R': 18}), make(d)"),('beside_nine','beside_below',2),
 ('python3 acquirers_check.py write [N], vectors   writes vectors.json from N streams; both models against it','python3 acquirers_check.py write, vectors   makes vectors.json, or checks it, with the joined models (../joined/joined_vectors.py)'))
t=open(J+'acquirers_judge.py',encoding='utf-8').read(); a=t.index('# -- vectors ---'); a=t.index('\n',a)+1
t=t[:a]+"""def write():
    return five.joined('write', 'acquirers')


def vectors():
    return five.joined('check', 'acquirers')
"""
open(J+'acquirers_judge.py','w',encoding='utf-8').write(t)
ed('acquirers_judge.py',('{(17, 1, 1): 1}','{(17, 40, 1): 1}'),('import json\n',''))
ed('acquirers_world.py',('version 19 beside version 9 on the set','version 19 beside version 18 on the set'),("'version 19 beside version 9:'","'version 19 beside version 18:'"),('beside_nine','beside_below'))
ed('acquirers_prose.py',("PROOF = PROOF[PROOF.index('## 29. Rules Version 19'):]","PROOF = PROOF[PROOF.index('## 29. Rules Version 19'):PROOF.index('## 30. ')]"),
 ("        groups = [[int(x) for x in","        groups = [[int(x) - ex.BETWEEN * (int(x) >= 207) for x in"),
 (".replace('Y0', '(1 + A * (2 + C + N + F))')",".replace('PARTIES', '(1 + A * (2 + C + N + F))')"),
 (r"\| `(Y0 [^`=.]+)` \| PARTY of",r"\| `(PARTIES [^`=.]+)` \| PARTY of",2),
 (r"(r'response code (\d) \(`DECLINED_NO_ROUTE`\)', line(specs, 24))",r"(r'use (\d) \(`DECLINED_NO_ROUTE`\)', line(specs, 24))"),(r"(24, r'response code (\d) \(')",r"(24, r'use (\d) \(')"))
v=os.path.dirname(os.path.abspath(__file__))+'/vectors/'
for f in 'acquirers','entry-limits','card-numbers':
    if os.path.exists(v+f+'.json'): shutil.copy(v+f+'.json',sys.argv[1]+'/gym/card-year/third-model/'+f+'/vectors.json')
print('lane bad',BAD[0])
