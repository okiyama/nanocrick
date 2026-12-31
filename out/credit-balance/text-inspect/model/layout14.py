"""Every field, width, byte, bit and slot-byte list of the requirement lines against my model's LAYOUT and the lines that lay the slots out."""
import re,json,sys,struct,collections
sys.dont_write_bytecode=True
from cardrules import model as M
j=json.load(open(sys.argv[1])); al=j['all']
W={'B':'u8','H':'u16','I':'u32','Q':'u64','q':'i64','6s':'u48'}
T=collections.defaultdict(set)     # name -> {(width, byte)} from the lines that lay the slots out
lay=['RULES-WIRE-102','RULES-LIMIT-012','RULES-WIRE-104','RULES-WIRE-105','RULES-WIRE-106','RULES-LIFE-054','RULES-REFUND-020','RULES-REFUND-022','RULES-PAYOUT-024','RULES-PAYOUT-026','RULES-PAYOUT-027']
F=re.compile(r'`((?:WORLD|AUTH|LEDGER|STATEMENT|APPROVAL|REFUND|PAYOUT)\.\w+)`(?: \((?:bits? [^)]*? of the |bit \d+ of [^)]*?)?`([iu]\d+)`(?:,)? at byte (\d+)|, `([iu]\d+)`)?')
F1=re.compile(r'`((?:WORLD|AUTH|LEDGER|STATEMENT|APPROVAL|REFUND|PAYOUT)\.\w+)`(?: `?\w*`?)? ?\(((?:the )?)`([iu]\d+)` at byte (\d+)')
F2=re.compile(r'`((?:WORLD|AUTH|LEDGER|STATEMENT|APPROVAL|REFUND|PAYOUT)\.\w+)`, `([iu]\d+)` at byte (\d+)')
F3=re.compile(r'`APPROVAL\.(\w+)` \(`(u32)`\)')
for i in lay:
    s=al['NC-GYM-CARD-'+i][1]
    for m in F1.finditer(s): T[m[1]].add((m[3],int(m[4])))
T['APPROVAL.last_cycle']={('u8',51)}; T['APPROVAL.last_cycle_posted']={('u32',32)}; T['LEDGER.payments_owed']={('u48',32)}      # REFUND-022 and WIRE-104 in other words
T['APPROVAL.parts']={('u32',24)}; T['APPROVAL.reversed_amount']={('u32',28)}
# against my model
bad=[]; seen=0
for k,fs in M.LAYOUT.items():
    for f,(o,c) in fs.items():
        n={'REQUEST':'PAYOUT','REQ':'PAYOUT','ASK':'PAYOUT','PLACE':'PAYOUT'}.get(k.upper(),k.upper())+'.'+f
        if n in T:
            seen+=1
            if (W.get(c,c),o) not in T[n]: bad.append((n,c,o,T[n]))
print('fields in the layout lines',len(T),'also in my model',seen,'differ',bad,'kinds',list(M.LAYOUT))
def hold(ids,what):
    n=0; b=[]; raw=0
    for i in ids:
        s=al[i][1]; raw+=len(re.findall(r'`[iu]\d+`(?:,)? at byte \d+',s))
        for R in (F1,F2):
            for m in R.finditer(s):
                g=m.groups(); name,w,o=(g[0],g[-2],int(g[-1])); n+=1
                if (w,o) not in T.get(name,()): b.append((i[12:],name,w,o,sorted(T.get(name,()))))
        names=set(re.findall(r'`((?:WORLD|AUTH|LEDGER|STATEMENT|APPROVAL|REFUND|PAYOUT)\.\w+)`',s))
        for x in names:
            if x not in T: b.append((i[12:],'no such field',x))
    print(what,len(ids),'lines',n,'mentions read of',raw,'with a width and a byte, mismatches',len(b)); [print('   ',x) for x in b]
hold(list(j['add'])+list(j['ch']),'added and reworded')
base=set(json.load(open(sys.argv[2]))['new']); 
hold([i for i in al if i in base or i in j['add']],'all lines of version 14')
hold(list(al),'all lines of the head')
P=[i for i in list(j['add'])+list(j['ch']) if re.search(r'\bbytes? [\d`]|\bbits? \d|`\d+\.\.\d+`',al[i][1])]
print('lines with bare bytes or bits',len(P))
for i in P:
    s=al[i][1]; print(i[12:],re.findall(r'(?:bytes?|bits?) (?:`?[\d][^,;.(]{0,40})(?:\([^)]*\))?[^,;.]{0,40}',s))

import subprocess
G='/home/julian/Projects/nanocrick-v14-text'
g=lambda *a:subprocess.run(['git','-C',G,*a],capture_output=True,text=True).stdout
for h in ('8e963b2b','14b43681'):
    for f in g('ls-tree','-r','--name-only',h,'docs/intent/gym/card-year').split():
        for n,l in enumerate(g('show',f'{h}:{f}').split('\n'),1):
            for R in (F1,F2):
                for m in R.finditer(l):
                    q=m.groups()
                    if (q[-2],int(q[-1])) not in T.get(q[0],()): print(h,f.split('/')[-1],n,q[0],q[-2],q[-1],l[:60])
