#!/usr/bin/env python3
"""plants1.py CLONE apply|run : the plants of part 1 of M2, each behind the variable PLANT. The named test must be green without and red with it."""
import os,re,subprocess,sys
R,cmd=sys.argv[1:3]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
Y='src/proof/compare/payments.rs'
EDITS=[('src/lib.rs','pub mod world;\n','pub mod world;\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
(Y,'which_is_wrong(&of_oracle)',f'which_is_wrong(&if {on("COUNTS-ALONE")} {{ limit::count_failures(case, "oracle", &oracle) }} else if {on("FIRST-MISS")} {{ of_oracle.iter().take(1).cloned().collect() }} else {{ of_oracle.clone() }})'),
('src/proof/epochs.rs','        life.map(|life| self',f'        if {on("HOLDS-LIVES-SILENT")} && life.is_none() && !self.lives.is_empty() {{ return Some(manifest_version); }}\n        life.map(|life| self'),
('src/proof/probe.rs','self.unrecorded = committed.is_none()',f'self.unrecorded = (committed.is_none() && !{on("RUN-SILENT")} || {on("RUN-ALWAYS")})'),
('src/proof/run_cmd.rs','version_line.unwrap_or_default()',f'version_line.filter(|_| !{on("PART-SILENT")}).unwrap_or_default()'),
('src/proof/run_cmd.rs','        ops.write(&tmp, text.as_bytes())',f'        let text = if {on("IN-DIGEST")} {{ finished.version_line.clone().unwrap_or_default() + &text }} else {{ text }};\n        ops.write(&tmp, text.as_bytes())')]
SIDE='proof::compare::payments::tests::limit::a_limit_case_whose_run_ends_wrong_says_whether_the_oracle_gives_what_is_stated'
FALL='version_5::check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read'
RUN='version_5::a_run_that_restores_an_epoch_without_its_record_says_by_which_version_it_judged_it'
RUNS=[('PROOF-686','COUNTS-ALONE',SIDE),('PROOF-686','FIRST-MISS',SIDE),('PROOF-685','HOLDS-LIVES-SILENT',FALL)]+[('PROOF-687',p,RUN) for p in ['RUN-SILENT','RUN-ALWAYS','PART-SILENT','IN-DIGEST','HOLDS-LIVES-SILENT']]
if cmd=='apply':
    bad=0
    for f,x,y in EDITS:
        t=open(C+f).read()
        if t.count(x)!=1: bad=1; print('NO',f,t.count(x),x)
        open(C+f,'w').write(t.replace(x,y))
    sys.exit(bad)
def test(plant,name):
    t=['--lib'] if name.startswith('proof::') else ['--test','proof-check']
    r=subprocess.run(['cargo','test','-p','nc-gym-card',*t,'--','--exact',name],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
    m=re.search(r'^test \S+ \.\.\. (ok|FAILED)$',r.stdout,re.M); w=re.search(r"panicked at .*?:\n(.*)$",r.stdout+r.stderr,re.M)
    return m and m[1],w and w[1][:160]
bad=0
for when in ('before','after'):
    for n in (SIDE,FALL,RUN):
        g=test('',n); bad+=g[0]!='ok'; print(when,g[0],n,flush=True)
    if when=='before':
        for l,p,n in RUNS:
            g=test(p,n); bad+=g[0]!='FAILED'; print(g[0],'|',l,'|',p,'|',g[1],flush=True)
print('bad',bad); sys.exit(bool(bad))
