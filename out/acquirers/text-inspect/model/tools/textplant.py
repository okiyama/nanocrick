"""My errors planted in the text (examples, design, decision, proof tables): does acquirers_check.py examples or acquirers_prose.py notice?  Works in a clone; restores each file.
textplant.py CLONE"""
import sys,os,subprocess
C=os.path.abspath(sys.argv[1]); T=C+'/docs/intent/gym/card-year/'; M=C+'/gym/card-year/third-model/acquirers'
env=dict(os.environ,PYTHONDONTWRITEBYTECODE='1')
run=lambda *a: subprocess.run(['python3',*a],cwd=M,env=env,capture_output=True,text=True)
E='rules/acquirers-examples.md';G='rules/acquirers-design.md';K='decisions/acquirers.md';F='proof/proof-design.md';S='rules/acquirers-specs.md'
P=[(E,"| 1 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, bank 1 | dead letter, reason 11 |","| 1 Jan 12:20 | `CLEARING`: slot 9, 10,000, `part` 0, `more` 0, bank 1 | dropped |",'an outcome at intake'),
(E,"The hold began at 10:00 on 1 January. At 00:00 on 8 January it is 6 days and 14 hours old","The hold began at 10:00 on 1 January. At 00:00 on 8 January it is 5 days and 14 hours old",'a small number in a sentence'),
(E,"Bank 3 is owed 10,000 that bank 1 claimed.","Bank 1 is owed 10,000 that bank 3 claimed.",'two banks exchanged in a sentence'),
(E,"The refunds are booked to bank 3, that of merchant 77.","The refunds are booked to bank 2, that of merchant 77.",'a bank in a sentence'),
(E,"The mark is `OVER_CLEARED`","The mark is `AFTER_END`",'the name of a mark'),
(E,"Both dead letters leave the approval as it was, and part 0 stays free","Both dead letters leave the approval as it was, and part 1 stays free",'a part number in a sentence'),
(G,"| a step posts `d` to an approval | `−d` | `+d` to the approval's bank |","| a step posts `d` to an approval | `+d` | `−d` to the approval's bank |",'the signs of a posting'),
(G,"With 4 issuers and 3 acquirers the table is 8 slots longer.","With 4 issuers and 3 acquirers the table is 7 slots longer.",'the length of the table'),
(G,"| HR-Q2 | A request from the wrong bank | no route, code 4;","| HR-Q2 | A request from the wrong bank | no route, code 3;",'a code in a house rule'),
(G,"is owed to the bank of merchant 77 (example RQ9)","is owed to the bank of merchant 77 (example RQ7)",'an example cited for another rule'),
(G,"finds 11,000, and names the slot","finds 12,000, and names the slot",'a sum in a sentence'),
(G,"VQ3 adds up the approvals of bank 1","VQ4 adds up the approvals of bank 1",'the invariant that finds it'),
(G,"`Q` is the number of acquirers, `1 ..= 65,534`","`Q` is the number of acquirers, `1 ..= 65,535`",'the bound of Q'),
(G,"| `Y0 + I + q − 1` | PARTY of acquirer `q`","| `Y0 + I + q` | PARTY of acquirer `q`",'the slot of an acquirer'),
(K,"| 78 for 12,000, then the true 10,000 | charged 12,000; bank 1 is owed | charged 12,000, marked","| 78 for 12,000, then the true 10,000 | charged 10,000; bank 1 is owed | charged 12,000, marked",'an amount in a case of the decision'),
(K,"owes 60,000 for returned goods, late fee 2,500","owes 60,000 for returned goods, late fee 3,500",'the late fee of a case'),
(F,"| RQ2, epoch 2 | — | 9 and 11 | `acquirer` | 3 and 2 | 2 and 3 | VQ2 |","| RQ2, epoch 2 | — | 9 and 11 | `acquirer` | 3 and 2 | 2 and 3 | VQ3 |",'the invariant of a planted image'),
(F,"| A refund moves no position | RQ16 |","| A refund moves no position | RQ1 |",'the case of a mutant'),
(F,"**36 acquirer streams**","**37 acquirer streams**",'the number of streams'),
(F,"| right after the commit of epoch 2 | 2 | book the waiting 5,000 once","| right after the commit of epoch 2 | 2 | book the waiting 6,000 once",'an amount in the kill plan'),
(S,"shall give response code 4 (`DECLINED_NO_ROUTE`), also when the account is not open, the limit","shall give response code 5 (`DECLINED_NO_ROUTE`), also when the account is not open, the limit",'a code in a requirement line'),
(S,"0xBB31F9F0","0xBB31F9F1",'a CRC in a requirement line'),
(S,"to `S / DAY_NS − 1`, also when","to `S / DAY_NS`, also when",'the closed day in a requirement line')]
# P=[P[0]]+P[5:]  (used to go on after a stop)
print('unchanged text:',run('/tmp/claude-1000/s/932045526554/scratchpad/acq-inspect-i80e/w/prosefast.py').returncode,run('acquirers_check.py','examples').returncode,flush=True)
for f,a,b,what in P:
    t=open(T+f,encoding='utf-8').read()
    if t.count(a)!=1 and what!='an outcome at intake': print('NOT PLANTED',what,t.count(a)); continue
    open(T+f,'w',encoding='utf-8').write(t.replace(a,b,1))
    try:
        seen=[]
        if f==E and run('acquirers_check.py','examples').returncode: seen.append('examples')
        if (env.update(MUT='1') if f==F and 'mutant' in what else env.update(MUT='')) or run('/tmp/claude-1000/s/932045526554/scratchpad/acq-inspect-i80e/w/prosefast.py').returncode: seen.append('prose')
    finally: open(T+f,'w',encoding='utf-8').write(t)
    print(f.split('/')[-1],'|',what,'|',' and '.join(seen) or 'NOBODY',flush=True)
