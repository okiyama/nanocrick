"""classify.py: which lines marked on cc/v5 go back to [ ], by the text that stands on cc/v6. Writes reopened.txt, REOPENED.md's table and KEPT table.
Read by hand: all 372 lines the line rewords and every marked line of cc/v5 that names an open range of versions. KEEP and FROM are the result of that reading."""
import re,collections
from specs3 import *
ts,(b,o,t)=load()
def num(s):
    out=[]
    for x in s.split():
        f,r=x.split(':'); 
        for p in r.split(','): 
            a,*z=p.split('-'); out+=[f'{P}{f}-{n:03}' for n in range(int(a),int(z[0] if z else a)+1)]
    return set(out)
LOW=num('ENGINE-OPS:10,14,15,18,69,71,77 ENGINE-TICK:1,31,36,38 ENGINE-SETTLE:86 ENGINE-RUN:211,213,214,224 RULES-LIFE:27,31,34,37 '
 'RULES-LIMIT:6,12,13,14,32,36,37,42,48 RULES-WIRE:40,82,96,110 RULES-SETTLE:26,27 RULES-INV:8,10,16,17 WORLD:59,171 '
 'WORLD:113,121,127,128,191,223,225,278,286,359,383,389,425,439')
EXC=num('ENGINE-OPS:11,20,23,62,63,64 ENGINE-TICK:3,4,14 ENGINE-RUN:54,56,71 PROOF:1021,537,425,427,994,56,57,983,995,429,61,65,186,194,754,195,221 '
 'RULES-WIRE:20,72,73,78 RULES-AUTH:10,29,33,39 RULES-SETTLE:5,42,44 RULES-STMT:25 RULES-INV:23 WORLD:53,54,55,237,88,212,214,222,124')-num('WORLD:88')
EDGE=num('ENGINE-RUN:36,145,146,148 PROOF:577,597,666 RULES-WIRE:124 WORLD:132,243,244,280,287,304,305,312,313,344,374,409')
FROM={i:v for v,s in {7:'RULES-WIRE:83,84,85,115 WORLD:68,390',11:'RULES-WIRE:16',13:'WORLD:10,11',15:'WORLD:301','year change':'PROOF:174 ENGINE-RUN:45'}.items() for i in num(s)}
WHY={k:v for s,v in {
 'PROOF:174':'the image `PROOF-1405` names is one of a changed year of two manifests',
 'ENGINE-RUN:45':'four checks of a successor manifest stand in the order',
 'ENGINE-RUN:4':'names the four stand-in parameters and those of 9 and 14',
 'PROOF:397':'P6 is now the latency of stand-in decisions of `standin` at version 6',
 'ENGINE-TICK:15,37':'says "at every `R`"','ENGINE-OPS:6,7':'the checks "for the run\'s `R`", so at every one; §3.4 has those of the later kinds','ENGINE-OPS:42':'says "at every `R`"',
 'WORLD:5,216':'names the sections of the settings of versions 6 to 17 (from §2.8 on)',
 'RULES-WIRE:83':'accepts the parts, rates, kinds and presentations of 7, 8, 10 and 13',
 'RULES-WIRE:84,85,115':'names the record kind `REVERSAL`','RULES-WIRE:16':'names two fields of the DISPUTE slot',
 'WORLD:68':'numbers the messages of reversals, refunds, payout requests and take-backs','WORLD:10,11':'another count of requests from 13 on',
 'WORLD:301':'another field differs at 15','WORLD:390':'holds at 7 as well'}.items() for k in num(s)}
