#!/usr/bin/env python3
"""plants.py CLONE apply|run [NAME..] : the plants of the joining, one build, each behind the variable PLANT, which `card-year`
inherits from the test that starts it. Those in the pipeline, the checker and the cases act at version 5 alone. The named tests
must be green without the plant and red with it."""
import os,re,subprocess,sys
R,cmd,*only=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
i5=lambda n:f'(input.constants.rules_version() == 5 && {on(n)})'
k5=lambda n:f'(constants.rules_version() == 5 && {on(n)})'
K='src/proof/check.rs'; Y='src/proof/compare/payments.rs'; E='src/proof/epochs.rs'; D='src/proof/check_cmd.rs'; G='src/proof/digest.rs'; RC='src/proof/report_cmd.rs'
EDITS=[
('src/lib.rs','pub mod world;\n','pub mod world;\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
# the cases of the suite and their floors
(K,'"limits", "hostile-limits"].map(whole));',f'"limits", "hostile-limits"].map(whole));\n    if {on("CASE-LIMITS")} {{ cases.retain(|c| c.fixture != "limits"); }}\n    if {on("CASE-HOSTILE")} {{ cases.retain(|c| c.fixture != "hostile-limits"); }}'),
(K,'hostile_limits_kinds().iter().map(',f'hostile_limits_kinds().iter().skip({on("CASE-KIND")}.into()).map('),
(K,'chain((26..=28).filter_map(version_4));',f'chain((26..=28).filter_map(version_4)).filter(|n| !(*n == 27 && {on("NO-FLOOR-V27")}));'),
(K,'            report.floor(&name(&Invariant::Limit(n).name()), barriers.max(1));',f'            if !(n == 2 && {on("NO-FLOOR")}) {{ report.floor(&name(&Invariant::Limit(n).name()), if {on("FLOOR-1")} {{ 1 }} else {{ barriers.max(1) }}); }}'),
(K,'        image_judged(report, name, *position, &checked);',f'        let mut checked = checked;\n        if constants.rules_version() == 5 {{\n            for n in 1..=5u8 {{\n                if crate::plant(&format!("NEVER-VL{{n}}")) {{ checked.evaluated.retain(|i| *i != Invariant::Limit(n)); }}\n            }}\n            if {on("JUDGE-MUTE")} {{ checked.violations.clear(); }}\n        }}\n        image_judged(report, name, *position, &checked);'),
# the limit cases of attack oracle
(Y,'vec![disagreement(&ran, &oracle), stated("pipeline", &ran.outputs), of_oracle, unsound(&ran)]',f'vec![disagreement(&ran, &oracle), stated("pipeline", &ran.outputs), of_oracle, if {on("CASE-MUTE")} {{ vec![] }} else if {on("CASE-VIOLATIONS-ONLY")} {{ ran.violations.clone() }} else if {on("CASE-COUNT-ONLY")} {{ unsound(&Ran {{ violations: vec![], ..ran.clone() }}) }} else {{ unsound(&ran) }}]'),
(Y,'let checks: &[&str] = if not_followed(stream.rules_version).is_none()',f'let checks: &[&str] = if not_followed(stream.rules_version).is_none() && !(stream.rules_version == 5 && {on("NOT-ASKED")})'),
(Y,'name.strip_prefix("VL").or_else(',f'name.strip_prefix(if {on("VL-UNREAD")} {{ "?" }} else {{ "VL" }}).or_else('),
(Y,'    match of_oracle {\n',f'    let of_oracle = if {on("SIDE-PIPELINE")} {{ &[] }} else {{ of_oracle }};\n    if {on("SIDE-NONE")} {{ return String::new(); }}\n    match of_oracle {{\n'),
# which version judges
(E,'        life.map(|life| self',f'        if {on("NO-LIFE-SILENT")} && life.is_none() {{ return Some(manifest_version); }}\n        life.map(|life| self'),
(D,'    let constants = at_version(&constants, version)?;',f'    let version = if epoch.is_none() && {on("LAST-BY-MANIFEST")} {{ manifest.rules_version() }} else {{ version }};\n    let constants = at_version(&constants, version)?;'),
# what the invariants of a limit find
(K,"pub fn check_image(input: &CheckInput<'_>) -> CheckReport {\n",f"""pub fn check_image(input: &CheckInput<'_>) -> CheckReport {{
    let mut report = judged(input);
    let drop = |v: &Violation, n: u8| v.invariant == Invariant::Limit(n);
    if input.constants.rules_version() == 5 {{
        report.violations.retain(|v| !({on("VL2-ACC0")} && drop(v, 2) && v.slot > 1 || {on("VL4-ACC0")} && drop(v, 4) && v.slot > 1));
        report.violations.retain(|v| !(input.well_formed && ({on("VL4-WF")} && drop(v, 4) || {on("VL5-WF")} && drop(v, 5))));
        report.violations.retain(|v| !(input.egress.is_some() && {on("VL4-RUNDIR")} && drop(v, 4)));
        for n in 1..=5u8 {{
            if crate::plant(&format!("SILENT-VL{{n}}")) {{ report.violations.retain(|v| !drop(v, n)); }}
        }}
        if {on("SILENT-V13")} {{ report.violations.retain(|v| v.invariant != Invariant::V(13)); }}
        // An invariant that speaks where none should.
        if {on("VL1-LOUD")} && input.slots[64 + 40] != 0 {{
            report.violations.push(Violation {{ invariant: Invariant::Limit(1), epoch_id: input.header.epoch_id, slot: 1, field: "limit_next", expected: String::new(), found: String::new() }});
        }}
    }}
    if input.constants.rules_version() == 4 && {on("V13-AT-4")} {{ report.violations.retain(|v| v.invariant != Invariant::V(13)); }}
    report
}}
fn judged(input: &CheckInput<'_>) -> CheckReport {{
"""),
# the figures of a run of version 5
(G,'            counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());',f'            counts.credited = if {k5("CREDITED-MAX")} {{ counts.credited.max(ledger.cycle_payments()) }} else {{ counts.credited.wrapping_add(ledger.cycle_payments()) }};'),
(G,'            if ledger.past_due() == ACCOUNT_IS_PAST_DUE {',f'            if ledger.past_due() == ACCOUNT_IS_PAST_DUE && !({k5("MISSED-1")} && counts.missed > 0) {{'),
(G,'        FeeCounts { on_statements: cut.map(|s| u64::from(s.late_fee())).sum(), not',f'        let open: u64 = if {k5("CHARGED-MAX")} {{ slots_of(image, constants, SlotKind::Ledger).map(|l| u64::from(LedgerSlot(l).cycle_late_fee())).sum() }} else {{ 0 }};\n        FeeCounts {{ on_statements: cut.map(|s| u64::from(s.late_fee())).sum::<u64>().max(open) - open, not'),
(RC,'{}", s.late_fee(), amounts.first',f'{{}}", if {k5("YEAR-AS-FEE")} {{ *this_year }} else {{ u64::from(s.late_fee()) }}, amounts.first'),
# the comparison sees nothing in the decisions, or nothing in the sinks
('src/proof/compare_cmd.rs','    comparison.notes.append(&mut subject.notes);',f'    if constants.rules_version() == 5 && {on("COMPARE-MUTE")} {{ comparison.difference = None; }}\n    comparison.notes.append(&mut subject.notes);'),
]
V='version_5::'; Q='limits::'; W='wrong_programs::'; T='proof::check::tests::'; M='proof::compare::payments::tests::limit::'; A='proof::compare::payments::tests::'
FIX=V+'the_suite_invariants_evaluates_every_invariant_at_every_barrier_of_the_fixtures_of_version_5'; SUITE='the_suite_invariants_holds_at_every_barrier_of_its_streams'
ONE=V+'a_wrong_count_in_one_image_of_limits_fails_the_suite_invariants'; FAST=T+'every_scale_covers_golden_hostile_and_a_kill_run_over_hostile_short'; KINDS=T+'release_and_long_add_one_fixture_for_each_kind_that_only_version_5_has'
BAD=M+'a_violated_invariant_or_a_barrier_that_was_not_judged_fails_a_limit_case'; READ=M+'the_violations_of_a_run_are_read_from_its_output_with_those_of_a_limit'
CMD='a_case_of_version_5_runs_the_commands_a_user_runs_and_asks_for_the_invariants_where_the_checker_follows_them'
SIDE=M+'a_limit_case_whose_run_ends_wrong_says_whether_the_oracle_gives_what_is_stated'
FALL=V+'check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read'; FIRST=V+'check_of_a_first_part_judges_its_last_state_by_the_version_it_applied'
REAL=Q+'each_planted_limit_in_an_image_of_a_run_breaks_its_own_invariant_and_no_other'; TWO=Q+'vl2_and_vl4_judge_every_account'; WELL=V+'a_wrong_count_in_a_run_over_a_well_formed_stream_breaks_vl4_and_vl5'
WRONG=W+'no_invariant_speaks_of_the_six_wrong_programs_and_the_comparison_finds_each'
RUNS=[('PROOF-1266','CASE-LIMITS',FAST),('PROOF-1266','CASE-HOSTILE',FAST),('PROOF-1266','CASE-KIND',KINDS),('PROOF-1266','JUDGE-MUTE',ONE),('floor','NO-FLOOR',SUITE),('floor','FLOOR-1',SUITE),('floor','NO-FLOOR-V27',SUITE)]
RUNS+=[('PROOF-1266, floor',f'NEVER-VL{n}',FIX) for n in range(1,6)]
RUNS+=[('PROOF-1283',p,BAD) for p in ['CASE-MUTE','CASE-VIOLATIONS-ONLY','CASE-COUNT-ONLY']]+[('PROOF-1283','NOT-ASKED',CMD),('PROOF-1283','VL-UNREAD',READ),('PROOF-686','SIDE-PIPELINE',SIDE),('PROOF-686','SIDE-NONE',SIDE),
 ('PROOF-685','NO-LIFE-SILENT',FALL),('PROOF-1277','LAST-BY-MANIFEST',FIRST),('PROOF-1279','VL1-LOUD',WRONG),('PROOF-1279','COMPARE-MUTE',WRONG),('PROOF-1296','V13-AT-4',REAL),('PROOF-1296','SILENT-V13',REAL)]
RUNS+=[('PROOF-1296',f'SILENT-VL{n}',REAL) for n in range(1,6)]
RUNS+=[('PROOF-1270','VL2-ACC0',TWO),('PROOF-1271','VL4-ACC0',TWO),('PROOF-1271','VL4-WF',WELL),('PROOF-1272','VL5-WF',WELL),('PROOF-1271','VL4-RUNDIR',WELL)]
HAND='expiry::a_run_of_version_4_prints_the_figures_worked_out_by_hand'; YEAR='expiry::the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next'
RUNS+=[('PROOF-583','CREDITED-MAX',HAND),('PROOF-584','MISSED-1',HAND),('PROOF-1055','CHARGED-MAX',HAND),('PROOF-1052','YEAR-AS-FEE',YEAR)]
def target(name): return ['--lib'] if name.startswith('proof::') else ['--test','proof-compare' if name==CMD else 'proof-core' if name in (HAND,YEAR) else 'proof-check']
def test(plant,names):
    res,why={},{}
    for t in {tuple(target(n)) for n in names}:
        mine=[n for n in names if tuple(target(n))==t]
        r=subprocess.run(['cargo','test','-p','nc-gym-card',*t,'--','--exact',*mine],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
        res|=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M)); why|=dict(re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M))
    return res,why
if cmd=='apply':
    wrong=0
    for f,x,y in EDITS:
        t=open(C+f).read()
        if t.count(x)!=1: wrong+=1; print('NO',f,t.count(x),x[:110].encode())
        open(C+f,'w').write(t.replace(x,y))
    sys.exit(bool(wrong))
ALL=sorted({n for _,_,n in RUNS}); green,_=test('',ALL); print('without a plant:',len(green),set(green.values()),flush=True)
if set(green.values())!={'ok'} or len(green)!=len(ALL): print(set(ALL)-set(green)); sys.exit(2)
bad=0
for line,plant,name in RUNS:
    if only and plant not in only: continue
    res,why=test(plant,[name]); ok=res.get(name)=='FAILED'; bad+=not ok
    print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name,'|',why.get(name,'')[:170],flush=True)
after,_=test('',ALL); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
