"""Own errors planted in the TEXT; which of the author's checks notices. Works on a private copy of the tree."""
import os, re, subprocess, sys, shutil
S='/tmp/claude-1000/s/932045526554/scratchpad/v9insp.q87z'; T=S+'/wtp'
if not os.path.exists(T): shutil.copytree(S+'/wt',T)
D=T+'/docs/intent/gym/card-year/'
P=[('rules/refunds-examples.md',None),]
def swap(f,old,new,nth=0):
    s=open(D+f,encoding='utf-8').read(); i=-1
    for _ in range(nth+1): i=s.index(old,i+1)
    return s[:i]+new+s[i+len(old):]
C=[ # file, old, new, nth occurrence, what
('rules/refunds-specs.md','`1 <= primary_value <= 99,999,999`','`1 <= primary_value <= 9,999,999`',0,'REFUND-016: greatest amount a digit short'),
('rules/refunds-specs.md','−(65,535 + F) × 99,999,999','−65,535 × 99,999,999',0,'REFUND-024: floor of the balance without F'),
('rules/refunds-specs.md','0x5C7F6E1A','0x5C7F6E1B',0,'REFUND-018: known CRC'),
('rules/refunds-specs.md','reserved bytes 60 to 63','reserved bytes 61 to 63',0,'REFUND-020: reserved bytes'),
('rules/refunds-specs.md','(`u8` at byte 51)','(`u8` at byte 50)',0,'REFUND-004: offset of last_cycle'),
('rules/refunds-design.md','| set `year`, 366 days | 752.1 | 24.8 | 66 |','| set `year`, 366 days | 752.1 | 24.8 | 68 |',0,'design 3: default places of the year'),
('rules/refunds-design.md','60,000 on the statement and a new purchase of 60,000 returned: the minimum is due (RF2)','60,000 on the statement and a new purchase of 60,000 returned: nothing is due (RF2)',0,'design 7.4: outcome of RF2 turned round'),
('rules/refunds-design.md','makes the table about 6% longer','makes the table about 16% longer',0,'design 3: growth of the table'),
('rules/refunds-design.md','A clear','A clear',0,None),
('decisions/refunds.md','For the year it is 66','For the year it is 86',0,'decision: places of the year'),
('decisions/refunds.md','Charges 2,500 to somebody','Charges 3,500 to somebody',0,'decision: the fee of newest first'),
('decisions/refunds.md','| passes | **fee on a returned purchase** |','| fee | **fee on a returned purchase** |',0,'decision: table of options, row c'),
('proof/proof-design.md','so the suite has **60 refund streams**','so the suite has **61 refund streams**',0,'proof 18.3: number of streams'),
('proof/proof-design.md','| `credited_day` is the day of the TICK | RF12 |','| `credited_day` is the day of the TICK | RF8 |',0,'proof 18.7: a mutant with an example that does not show it'),
('proof/proof-design.md','| RF2, epoch 11 | — | 17 | `credited_day` | 21,193 | 21,194 |','| RF2, epoch 11 | — | 17 | `credited_day` | 21,192 | 21,194 |',0,'proof 18.4: right value of a planted image'),
('proof/proof-design.md','when the handler returns from the TICK of 25 January 00:00 | 25 |','when the handler returns from the TICK of 25 January 00:00 | 24 |',0,'proof 18.6: surviving epoch'),
('proof/proof-design.md','ask for 2,000 again','ask for 2,500 again',0,'proof 18.6: amount asked for'),
('proof/proof-design.md','payments 0, refunds 60000, minimum due 3125, late fee 2500','payments 0, refunds 60000, minimum due 3175, late fee 2500',0,'proof 18.1: the printed statement line'),
('world/world-design.md','| 73 | `refund_amount_out_of_range` | refunds | the refund | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W12 |','| 73 | `refund_amount_out_of_range` | refunds | the refund | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W24 |',0,'world 16.5: what kind 73 breaks'),
('world/world-design.md','It is 26 for `slice` and 66 for `year`','It is 26 for `slice` and 64 for `year`',0,'world 16.1: default places'),
('world/world-design.md','refund_permille = 850','refund_permille = 800',0,'world 16.1: a value of the set refunds'),
('world/world-design.md','and eleven more. Seven are parameter lines','and twelve more. Seven are parameter lines',0,'world 16.3: number of lines'),
('engine/engine-specs.md','for which `1 + A × (2 + C + N + F)` exceeds `2^32 − 1`','for which `1 + A × (2 + C + N + F)` exceeds `2^31 − 1`',0,'RUN-237: greatest table'),
('rules/refunds-examples.md','30 Dec','30 Dec',0,None),
('rules/refunds-examples.md','The table has `1 + 2 × (2 + 2 + 4 + 4) = 25` slots','The table has `1 + 2 × (2 + 2 + 4 + 4) = 27` slots',0,'examples, head: length of the table'),
('rules/refunds-examples.md','is due on 24 January. `statement(0, 1)`','is due on 25 January. `statement(0, 1)`',0,'examples, head: the due day'),
('rules/refunds-examples.md','the good one of 15 January is credited','the good one of 15 January is not credited',0,'RX1: a sentence turned round'),
('rules/refunds-examples.md','Slot 13 is an approval of account 1','Slot 13 is an approval of account 0',0,'RX1: owner of a slot'),
('rules/refunds-examples.md','| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |','| 10 Jan 11:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |',0,'RF1: time of a record'),
('rules/refunds-interest-examples.md','`R = 9`','`R = 7`',0,'pair examples: a rules version'),
]
env=dict(os.environ,PYTHONDONTWRITEBYTECODE='1'); M=T+'/gym/card-year/third-model/refunds'
def checks(f):
    out=[]
    runs=[['refunds_prose.py']]
    if f.endswith('refunds-examples.md'): runs=[['refunds_check.py','examples'],['refunds_prose.py']]
    if 'interest' in f: runs=[['refunds_interest.py'],['refunds_prose.py']]
    for r in runs:
        p=subprocess.run([sys.executable,*r],cwd=M,env=env,capture_output=True,text=True)
        if p.returncode: out.append(r[0]+' '+' '.join(r[1:]))
        if out: break
    return out
if __name__=='__main__':
    for f,o,n,k,w in C[int(sys.argv[1])::int(sys.argv[2])]:
        if not w: continue
        keep=open(D+f,encoding='utf-8').read()
        try: t=swap(f,o,n,k)
        except ValueError: print('NOT FOUND',w,flush=True); continue
        open(D+f,'w',encoding='utf-8').write(t)
        try: r=checks(f)
        finally: open(D+f,'w',encoding='utf-8').write(keep)
        print(('noticed by '+', '.join(r)) if r else 'NOT NOTICED','|',w,flush=True)
