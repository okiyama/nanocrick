#!/usr/bin/env python3
"""plants4.py CLONE apply|run [NAME..] : the plants of L4b part 1, one build, each behind the variable PLANT, which the program
`card-year` inherits from the test that starts it. Every plant errs at version 4 unless its name ends in -AT-3. The named tests
must be green without the plant and red with it."""
import os,re,subprocess,sys
R,cmd,*only=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
F='src/proof/fixtures.rs'; X='src/proof/compare.rs'; Y='src/proof/compare/payments.rs'; OP='oracle/src/plan.rs'; OS='oracle/src/settle.rs'
EDITS=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
(F,'''    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params: expiry.clone(), mutations })''',f'''    let mut kinds: Vec<(String, u32)> = kinds;
    if {on("KIND-MISSING")} && name == "hostile-expiry" {{ kinds.pop(); }}
    if {on("COUNT-2")} && name == LATE_CLEARINGS {{ kinds[0].1 = 2; }}
    if {on("OTHER-KIND")} && name == LATE_CLEARINGS {{ kinds[0].0 = "corrupt_record".to_owned(); }}
    let mutations = (!kinds.is_empty()).then_some(MutationRequest {{ seed: if {on("SEED-2")} {{ 2 }} else {{ 1 }}, kinds }});
    let mut params = expiry.clone();
    if {on("PARAMS")} {{ params.end_date -= 1; }}
    Some(Fixture {{ name: name.to_owned(), params, mutations }})'''),
(X,'"expiry", "hostile-expiry"].map(whole).into();',f'"expiry", "hostile-expiry"].map(whole).into();\n    if {on("CASE-MISSING")} {{ cases.pop(); }}\n    if {on("CASE-LAST")} {{ cases.last_mut().unwrap().epochs = EpochSelection::Last; }}'),
(X,'        cases.push(whole(fixtures::LATE_CLEARINGS));',f'        if !{on("LATE-MISSING")} {{ cases.push(whole(fixtures::LATE_CLEARINGS)); }}'),
(X,'    fields(kind, rules_version).iter().find(|f| f.range().contains(&byte) && f.read(a) != f.read(b))',f'''    let rules_version = if rules_version == 4 && {on("FIELDS-OF-2")} {{ 2 }} else {{ rules_version }};
    let mut found = fields(kind, rules_version).iter().filter(|f| f.range().contains(&byte) && f.read(a) != f.read(b));
    if rules_version == 4 && {on("OWED-FIRST")} {{ found.last() }} else {{ found.next() }}'''),
(Y,'let version = constants.rules_version().max(2);',f'let version = if {on("NAMED-BY-2")} || {on("NAMED-BY-2-AT-3")} && constants.rules_version() == 3 {{ 2 }} else {{ constants.rules_version().max(2) }};'),
('src/proof/predict.rs','        late_fee_first: params.late_fee_first,\n        late_fee_repeat: params.late_fee_repeat,\n        hold_days: params.hold_days,',f'''        late_fee_first: if params.rules_version == 4 && {on("FIRST-DEFAULT")} {{ 3_000 }} else {{ params.late_fee_first }},
        late_fee_repeat: if params.rules_version == 4 && {on("REPEAT-DEFAULT")} {{ 4_100 }} else {{ params.late_fee_repeat }},
        hold_days: if params.rules_version == 4 && {on("TERM-DEFAULT")} {{ 7 }} else {{ params.hold_days }},'''),
('src/settle/settlement.rs','approval.set_flags(flags::AFTER_END | over);',f'approval.set_flags(if {on("NO-MARK")} {{ over }} else {{ flags::AFTER_END | over }});'),
('oracle/src/lib.rs','mod plan;\n','mod plan;\n'+HELPER.replace('pub fn','pub(crate) fn')),
(OS,'        minimum_due: if plan.version_2 {\n            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))',f'''        minimum_due: if plan.version_2 {{
            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))
                - if params.rules_version == 4 && {on("NO-FEE")} {{ u32::from(u16::from_le_bytes(read(table, slot, statement::LATE_FEE))) }} else {{ 0 }}'''),
(OS,'hold_term_s: (params.rules_version >= 4)',f'hold_term_s: (params.rules_version >= 4 || params.rules_version == 3 && {on("TERM-USED-AT-3")})'),
(OP,'if params.rules_version >= 3 {\n            let amounts',f'if params.rules_version >= 3 && !(params.rules_version == 4 && {on("AMOUNTS-FREE")}) {{\n            let amounts'),
(OP,'        // At versions 1 and 2 the two amounts',f'''        if params.rules_version == 4 && {on("TERM-FIRST")} && !(1..=3_660).contains(&params.hold_days) {{
            return Err("HOLD_DAYS".into());
        }}
        // At versions 1 and 2 the two amounts'''),
