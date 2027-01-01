#!/usr/bin/env python3
"""mine.py CLONE apply|run : the inspector's plants, on top of the author's plants1.py (same variable PLANT)."""
import os,re,subprocess,sys
R,cmd=sys.argv[1:3]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
K='src/proof/check.rs'
EDITS=[
(K,'"limits", "hostile-limits"].map(whole));\n','"limits", "hostile-limits"].map(whole));\n    if %s { cases.retain(|c| c.fixture != "hostile-expiry"); }\n    if %s { cases.retain(|c| c.fixture != "hostile-limits"); }\n'%(on('DROP-HOSTILE-EXPIRY'),on('DROP-HOSTILE-LIMITS'))),
(K,'        cases.push(whole("hostile-expiry-clearing_after_expiry"));\n','        if !%s { cases.push(whole("hostile-expiry-clearing_after_expiry")); }\n'%on('DROP-LATE-CLEARING')),
(K,'hostile_limits_kinds().iter().map(','hostile_limits_kinds().iter().skip(usize::from(%s)).map('%on('DROP-LIMITS-KIND')),
(K,'        for n in (1..=13).chain([17]).chain(of_one_image) {\n            report.floor(&name(&Invariant::V(n).name()), all.max(1));','        for n in (1..=13).chain([17]).chain(of_one_image) {\n            report.floor(&name(&Invariant::V(n).name()), if n == 28 && %s { all - 1 } else if n == 26 && constants.rules_version() == 5 && %s { all - 1 } else { all.max(1) });'%(on('FLOOR-V28'),on('FLOOR-V26-AT-5'))),
(K,'.chain([29, 30].into_iter().filter_map(version_4)) {','.chain([29, 30].into_iter().filter_map(version_4)).filter(|n| !(*n == 30 && %s)) {'%on('FLOOR-V30-GONE')),
('src/proof/run_cmd.rs','unrecorded_line(manifest.rules_version(), epoch))','unrecorded_line(manifest.rules_version(), epoch + u64::from(%s)))'%on('RUN-WRONG-EPOCH')),
('src/proof/check_cmd.rs','print(out, &unrecorded_line(version, checked.header.epoch_id))?;','if !%s { print(out, &unrecorded_line(version, checked.header.epoch_id + u64::from(%s)))?; }'%(on('CHECK-SILENT'),on('CHECK-WRONG-EPOCH'))),
('src/proof/probe.rs','committed.unwrap_or(self.manifest.rules_version())','committed.unwrap_or(if %s { 4 } else { self.manifest.rules_version() })'%on('RUN-JUDGES-BY-4')),
('src/proof/probe.rs','            at_version(&self.constants, committed','            if %s && super::epochs::Epochs::read(&self.dir)?.lives.len() > 1 { self.unrecorded = None; }\n            at_version(&self.constants, committed'%on('RUN-SILENT-BESIDE-A-LIFE')),
('src/proof/kills.rs','        let stream = expiry_stream(name).ok_or_else(|| ProofError::new(70, format!("no expiry case is named {name}")))?;\n','        let mut stream = expiry_stream(name).ok_or_else(|| ProofError::new(70, format!("no expiry case is named {name}")))?;\n        if %s { stream.rules_version = 5; }\n'%on('L26-AT-5')),
('src/proof/kills.rs','    let fixture = stream_of(name).ok_or','    let fixture = stream_of(if name == "expiry" && %s { "limits" } else { name }).ok_or'%on('KILLS-LIMITS-AS-EXPIRY')),
('src/proof/kills.rs','    for noted in [2, 3, 4] {','    for noted in [2, 3, 4].into_iter().filter(|n| *n != 4 || !%s) {'%on('NO-NOTES-OF-4')),
('src/proof/matrix.rs','        streams.extend(["dense-hostile", "payments", "fees", "expiry"]);','        streams.extend(["dense-hostile", "payments", "fees", "expiry"]);\n        if %s { streams.push("limits"); }'%on('MATRIX-LIMITS')),
('src/proof/determinism.rs','        streams.extend(["golden", "fees", "expiry"]);','        streams.extend(["golden", "fees", "expiry"]);\n        if %s { streams.push("limits"); }'%on('DETERMINISM-LIMITS')),
('src/proof/compare/payments.rs','list(wrong, FINDINGS_PRINTED)),\n    }\n}','list(wrong, if %s { usize::MAX } else if %s { 2 } else { FINDINGS_PRINTED })),\n    }\n}'%(on('NO-CAP'),on('CAP-2'))),
('tests/proof-check.rs','let of_later_versions = ["fees: ", "hostile-fees: ", "expiry: ", "hostile-expiry: ",','let of_later_versions = ["fees: ", "hostile-fees: ", "expiry: ", if std::env::var("PLANT").is_ok_and(|p| p == "FLOOR-V28") && std::env::var("NAME").is_ok() { "fees: " } else { "hostile-expiry: " },'),
]
L='lib'; P='proof-check'; KI='proof-kill'; M='proof-matrix'
T_CASES=(L,'proof::check::tests::every_scale_covers_golden_hostile_and_a_kill_run_over_hostile_short')
T_LATE=(L,'proof::check::tests::release_and_long_add_the_fixture_of_the_clearings_after_an_expiry_and_fast_has_it_not')
T_LIM=(L,'proof::check::tests::release_and_long_add_one_fixture_for_each_kind_that_only_version_5_has')
T_SUITE=(P,'the_suite_invariants_holds_at_every_barrier_of_its_streams')
T_RUN=(P,'version_5::a_run_that_restores_an_epoch_without_its_record_says_by_which_version_it_judged_it')
T_CHECK=(P,'version_5::check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read')
T_SIDE=(L,'proof::compare::payments::tests::limit::a_limit_case_whose_run_ends_wrong_says_whether_the_oracle_gives_what_is_stated')
T_L26=(KI,'a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle')
T_KEXP=(KI,'the_fixed_plans_and_a_seeded_schedule_over_expiry_pass_alone_with_all_their_kills_landed')
T_NOTES=(L,'proof::kills::tests::the_kills_over_each_stream_of_rules_version_4_are_on_its_lines_and_on_those_of_no_other_version')
RUNS=[('DROP-HOSTILE-EXPIRY',T_CASES),('DROP-HOSTILE-LIMITS',T_SUITE),('DROP-LATE-CLEARING',T_LATE),('DROP-LIMITS-KIND',T_LIM),
('FLOOR-V28',T_SUITE),('FLOOR-V26-AT-5',T_SUITE),('FLOOR-V30-GONE',T_SUITE),
('RUN-WRONG-EPOCH',T_RUN),('CHECK-SILENT',T_CHECK),('CHECK-WRONG-EPOCH',T_CHECK),('RUN-JUDGES-BY-4',T_RUN),('RUN-SILENT-BESIDE-A-LIFE',T_RUN),
('L26-AT-5',T_L26),('KILLS-LIMITS-AS-EXPIRY',T_KEXP),('NO-NOTES-OF-4',T_NOTES),('NO-CAP',T_SIDE),('CAP-2',T_SIDE),
('MATRIX-LIMITS',(M,None)),('DETERMINISM-LIMITS',(M,None))]
# plants whose named test may be too narrow: every test that could see them
WIDE=[('RUN-JUDGES-BY-4',(P,'version_5::')),('RUN-SILENT-BESIDE-A-LIFE',(P,'version_5::')),('RUN-JUDGES-BY-4',(L,'proof::probe::')),('RUN-SILENT-BESIDE-A-LIFE',(L,'proof::probe::')),
('L26-AT-5',(L,'proof::kills::')),('L26-AT-5',(KI,'')),('NO-CAP',(L,'proof::compare::payments::tests::limit::')),('CAP-2',(L,'proof::compare::payments::tests::limit::'))]
if cmd=='apply':
    bad=0
    for f,x,y in EDITS:
        t=open(C+f).read()
        if t.count(x)!=1: bad=1; print('NO',f,t.count(x),x)
        open(C+f,'w').write(t.replace(x,y))
    sys.exit(bad)
