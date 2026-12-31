#!/usr/bin/env python3
"""plants.py CLONE apply|run : one build with every plant behind the variable PLANT. Each plant errs at version 4; the named
test must be green without it and red with it. The other tests of the command line that a plant turns red are listed too."""
import os,re,subprocess,sys
R,cmd=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
EDITS=[
('src/lib.rs','pub mod world;\n','pub mod world;\n\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
('src/proof/cli.rs','"4" => 4,\n',f'"4" if {on("REFUSE-4")} => return Err(ProofError::usage(format!("{{flag}}: 4 is none of 1, 2 and 3"))),\n                    "4" if {on("4-AS-3")} => 3,\n                    "4" => 4,\n                    "5" if {on("5-AS-4")} => 4,\n'),
('src/proof/cli.rs','            "expiry" => WorldParams::expiry(),\n',f'            "expiry" if {on("SET-DEFAULTS")} => {{\n                let mut p = WorldParams::expiry();\n                p.set_rules_version(3)?;\n                p.set_rules_version(4)?;\n                p\n            }}\n            "expiry" => WorldParams::expiry(),\n'),
('src/proof/cli.rs','        for (parameter, value) in &self.parameters {\n            params.set(parameter, value)?;\n',f'''        for (parameter, value) in &self.parameters {{
            let below = HOLD_SETTINGS.contains(&&**parameter) && params.rules.version() < 4;
            if below && {on("DROP")} {{
                continue;
            }}
            if below && {on("RAISE")} {{
                params.set_rules_version(4)?;
            }}
            if below && {on("LATE")} {{
                let _ = std::fs::create_dir_all("d").and_then(|()| std::fs::write("d/command.lock", ""));
            }}
            params.set(parameter, value)?;
'''),
('src/proof/run_cmd.rs','    let differ = if params.rules.version() != manifest.rules_version() {\n',f'    if {on("SAME-3-4")} && params.rules.version().min(manifest.rules_version()) == 3 && params.rules.version().max(manifest.rules_version()) == 4 {{\n        return Ok(());\n    }}\n    if {on("TERM-UNSEEN")} && params.rules.version() == 4 && manifest.rules_version() == 4 {{\n        return Ok(());\n    }}\n    let differ = if params.rules.version() != manifest.rules_version() {{\n'),
('src/proof/rundir.rs','    if version >= 2 {\n',f'    let version = if version == 4 && {on("NAME-AS-3")} {{ 3 }} else {{ version }};\n    if version >= 2 && !(version == 4 && {on("NAME-NO-LINE")}) {{\n'),
('src/proof/digest.rs','line("rules", self.rules_version)',f'line("rules", if {on("RULES-LINE")} {{ self.rules_version.min(3) }} else {{ self.rules_version }})'),
('src/world/params.rs','        HoldParams { hold_days: 7, uncleared_permille: 10 }\n',f'        HoldParams {{ hold_days: if {on("TERM-8")} {{ 8 }} else {{ 7 }}, uncleared_permille: if {on("SHARE-0")} {{ 0 }} else {{ 10 }} }}\n'),
('src/world/params.rs','            4 => Rules::V4(payments(), late_fees(),','            4 => Rules::V4(payments(), {\n                let mut fees = late_fees();\n                if self.rules.late_fees().is_none() {\n                    fees.late_fee_first += u32::from(crate::plant("FIRST"));\n                    fees.late_fee_repeat += u32::from(crate::plant("REPEAT"));\n                }\n                fees\n            },'),
('src/world/manifest.rs','line("rules_version", &self.rules_version());',f'line("rules_version", &(if {on("MANIFEST")} {{ self.rules_version().min(3) }} else {{ self.rules_version() }}));'),
]
E='expiry::'
STREAM=E+'generate_and_run_make_a_stream_of_version_4_that_states_its_defaults'
REC=E+'a_manifest_and_the_output_of_a_run_record_the_version_that_the_run_follows'
SET=E+'the_set_and_the_flags_give_version_4_and_its_settings_wherever_they_stand'
BELOW=E+'a_hold_flag_below_version_4_is_refused_as_such_before_anything_exists'
OVER=E+'a_hold_flag_below_version_4_is_refused_whatever_stream_the_directory_holds'
NAME=E+'the_default_directory_name_of_version_4_hashes_its_settings_and_its_own_version_line'
OTHER=E+'run_with_another_rules_version_than_that_of_the_directory_is_refused_at_version_4_too'
WORLD=E+'the_world_expiry_is_the_stream_of_the_set'
FOUR='versions::a_rules_version_that_is_none_of_1_to_4_is_a_usage_error_about_that_flag'
NAMES='fees::the_refusal_of_a_rules_version_names_the_four_that_exist'
RUNS=[('PROOF-575','REFUSE-4',STREAM),('PROOF-575','4-AS-3',STREAM),('PROOF-575','4-AS-3',REC),('PROOF-577','5-AS-4',FOUR),('PROOF-577','5-AS-4',NAMES),
 ('PROOF-1191','4-AS-3',STREAM),('PROOF-1191','SET-DEFAULTS',WORLD),('PROOF-1192','DROP',BELOW),('PROOF-1192','LATE',BELOW),('PROOF-1192','RAISE',OVER),('PROOF-1192','RAISE',BELOW),
 ('PROOF-1193, LIFE-003','TERM-8',STREAM),('PROOF-1193, LIFE-003','TERM-8',SET),('PROOF-1193','SHARE-0',STREAM),('WIRE-143','FIRST',STREAM),('WIRE-143','REPEAT',STREAM),
 ('PROOF-646','SAME-3-4',OTHER),('PROOF-646','TERM-UNSEEN',OTHER),('PROOF-004','NAME-AS-3',NAME),('PROOF-004','NAME-NO-LINE',NAME),
 ('WIRE-013','RULES-LINE',REC),('WIRE-013','MANIFEST',REC)]
FILTERS=['expiry::','a_rules_version_that_is_none','the_refusal_of_a_rules_version','the_usage_text','a_fixture_excludes']
def test(plant):
    r=subprocess.run(['cargo','test','-p','nc-gym-card','--test','proof-core','--',*FILTERS],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
    res=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M))
    why=dict(re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M))
    return res,why,r
if cmd=='apply':
    for f,x,y in EDITS:
        t=open(C+f).read(); assert t.count(x)==1,(f,t.count(x),x[:70]); open(C+f,'w').write(t.replace(x,y))
else:
    bad=0; green,_,r=test('')
    print('without a plant:',len(green),'tests,',[k for k,v in green.items() if v!='ok'],flush=True)
    if not green or set(green.values())!={'ok'}: print(r.stdout[-2000:],r.stderr[-2000:]); sys.exit(2)
    seen={}
    for line,plant,name in RUNS:
        if plant not in seen: seen[plant]=test(plant)
        res,why,_=seen[plant]; ok=res.get(name)=='FAILED' and len(res)==len(green); bad+=not ok
        print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name,'|',why.get(name,'')[:230],'| red in all:',sum(v=='FAILED' for v in res.values()),flush=True)
    after,_,_=test(''); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
