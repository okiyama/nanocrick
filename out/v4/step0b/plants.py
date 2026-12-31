#!/usr/bin/env python3
"""plants.py CLONE apply|run : one build with every plant behind the variable PLANT; each named test must go red."""
import os,subprocess,sys
R,cmd=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
EDITS=[
('src/lib.rs','pub mod world;\n','pub mod world;\n\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
('src/run/inputs.rs','    if !RULES_VERSIONS.contains(&rules_version) {\n        return refuse(unknown_version(rules_version));',f'    if !RULES_VERSIONS.contains(&rules_version) || ({on("REFUSE-3")} && rules_version == 3) || ({on("REFUSE-4")} && rules_version == 4) {{\n        return refuse(unknown_version(rules_version));'),
('src/world/params.rs','        if let Some(fees) = self.rules.late_fees() {\n            fees.validate()?;',f'        if let Some(fees) = self.rules.late_fees().filter(|_| !({on("RANGE-4")} && matches!(self.rules, Rules::V4(..)))) {{\n            if {on("LIMIT")} {{\n                fees.values().into_iter().try_for_each(|(name, cents)| within(name, cents, 0..=65_534))?;\n            }}\n            fees.validate()?;'),
('src/run/constants.rs','pub fn run_tag(manifest: &Manifest) -> u64 {\n','''pub fn run_tag(manifest: &Manifest) -> u64 {
    use crate::world::Rules;
    let mut manifest = manifest.clone();
    manifest.params.rules = match manifest.params.rules {
        Rules::V4(payments, fees, _) if crate::plant("TAG-3-4") => Rules::V3(payments, fees),
        Rules::V3(payments, _) if crate::plant("TAG-2-3") => Rules::V2(payments),
        other => other,
    };
'''),
('src/run/constants.rs','    let params = RunParams {\n','    let cut = |cents: u32| if crate::plant("RANGE-4") { cents & 0xFFFF } else { cents };\n    let (late_fee_first, late_fee_repeat) = (cut(late_fee_first), cut(late_fee_repeat));\n    let params = RunParams {\n'),
('src/run/constants.rs','        rules_version: manifest.rules_version(),\n','        rules_version: match manifest.rules_version() {\n            4 if crate::plant("RUN-4-AS-3") => 3,\n            3 if crate::plant("RUN-3-AS-2") => 2,\n            other => other,\n        },\n'),
('src/run/sinks.rs','        let mut present = storage.exists(&path).map_err(io)?;\n','        let mut present = storage.exists(&path).map_err(io)?;\n        if crate::plant("LINK") && std::fs::symlink_metadata(&path).is_ok() {\n            present = path.exists();\n        }\n'),
('src/proof/check.rs','(input.constants.rules_version() >= 2, input.constants.rules_version() >= 3);',f'(input.constants.rules_version() >= 2, input.constants.rules_version() >= 3 || ({on("V24-AT-2")} && input.constants.rules_version() == 2));'),
('src/proof/report_cmd.rs','                *this_year += u64::from(s.late_fee());\n',f'                if !{on("YEAR")} {{\n                    *this_year += u64::from(s.late_fee());\n                }}\n'),
('src/proof/report_cmd.rs','late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));\n',f'late fee up to {{}}", s.late_fee(), amounts.first.max(amounts.repeat));\n                if {on("NO-UP-TO")} && s.minimum_due() == 0 {{\n                    text.truncate(text.rfind(", late fee up to").unwrap());\n                }}\n'),
]
S='a_stopped_run_is_not_resumed_under_another_rules_version'
F='an_image_of_the_same_stream_under_another_rules_version_is_foreign'
L='a_manifest_of_a_rules_version_from_1_to_4_passes_the_check_of_its_lines'
G='a_manifest_of_version_3_or_4_with_a_late_fee_out_of_range_is_refused_and_one_at_the_limit_runs'
V='a_manifest_of_rules_version_3_or_4_runs_the_same_stream_under_a_version_that_notes_overtaken_payments'
H='a_manifest_of_rules_version_4_ends_the_hold_that_one_of_version_3_keeps'
D='beside_an_image_file_a_dangling_link_in_the_place_of_a_sink_is_left_as_it_is'
B='below_version_3_neither'; T='a_statement_of_version_3_shows_the_fee_the_total_and_the_greater_amount_before_the_mark'
Y='fees_this_year_adds_up_the_fees_of_the_account_by_the_year_of_the_closing_day'
lib,a,s,c,p='--lib','run-assemble','run-start','proof-check','proof-core'
RUNS=[('REFUSE-3',lib,L),('REFUSE-4',lib,L),('TAG-2-3',a,F),('TAG-3-4',a,F),('TAG-2-3',s,S),('TAG-3-4',s,S),('RANGE-4',s,G),('LIMIT',s,G),
 ('RUN-3-AS-2',s,V),('RUN-4-AS-3',s,H),('LINK',s,D),('V24-AT-2',c,B),('NO-UP-TO',p,T),('YEAR',p,Y)]
def test(plant,target,name):
    t=[target] if target==lib else ['--test',target]
    r=subprocess.run(['cargo','test','-p','nc-gym-card',*t,'--',name],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
    o=r.stdout; res=[l for l in o.splitlines() if l.startswith('test result')]
    why=[l for l in o.splitlines() if 'panicked at' in l]
    return r.returncode,(res or [r.stderr[-300:]])[-1][:60],(why or [''])[0][:150]
if cmd=='apply':
    for f,x,y in EDITS:
        t=open(C+f).read(); assert t.count(x)==1,(f,t.count(x),x[:70]); open(C+f,'w').write(t.replace(x,y))
else:
    bad=0
    for plant,target,name in RUNS:
        g,r=test('',target,name),test(plant,target,name)
        ok=g[0]==0 and ' 0 passed' not in g[1] and r[0]==101 and 'FAILED' in r[1]; bad+=not ok
        print('ok  ' if ok else 'BAD ',plant,target,name,'| without:',g[1],'| with:',r[1],r[2],flush=True)
    print('bad',bad); sys.exit(bool(bad))