LIST='.*'
def test(plant,t,exact=True,more={}):
    kind,name=t
    a=['--lib'] if kind==L else ['--test',kind]
    if name is None: f=['the_suite','streams','versions','scale']; exact=False
    else: f=[name] if name else []
    r=subprocess.run(['cargo','test','-p','nc-gym-card',*a,'--',*(['--exact'] if exact else []),*f],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant,**more})
    o=r.stdout+r.stderr
    s=re.search(r'^test result: .*?(\d+) passed; (\d+) failed',r.stdout,re.M); w=re.search(r"panicked at .*?:\n(.*)$",o,re.M)
    red=re.findall(r'^test (\S+) \.\.\. FAILED',r.stdout,re.M)
    return (int(s[1]),int(s[2])) if s else ('none',o[-400:]), red, (w[1][:170] if w else '')
def show(tag,plant,t,g): print(tag,'|',plant,'|',t[0],t[1],'|',*g,sep=' ',flush=True)
controls=sorted({t for _,t in RUNS+WIDE},key=str)
ex=lambda t: t[1] is not None and not t[1].endswith('::') and t[1]!=''
for t in controls: show('control','',t,test('',t,ex(t)))
for p,t in RUNS: g=test(p,t,ex(t)); show('RED  ' if g[0][1] else 'GREEN',p,t,g)
g=test('FLOOR-V28',T_SUITE,True,{'NAME':'1'}); show('RED  ' if g[0][1] else 'GREEN','FLOOR-V28 + name hostile-expiry missing',T_SUITE,g)
for p,t in WIDE: g=test(p,t,False); show('RED  ' if g[0][1] else 'GREEN','wide '+p,t,g)