(OP,'if params.rules_version >= 4 && !(1..=3_660).contains(&params.hold_days) {\n            return Err(format!(\n                "HOLD_DAYS is {}, outside 1 ..= 3660",',f'''let term = if {on("TERM-16-BITS")} {{ params.hold_days & 0xffff }} else {{ params.hold_days }};
        let judged = params.rules_version >= 4 || params.rules_version == 3 && {on("TERM-JUDGED-AT-3")};
        let accepted = (1..=3_660).contains(&term) || {on("TERM-0")} && term == 0 || {on("TERM-3661")} && term == 3_661;
        if judged && !accepted {{
            return Err(format!(
                "{{}} is {{}}, outside 1 ..= 3660",
                if {on("TERM-NAME")} {{ "DAYS" }} else {{ "HOLD_DAYS" }},'''),
]
FX='proof-matrix expiry::'; L='lib proof::compare::tests::'; PC='proof-compare '
E16=FX+'expiry_is_the_set_of_the_world_leaf_with_nothing_changed'
E17=FX+'hostile_expiry_applies_every_kind_of_version_four_once_in_one_request_under_seed_one'
E18=FX+'the_kind_that_only_version_four_has_gets_a_fixture_with_three_applications_over_expiry_under_seed_one'
E19=FX+'hostile_expiry_has_an_expired_approval_that_was_cleared_after_its_end_and_expiry_has_none'
E20=FX+'the_fixture_of_the_clearings_after_an_expiry_has_an_expired_approval_that_was_cleared_after_its_end'
CASES=L+'every_scale_compares_every_barrier_of_the_two_streams_with_expiries_and_release_and_long_those_of_the_late_clearings'
AGREE=PC+'the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_expiries'
A5='approval_life at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_name'
A6='approval_life at_versions_1_to_3_the_term_changes_nothing_whatever_it_holds'
A65='approval_life at_version_4_an_amount_above_65_535_is_named_whether_the_term_is_good_or_bad'
OWN=PC+'a_run_of_version_4_with_fee_amounts_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest'
T34=PC+'a_run_with_a_term_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest'
P34='lib proof::predict::tests::the_model_of_a_manifest_of_version_4_ends_holds_by_the_term_of_the_manifest'
B77=L+'the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_4'
C77=PC+'an_owed_bit_turned_over_in_a_kept_image_of_version_4_is_reported_under_the_same_two_names'
N3='lib proof::compare::payments::tests::a_difference_between_two_runs_of_version_3_is_named_by_the_fields_of_version_3'
N4='lib proof::compare::payments::tests::a_difference_between_two_runs_of_version_4_is_named_by_the_fields_of_version_4'
O67='late_fee at_version_4_the_last_statement_asks_for_the_late_fee_as_well'
RUNS=[
('PROOF-1216','PARAMS',E16),('PROOF-1217','KIND-MISSING',E17),('PROOF-1217','SEED-2',E17),
('PROOF-1218','COUNT-2',E18),('PROOF-1218','SEED-2',E18),('PROOF-1218','OTHER-KIND',E18),
('PROOF-1219','KIND-MISSING',E19),('PROOF-1219','NO-MARK',E19),('PROOF-1220','OTHER-KIND',E20),('PROOF-1220','NO-MARK',E20),
('PROOF-1221','CASE-MISSING',CASES),('PROOF-1221','CASE-LAST',CASES),('PROOF-1221','CASE-LAST',AGREE),('PROOF-1221, 1222','NO-MARK',AGREE),('PROOF-1222','LATE-MISSING',CASES),('PROOF-1222','LATE-MISSING',AGREE),
('PROOF-1234','TERM-DEFAULT',T34),('PROOF-1234','TERM-DEFAULT',P34),
('PROOF-1068','FIRST-DEFAULT',OWN),('PROOF-1068','REPEAT-DEFAULT',OWN),
('PROOF-1177','FIELDS-OF-2',B77),('PROOF-1177','OWED-FIRST',B77),('PROOF-1177','FIELDS-OF-2',C77),('PROOF-1177','OWED-FIRST',C77),
('PROOF-1067','NO-FEE',O67),
('PROOF-1205','TERM-0',A5),('PROOF-1205','TERM-3661',A5),('PROOF-1205','TERM-16-BITS',A5),('PROOF-1205','TERM-NAME',A5),
('PROOF-1206','TERM-JUDGED-AT-3',A6),('PROOF-1206','TERM-USED-AT-3',A6),
('PROOF-1065','AMOUNTS-FREE',A65),('PROOF-1065','TERM-FIRST',A65),
('field names in a failure','NAMED-BY-2-AT-3',N3),('field names in a failure','NAMED-BY-2',N4)]
def test(plant,names):
    res,why={},{}
    for t in sorted({n.split()[0] for n in names}):
        mine=[n.split()[1] for n in names if n.split()[0]==t]
        pkg='nc-gym-card-oracle' if t in('approval_life','late_fee') else 'nc-gym-card'
        r=subprocess.run(['cargo','test','-p',pkg,*(['--lib'] if t=='lib' else ['--test',t]),'--','--exact',*mine],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
        res|={f'{t} {k}':v for k,v in re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M)}
        why|={f'{t} {k}':v for k,v in re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M)}
    return res,why
if cmd=='apply':
    for f,x,y in EDITS:
        t=open(C+f).read(); assert t.count(x)==1,(f,t.count(x),x[:90]); open(C+f,'w').write(t.replace(x,y))
else:
    bad=0; ALL=sorted({n for *_,n in RUNS}); green,_=test('',ALL); print('without a plant:',len(green),set(green.values()),flush=True)
    if set(green.values())!={'ok'} or len(green)!=len(ALL): print(set(ALL)-set(green),green); sys.exit(2)
    seen={}
    for line,plant,name in RUNS:
        if only and plant not in only: continue
        if plant not in seen: seen[plant]=test(plant,sorted({n for _,p,n in RUNS if p==plant}))
        res,why=seen[plant]; ok=res.get(name)=='FAILED'; bad+=not ok
        print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name,'|',why.get(name,'')[:200],flush=True)
    after,_=test('',ALL); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
