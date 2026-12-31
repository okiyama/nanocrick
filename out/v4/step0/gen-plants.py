import re
src=open('/home/julian/Projects/nanocrick-notes/out/v3/L5/plants.py').read()
R="/tmp/claude-1000/s/932045526554/scratchpad/"
src=src.replace("R='/tmp/claude-1000/s/932045526554/scratchpad/v3attacks.ZChN/plant'","R='%s/plant'"%__import__('sys').argv[1])
src=src.replace('"""Plants:','"""From out/v3/L5/plants.py; the choice, the rows for version 4 and the mutants are of step 0. Plants:')
keep=['1086a','1086b','1086e','1087a','1087b','1088a','1088b','1088c','1089','1099a','1099b','1090','1091a','1092','1093a','1190b','1094a','1094b','1096','1189a','378a','269a','floors']
extra='''
KEEP=%r
P=[p for p in P if any(p[0].startswith(k+' ') or p[0].startswith(k+':') for k in KEEP)]
P+=[
('269c errors builds a pipeline under another name','src/proof/errors.rs','use ','#[allow(dead_code)]\\nfn other() {\\n    use nanocrick::Pipeline as Line;\\n    let _ = Line::builder;\\n}\\nuse ','=proof-sim',['assemble']),
('412d the test of determinism is ignored','tests/proof-matrix.rs','#[test]\\nfn determinism_passes_at_the_fast_scale','#[test]\\n#[ignore = "x"]\\nfn determinism_passes_at_the_fast_scale','=proof-evidence',['tiers::']),
('412e the test of errors is ignored','tests/proof-errors.rs','#[test]\\nfn the_suite_passes_at_the_scale_fast','#[test]\\n#[ignore = "x"]\\nfn the_suite_passes_at_the_scale_fast','=proof-evidence',['tiers::']),
('1095 the mutant with a memory names the case without a kill','mutants/mutants.txt','test nc-gym-card proof-kill a_run_killed_on_both_sides_of_two_late_fees_charges_each_once_and_equals_the_oracle','test nc-gym-card proof-compare fee_case_f0_holds_of_the_program_a_user_runs','=proof-evidence',['mutants::']),
('1092b the case fees of determinism runs payments','src/proof/determinism.rs','make(&needed(name)?, &first)?;','make(&needed(if name == "fees" { "payments" } else { name })?, &first)?;','proof-matrix',['added_stream']),
('v4 look back: seven cycles from cycle 13 on at version 4 alone',SE,LOOK,'current.saturating_sub(u32::from(LATE_FEE_CYCLES) + u32::from(current > 12 && self.k.rules_version() == 4))..current','settle',['fees']),
]
# Mutants of the list, applied as `attack mutants` applies them: the named test has to fail, the silent one to pass.
for entry in open(C+'mutants/mutants.txt').read().split('\\nmutant ')[1:]:
    i=entry.split('\\n',1)[0]
    if i not in ('M-FEE-MEMORY','M-OWED-MEMORY','M-FEE-AFTER-CLOSE','M-FEE-CLEARED-AFTER-THE-STEP','M-FEE-DUE-TESTS-FIRST','M-FEE-AT-VERSION-2'): continue
    line=lambda w: (re.findall(r'^'+w+' (.*)$',entry,re.M) or [None])[0]
    body=entry.split('\\nfind\\n',1)[1]; f,r=body.split('\\nreplace\\n',1)
    take=lambda t: '\\n'.join(l[1:] for l in t.split('\\n') if l.startswith('|'))
    r=r.split('\\n\\n',1)[0]
    for what in ('test','silent'):
        if line(what):
            _,target,name=line(what).split()
            P.append((f'mutant {i} {what}',line('file').replace('gym/card-year/',''),take(f),take(r),target,[name]))
''' % keep
i=src.index("OUT=R+'/target/planted'")
src=src[:i]+extra.lstrip('\n')+src[i:]
open(__import__('sys').argv[2],'w').write(src)
