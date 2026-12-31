"""Second look, point 3: new wrong values in lines that chargebacks_values.py says it reads; first those that a pattern takes, then others in the same lines."""
import sys; sys.argv=['x','none','/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/pl3']
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/model2/plants.py').read().split("if __name__=='__main__':")[0])
S={'CHARGEBACK':D+'rules/chargebacks-specs.md','ENGINE-TICK':D+'engine/engine-specs.md'}
L=[('taken','CHARGEBACK-043','otherwise bit 0 of','otherwise bit 1 of'),('taken','CHARGEBACK-099','at most its `credited`','at least its `credited`'),('taken','CHARGEBACK-104','from 32 on except','from 36 on except'),
('taken','ENGINE-TICK-065','`0..32`','`0..36`'),('taken','CHARGEBACK-062','answer_amount >= amount','answer_amount > amount'),
('beside','CHARGEBACK-043','is clear or there was none','is set or there was none'),('beside','CHARGEBACK-057','the second before `APPROVAL','the second after `APPROVAL'),
('beside','CHARGEBACK-078','shown_on <= i <','shown_on < i <'),('beside','CHARGEBACK-045','found `FINAL_COMPLETE` set','found `FINAL_COMPLETE` clear'),('beside','CHARGEBACK-097','answer above `amount`','answer below `amount`'),
('beside','CHARGEBACK-128','was not withdrawn has','was withdrawn has'),('beside','CHARGEBACK-129','withdrawn 0 on every','withdrawn its `disputed` on every'),('beside','CHARGEBACK-041','`ended_cycle = v`','`ended_cycle = v − 1`')]
for g,i,o,w in L:
    f=S[i.rsplit('-',1)[0]]; s=open(f).read(); l=re.search(r'^- \[ \] \*\*NC-GYM-CARD-(?:RULES-)?%s\*\*.*$'%i,s,re.M)[0]
    if l.count(o)!=1: print('not one place',i,o,l.count(o)); continue
    edit(f,l,l.replace(o,w))
    try: print(g,'|',i,'|',o,'->',w,'|',', '.join(run(['prose','lines','sections','values'])) or 'NOTHING',flush=True)
    finally: open(f,'w').write(s)
