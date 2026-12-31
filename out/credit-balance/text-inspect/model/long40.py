"""40 of the 237 older lines that the author read only in part. The author does not list them, only their number by area and that they are long:
so the longest 37 (rules), 9 (engine), 11 (world), 180 (proof) of the unbounded [x] lines, in that order by length, and every sixth from the third on."""
import json,collections,sys
D='/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.N1A5/'
j=json.load(open(D+'unb.json')); al=json.load(open(D+'second.json'))['all']
L=collections.defaultdict(list)
for i in j['cat']['higher']+j['cat']['none']: L[i[12:].split('-')[0]].append((-len(al[i][1]),i))
S=[i for k,n in (('RULES',37),('ENGINE',9),('WORLD',11),('PROOF',180)) for _,i in sorted(L[k])[:n]]
P=S[2::6][:40]; print(len(S),len(P))
for i in P: print(al[i][1][6:].replace('NC-GYM-CARD-',''),'\n')
