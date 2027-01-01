# Second look: my 23 document plants again, and five new ones, against every script of the author at 68cf9246.
import subprocess,os,re
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; s=open(T+'/plants.py').read(); exec(s[:s.index('def sh(')].replace("'/plant'","'/c3'")); os.environ['PYTHONHASHSEED']='0'
q=R+'proof/proof-specs.md'; w=R+'world/world-specs.md'; e=R+'engine/engine-specs.md'; y=R+'rules/mid-year-rule-specs.md'
NEW=[('n1 proof line 1421: state 2 for 3',[(q,"there shall be at the last barrier a change with `state` 3.","there shall be at the last barrier a change with `state` 2.")]),
('n2 engine line OPS-095: 16..60 for 16..64',[(e,"no operator shall write a byte in `16..64` of a CHANGE slot","no operator shall write a byte in `16..60` of a CHANGE slot")]),
('n3 mid-year paragraph: CHANGE-043 in the place of LIMIT-023',[(y,"with `CHANGE-043` in the place of `LIMIT-024`","with `CHANGE-043` in the place of `LIMIT-023`")]),
('n4 world line 616: numbered from 1',[(w,"number the changes of an account from 0 in","number the changes of an account from 1 in")]),
('n5 design section 12: 40,000 paid in the open case',[(DS,"The allowance is 60,000 again, 50,000 are paid,","The allowance is 60,000 again, 40,000 are paid,")])]
D=P+'/'+M
def run(*c): r=subprocess.run(['nice','-n','15','python3','-B',*c],cwd=D,capture_output=True,text=True); return r.returncode,r.stdout+r.stderr
CH={'values':['changes_values.py'],'prose':['-c','import sys,changes_prose as c; c.noticed=lambda *a:[]; sys.exit(not c.main())'],'lines':[T+'/c3_lines_check.py'],'sections':[T+'/c3_sections_check.py']}
base={k:run(*c) for k,c in CH.items()}; print({k:v[0] for k,v in base.items()})
n5=[('n5 row of L24 in design 12.1: 40,000 paid',[(DS,"| to 10,000 | held 60,000 | that hold reversed; credit 50,000, a new hold of 60,000 | 10,000 | 0 | L24 |","| to 10,000 | held 60,000 | that hold reversed; credit 50,000, a new hold of 60,000 | 10,000 | 40,000 | L24 |")]),
('q1 CHANGE-070: a lower number for a higher one',[(SP,"of those of them with a higher number, plus the lesser","of those of them with a lower number, plus the lesser")]),
('q2 CHANGE-070: the greater for the lesser',[(SP,"with a higher number, plus the lesser of its","with a higher number, plus the greater of its")]),
('q3 PROOF-1424: the limit of credit_limit',[(q,"states after a TICK, a test shall require it of the pipeline's `payout_limit`","states after a CHECKPOINT, a test shall require it of the pipeline's `payout_limit`")])]
import sys
for n,ed in NEW[:4]+n5+[x for x in W if x[0][:3] in sys.argv[1:]]:
    old={f:open(P+'/'+f).read() for f,_,_ in ed}; miss=[old[f].count(a) for f,a,b in ed]
    if miss!=[1]*len(ed): print(n,'| ANCHOR',miss); continue
    for f,a,b in ed: open(P+'/'+f,'w').write(old[f].replace(a,b))
    c=dict(CH); 
    if n[:3] in('e01',): c['examples']=['changes_check.py','examples']
    base.setdefault('examples',(0,None))
    r={k:run(*v) for k,v in c.items()}
    for f in old: open(P+'/'+f,'w').write(old[f])
    seen=[k for k,v in r.items() if (v[0]!=base[k][0] or k!='examples' and re.sub(r'\d\.\d+ ?s','',v[1])!=re.sub(r'\d\.\d+ ?s','',base[k][1]))]
    why=[l for l in r['values'][1].splitlines() if 'right' not in l][:1]
    print(n,'|',', '.join(seen) or 'NOTHING','|',(why or [''])[0][:150],flush=True)
