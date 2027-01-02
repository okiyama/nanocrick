#!/usr/bin/env python3
"""mine.py CLONE apply|run [NAME..] : the inspector's plants, in the manner of ../plants.py. BAD = the named test stayed green."""
src=open('/home/julian/projects/nanocrick-notes/out/v4/L4b/plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
K='src/proof/kills.rs'; M='src/proof/matrix.rs'; D='src/proof/determinism.rs'; U='src/proof/mutants.rs'; A='tests/alloc.rs'; S='src/proof/suite.rs'
EDITS_S=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
# kills
(K,'topology: PlanTopology { partition: vec![chain_len(rules_version) as u64 - 1, 1], batch: 1,',f'topology: PlanTopology {{ partition: if rules_version == 5 && {on("AIMED-ONE-STAGE")} {{ vec![4] }} else {{ vec![chain_len(rules_version) as u64 - 1, 1] }}, batch: 1,'),
(K,'        let found = wire::field(kind, name, version)?',f'        let version = if {on("FIELDS-OF-4")} {{ 4 }} else {{ version }};\n        let found = wire::field(kind, name, version)?'),
(K,'("limits", 916),','("limits", 916),'),
(K,'    let demands = demands(case);\n    let mut run = kill_run_with(&spec, demands)?;',f'''    let demands = demands(case);
    let mut run = kill_run_with(&spec, demands)?;
    if version == 5 && {on("V5-CONDITIONALS-GONE")} {{
        run.assertions.retain(|a| !assertion::CONDITIONAL.contains(&a.0));
    }}'''),
(K,'    if is_aimed(case.schedule) {\n        killed_at_rest',f'    if is_aimed(case.schedule) && !(version == 5 && {on("AT-REST-SKIPPED")}) {{\n        killed_at_rest'),
(K,'        oracle: case.schedule == Schedule::Survivor0,',f'        oracle: case.schedule == Schedule::Survivor0 || case.stream == LIMITS && {on("Y1-ORACLE-TOO")},'),
(K,'    if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {',f'''    let compare = |dir: &Path| equals_oracle(assertion::KILLED_ORACLE, dir).map(|c| if case.stream == LIMITS && {on("Y1-DLQ-BLIND")} && c.failure.as_ref().is_some_and(|f| f.contains("dlq")) {{ Checked {{ failure: None, ..c }} }} else {{ c }});
    if let Err(e) = compare_and_remove(run, killed, compare) {{'''),
# matrix
(M,'            let wrong = wrong_cell_count(name, scale, ran.len());',f'            let wrong = wrong_cell_count(name, scale, ran.len()).filter(|_| !(version == 5 && {on("COUNT-NOT-JUDGED")}));'),
(M,'        let cells: Vec<Cell> = cells(scale, version).into_iter()',f'        let scale_of = if version == 5 && ({on("FEWER-CELLS")} || {on("COUNT-NOT-JUDGED")}) {{ Scale::Fast }} else {{ scale }};\n        let mut cells = cells(scale_of, version);\n        if version == 5 && ({on("FEWER-CELLS")} || {on("COUNT-NOT-JUDGED")}) {{ cells.remove(3); }}\n        let cells: Vec<Cell> = cells.into_iter()'),
(M,'        let ran = on_threads(processes, &|partition| (partition, pool::guarded(|| as_process(&stream, partition, context))));',f'''        let ran = on_threads(processes, &|partition| (partition, pool::guarded(|| as_process(&stream, partition, context))));
        let expected = match &ran[..] {{
            [(_, Ok(first)), ..] if version == 5 && {on("PROCESS-AGAINST-ITSELF")} => Expected {{ outputs: first.outputs, epochs: first.epochs.clone() }},
            _ => expected,
        }};'''),
(M,'let mut checks = vec![(assertion, case_failure(&expected.outputs, found))];',f'let mut checks = vec![(assertion, case_failure(&expected.outputs, found).filter(|_| !(assertion == "processes-equal" && {on("PROCESS-FAILURE-IGNORED")})))];'),
# determinism
(D,'            Ok(same_run(&runs[0], &runs[1]))',f'            Ok(same_run(&runs[0], &runs[if name == "limits" && {on("DET-AGAINST-ITSELF")} {{ 0 }} else {{ 1 }}]))'),
(D,'        if *x != y {',f'        if {on("ROOTS-OF-THE-LAST-ONLY")} && i + 1 < a.len() {{ y.state_root = x.state_root; }}\n        if *x != y {{'),
# the runner of the mutants
(U,'        TestEnd::TimedOut => Fate::Killed { hang: true },',f'        TestEnd::TimedOut => Fate::Killed {{ hang: !{on("HANG-AS-KILLED")} }},'),
(U,'        TestEnd::Failed(tests) => Fate::Broken(format!("asked for',f'        TestEnd::Failed(_) if {on("OTHER-TEST-AS-KILLED")} => Fate::Killed {{ hang: false }},\n        TestEnd::Failed(tests) => Fate::Broken(format!("asked for'),
(U,'            Some(test) => Some(not_passed(&test.name, &cargo.named(copy, test)?).map_or(Ok(()), Err)),',f'            Some(test) if {on("SILENT-HANG-PASSES")} => Some(match cargo.named(copy, test)? {{ TestEnd::Failed(_) | TestEnd::NothingRan => Err("failed".into()), _ => Ok(()) }}),\n            Some(test) => Some(not_passed(&test.name, &cargo.named(copy, test)?).map_or(Ok(()), Err)),'),
# the program: every request is within the limit
('src/ops/limit.rs','        if auth.cycle_requests() >= auth.request_limit() {',f'        if auth.cycle_requests() >= auth.request_limit() && !{on("NEVER-REFUSES")} {{'),
# the harness of the allocations
(A,'''        if let Some(first) = log.first {
''','''        if names.len() == 4 && index == 3 && nc_gym_card::plant("ISSUER-NOT-JUDGED") {
            continue;
        }
        if let Some(first) = log.first {
'''),
(A,'        if log.handled != expected {','        if log.handled != expected && !(names.len() == 4 && nc_gym_card::plant("RECORDS-NOT-JUDGED")) {'),
(A,'        if shape.verify && log.longest > 1 {','        if shape.verify && log.longest > 1 && !(names.len() == 4 && nc_gym_card::plant("LENGTH-NOT-JUDGED")) {'),
(A,'    for shape in [ONE_OF_FOUR_VERIFIED, FOUR_VERIFIED] {','    for shape in [ONE_OF_FOUR_VERIFIED, FOUR_VERIFIED].into_iter().take(if nc_gym_card::plant("D35-ONE-PARTITION") { 1 } else { 2 }) {'),
(A,'OperatorAllocates { index: 2, kind: Request::New, at: 1, times: 1, again: None }, LIMITS, shape','OperatorAllocates { index: 2, kind: Request::New, at: if nc_gym_card::plant("D35-SECOND-RECORD") { 2 } else { 1 }, times: 1, again: None }, LIMITS, shape'),
(A,'        findings.push(("threads".to_owned(), format!("expected {stages}','        if !(names.len() == 4 && threads > stages && nc_gym_card::plant("TOO-MANY-THREADS-PASS")) { findings.push(("threads".to_owned(), format!("expected {stages}'),
(A,', found {threads}")));\n',', found {threads}"))); }\n'),
]
T='lib proof::kills::tests::'; X='proof-matrix limits::'; E='proof-evidence mutants::'; P='proof-matrix '; PK='proof-kill '
V=T+'a_killed_run_of_y1_with_another_limit_or_count_or_next_number_or_another_egress_fails'
KE=T+'the_schedule_over_year_keeps_its_killed_run_and_alone_gives_each_life_3600_seconds_and_no_reference_of_it_is_compared'
AIM=PK+'a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle'
SUITE=PK+'the_suite_kills_passes_at_scale_fast_with_every_class_commit_kind_and_survivor_0_reached'
SEEDED=PK+'the_fixed_plans_and_a_seeded_schedule_over_limits_pass_alone_with_all_their_kills_landed'
BOTH=X+'a_cell_and_a_process_and_two_processes_over_limits_pass'; TWO=X+'two_runs_of_limits_whose_exports_differ_in_the_count_of_one_account_do_not_agree'
CELL='lib proof::matrix::tests::a_cell_over_limits_whose_export_has_another_count_of_one_account_is_a_failed_case'
FASTM=P+'the_matrix_passes_at_the_fast_scale_in_memory_and_through_the_binary'
STAGE=P+'a_run_of_three_stages_that_differs_from_process_to_process_fails_its_own_case_and_no_other'
Y='proof-compare the_limit_case_y1_without_a_stop_holds_of_the_program_a_user_runs'
AL='alloc each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row'
ALL5='alloc nothing_allocates_in_a_run_of_version_5_through_the_engine'
HANG=E+'a_mutant_whose_named_test_ran_into_its_limit_is_killed_by_a_hang'
SIL=E+'the_silence_of_the_checker_over_a_blind_spot_has_to_be_shown_by_a_test_that_ran'
EDITS_S=[e for e in EDITS_S if e[0] in ('src/lib.rs',A)]
RUNS_S=[
('design 5.5','AIMED-ONE-STAGE',AIM),('1293','FIELDS-OF-4',V),
('floors','V5-CONDITIONALS-GONE',SUITE),('floors','V5-CONDITIONALS-GONE',AIM),('floors','V5-CONDITIONALS-GONE',SEEDED),
('1291','AT-REST-SKIPPED',AIM),('from the start','Y1-ORACLE-TOO',KE),('1293 sinks','Y1-DLQ-BLIND',V),
('1256','COUNT-NOT-JUDGED',FASTM),('1268','FEWER-CELLS',FASTM),('1268','FEWER-CELLS',BOTH),
('1258','PROCESS-AGAINST-ITSELF',BOTH),('1258','PROCESS-AGAINST-ITSELF',FASTM),
('1269','DET-AGAINST-ITSELF',BOTH),('1257','ROOTS-OF-THE-LAST-ONLY',CELL),('1269, 1297','ROOTS-OF-THE-LAST-ONLY',TWO),
('runner','HANG-AS-KILLED',HANG),('runner','OTHER-TEST-AS-KILLED',E+'a_failure_that_is_not_the_named_tests_kills_no_mutant'),('1313','SILENT-HANG-PASSES',SIL),
('from the start','NEVER-REFUSES',Y),
('1315','ISSUER-NOT-JUDGED',AL),('1315','ISSUER-NOT-JUDGED',ALL5),('1315','RECORDS-NOT-JUDGED',AL),('1315','LENGTH-NOT-JUDGED',AL),
('1315','D35-ONE-PARTITION',AL),('1315','D35-SECOND-RECORD',AL),('1315','TOO-MANY-THREADS-PASS',AL)]
exec(compile(src.replace('def test(plant','EDITS=EDITS_S; RUNS=RUNS_S\ndef test(plant',1),'plants4.py','exec'))
