"""Third look, point 3: five wrong values in lines that chargebacks_values.py does not read, and what of the author's evidence notices each."""
import sys; sys.argv=['x','none','/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/pl3']
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/cbinsp.ooJH/model3/plants.py').read().split("if __name__=='__main__':")[0])
CHECKS.append(('mutants',['chargebacks_prose.py','mutants'])); CHECKS.append(('old',['chargebacks_old_lines.py','1']))
f=D+'rules/chargebacks-specs.md'; print('clean copy noticed by:',run(['prose','lines','sections','values','mutants','examples','old']) or 'nothing',flush=True)
for i,o,w in [('CHARGEBACK-053','is open and has','has ended and has'),('CHARGEBACK-068','to the last day of the step','to the first day of the step'),('CHARGEBACK-082','`ended_cycle = i + 1`','`ended_cycle = i`'),
 ('CHARGEBACK-137','before the cycle close','after the cycle close'),('CHARGEBACK-147','`DISP-053`','`DISP-055`')]:
    s=open(f).read(); l=re.search(r'^- \[ \] \*\*NC-GYM-CARD-(?:RULES-)?%s\*\*.*$'%i,s,re.M)[0]; assert l.count(o)==1,(i,l.count(o)); edit(f,l,l.replace(o,w))
    try: print(i,'|',o,'->',w,'|',', '.join(run(['prose','lines','sections','values','mutants','examples','old'])) or 'NOTHING',flush=True)
    finally: open(f,'w').write(s)