HI=re.compile(r'(?:`R`|[Vv]ersion|`R`\)|`rules_version`|version of \w+|parameters) (?:\w+ ){0,6}?\d(?:, \d)* (?:or|and) higher')
OPEN=num('ENGINE-OPS:6,7,42 ENGINE-RUN:209 PROOF:590 WORLD:349')
txt=lambda i:o[i][1] if i not in t or o[i][1]!=b.get(i,(0,o[i][1]))[1] else t[i][1]
rew={i for i in t if i in b and t[i][1]!=b[i][1]}
marked={i for i in o if o[i][0]=='x'}
assert len(rew)==372 and (LOW|EXC|EDGE|set(FROM)|set(WHY))-OPEN<=rew,(LOW|EXC|EDGE|set(FROM)|set(WHY))-OPEN-rew
assert not any(int(n)>5 for i in LOW for n in re.findall(r'\b(\d+) or lower',txt(i)))
assert not LOW&EXC and not (LOW|EXC)&EDGE
re1={i for i in rew&marked if i not in LOW|EXC}; re2={i for i in marked-rew if HI.search(txt(i)) or i in OPEN}
def to(i):
    x=txt(i); v=[int(n) for n in re.findall(r'(?<![\d.,§-])(\d{1,2})(?= or lower)',x)]+[int(n)-1 for n in re.findall(r'(?:lower than|version below|< ?) ?(1[0-9])\b',x)]
    v+=[int(n) for n in re.findall(r'(?:`R`|`R` is|version is|manifest is) \d to (\d{1,2})\b',x)]+[int(n) for n in re.findall(r'\d(?:, \d)* or ([67])\b,',x)]+[int(n) for n in re.findall(r'18, 20 (?:or|and) (21)',x)]
    v=[n for n in v if 5<n<22]
    if (HI.search(x) or 'every `R`' in x) and not v: return 'no end'
    return str(max(v)) if v else 'see text'
# opened after the fresh reader's page, by hand; no pattern above finds them
READER=''.join(f'{i}\t{c}\t{v}\t{e}\t{w}\n' for i,c,v,e,w in [
 ('RULES-AUTH-052','reader',6,'no end','says "`R` >= 2" without an end'),
 ('RULES-AUTH-054','reader',6,'no end','says "`R` >= 2" without an end'),
 ('ENGINE-RUN-137','reader','year change','see text','step 4 of the start checks passes a successor manifest with its `first.manifest`; the program refuses `format` 2'),
 ('ENGINE-RUN-222','reader','year change','see text','as ENGINE-RUN-137, over the steps 1 to 8'),
 ('PROOF-573','reader','year change','see text','the files of a run directory now include `first.manifest`, which `export --out` does not protect')])
if __name__=='__main__':
    fam=lambda i:re.match(r'(.*)-\d+$',i[len(P):])[1]
    key=lambda i:(['RULES-LIFE','RULES-LIMIT','RULES-WIRE','RULES-AUTH','RULES-SETTLE','RULES-STMT','RULES-INV','ENGINE-OPS','ENGINE-TICK','ENGINE-SETTLE','ENGINE-RUN','WORLD','PROOF'].index(fam(i)),int(i.rsplit('-',1)[1]))
    cls=lambda i:'edge' if i in EDGE else 'open-ended' if i in re2 else 'reworded'
    al=sorted(re1|re2,key=key)
    open('reopened.txt','w').write(''.join(f'{i[len(P):]}\t{cls(i)}\t{FROM.get(i,6)}\t{to(i)}\t{WHY.get(i,"")}\n' for i in al))
    open('reopened.txt','a').write(READER)   # the counts printed below are of the 430 alone
    print(len(al),collections.Counter(map(cls,al)),collections.Counter(str(FROM.get(i,6)) for i in al),collections.Counter(to(i) for i in al))
    print(collections.Counter(fam(i) for i in al)); print('kept low',len(LOW&marked),'exc',len(EXC&marked),'rew marked',len(rew&marked))
    for i in al:
        if to(i)=='see text': print('no to:',i[len(P):],txt(i)[:150])
    for i in sorted(LOW|EXC,key=key): print('KEPT',i[len(P):],'|',re.sub(r'\s+',' ',txt(i))[:170])
