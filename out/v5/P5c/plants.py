#!/usr/bin/env python3
"""plants.py CLONE apply|run [NAME..] : the plants of P5c, one build, each behind the variable PLANT. Each errs at version 5 alone.
The runner is that of v4/L4b/plants4.py: the named tests are green without the plant and red with it."""
import sys
src=open('/home/julian/projects/nanocrick-notes/out/v4/L4b/plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
K='src/proof/kills.rs'; M='src/proof/matrix.rs'; D='src/proof/determinism.rs'; U='src/proof/mutants.rs'; A='tests/alloc.rs'
EDITS_S=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
# matrix
(M,'''    let Partitions { all, corners } = partitions(rules_version);
    let mut cells = Vec::new();''',f'''    let Partitions {{ mut all, mut corners }} = partitions(rules_version);
    if rules_version == 5 && {on("PARTITION-GONE")} {{ all = &all[..7]; }}
    if rules_version == 5 && {on("OTHER-CORNERS")} {{ corners = [&[2, 2], &[1, 1, 1, 1]]; }}
    let mut cells = Vec::new();'''),
(M,'            let rings = if partition.len() == 1 { &[1024] }',f'            let rings = if partition.len() == 1 && !(partition == [4] && {on("RINGS-OF-ONE-STAGE")}) {{ &[1024][..] }}'),
(M,'Cell { partition: all[0], batch_size: None',f'Cell {{ partition: if all[0] == [4] && {on("VERIFIED-SPLIT")} {{ all[1] }} else {{ all[0] }}, batch_size: None'),
(M,'        (Scale::Fast, _) => 25,\n        _ => 132,',f'        (Scale::Fast, _) => if {on("COUNT-21")} {{ 21 }} else {{ 25 }},\n        _ => if {on("COUNT-60")} {{ 60 }} else {{ 132 }},'),
(M,'    Topology { partition: Some(partitions(rules_version).all[0].to_vec()), ',f'''    if rules_version == 5 && {on("SEPARATE-SPLIT")} {{
        return Topology {{ partition: Some(vec![1, 1, 1, 1]), ..Topology::default() }};
    }}
    Topology {{ partition: Some(partitions(rules_version).all[0].to_vec()), '''),
(M,'        ("export", expected.export == found.export),\n        ("digest", expected.digest == found.digest),',f'        ("export", expected.export == found.export || {on("MATRIX-BLIND")}),\n        ("digest", expected.digest == found.digest || {on("MATRIX-BLIND")}),'),
(M,'checks.push((EPOCHS, same_epochs(&expected.epochs, &found.epochs).err()));',f'checks.push((EPOCHS, same_epochs(&expected.epochs, &found.epochs).err().filter(|_| !(stream == "limits" && {on("MATRIX-BLIND-EPOCHS")}))));'),
(M,'    [&all[..1], &corners].concat()',f'    let mut of_it = [&all[..1], &corners].concat();\n    if rules_version == 5 && {on("PROCESSES-TWO")} {{ of_it.pop(); }}\n    if rules_version == 5 && {on("PROCESS-OTHER")} {{ of_it[1] = &[2, 2]; }}\n    of_it'),
(M,'    streams.extend(["hostile-payments", "limits"]);',f'    streams.extend(["hostile-payments", "limits"]);\n    streams.retain(|s| !(*s == "limits" && ({on("MATRIX-WITHOUT")} || scale == Scale::Fast && {on("MATRIX-NOT-AT-FAST")})));'),
# determinism
(D,'        streams.extend(["golden", "fees", "expiry", "limits"]);',f'        streams.extend(["golden", "fees", "expiry", "limits"]);\n        streams.retain(|s| !(*s == "limits" && {on("DETERMINISM-WITHOUT")}));'),
(D,'    if first.digest != second.digest {',f'    if first.digest != second.digest && !{on("DETERMINISM-BLIND-DIGEST")} {{'),
(D,'        y.life = x.life;',f'        y.life = x.life;\n        if {on("DETERMINISM-BLIND-ROOT")} {{ y.state_root = x.state_root; }}'),
# kills
(K,'        cases.extend([Schedule::Survivor0, aimed].map(|schedule| KillCase { stream, schedule }));\n    }\n',f'''        cases.extend([Schedule::Survivor0, aimed].map(|schedule| KillCase {{ stream, schedule }}));
    }}
    cases.retain(|c| !({on("Y1-FIXED-GONE")} && c.id() == "Y1-survivor-0" || {on("Y1-AT-FAST-GONE")} && scale == Scale::Fast && c.id() == "Y1-aimed"));
'''),
(K,'    let operators = chain_len(rules_version);',f'    let operators = if {on("PLANS-OF-THREE")} {{ 3 }} else {{ chain_len(rules_version) }};'),
(K,'DAY_NS / 24 * 11)',f'DAY_NS / 24 * (11 + u64::from({on("KILL-1-LATE")})))'),
(K,'Some(after_commit(COUNTED)), tick(CLOSED, (EIGHTH + 3) * DAY_NS), Some(after_commit(CLOSED))]',f'Some(after_commit(COUNTED - u64::from({on("KILL-2-EARLY")}))), tick(CLOSED, (EIGHTH + 3) * DAY_NS + DAY_NS / 24 * u64::from({on("KILL-3-LATE")})), Some(after_commit(CLOSED + u64::from({on("KILL-4-LATE")})))]'),
(K,'        LIMITS => 5,\n',f'        LIMITS => if {on("Y1-AS-4")} {{ 4 }} else {{ 5 }},\n        "limits" if {on("LIMITS-AS-4")} => 4,\n'),
(K,'for noted in [2, 3, 4, 5] {',f'for noted in [2, 3, 4, 5].into_iter().filter(|v| !(*v == 5 && {on("NO-LINES-OF-5")})) {{'),
(K,'(limits, n.limits_kill_seeds, n.kills_per_run),',f'(limits, if {on("SEEDS-2")} {{ n.limits_kill_seeds.min(2) }} else if {on("SEEDS-AT-FAST")} {{ 3 }} else {{ n.limits_kill_seeds }}, n.kills_per_run - u32::from({on("KILLS-24")})),'),
(K,'    let wrong = required.iter().filter_map(',f'''    let skipped = [("NO-LAST-LIMIT", "request_limit"), ("NO-LAST-COUNT", "cycle_requests"), ("NO-LAST-NEXT", "limit_next")];
    let wrong = required.iter().filter(|v| !skipped.iter().any(|(p, name)| crate::plant(p) && v.2 == *name)).filter_map('''),
(K,'        (found != required).then(',f'        (found != required && !({on("ONLY-TOO-LOW")} && found > required) && !({on("ONLY-TOO-HIGH")} && found < required)).then('),
(K,'        owed.extend([(assertion::AT_REST, 2), (assertion::LIMITS, 1)]);',f'        if !{on("ENDS-NOT-OWED")} {{ owed.extend([(assertion::AT_REST, 2), (assertion::LIMITS, 1)]); }}'),
(K,'keep_killed: year || is_aimed(case.schedule)',f'keep_killed: year || is_aimed(case.schedule) && !(case.stream == LIMITS && {on("Y1-NOT-KEPT")})'),
(K,'fees || expiries || limits ||',f'fees || expiries || limits && !{on("Y1-NOT-OWED")} ||'),
(K,'    if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {',f'''    let blind = case.stream == LIMITS && {on("Y1-NOT-COMPARED")};
    let compare = |dir: &Path| if blind {{ Ok(Checked {{ assertion: assertion::KILLED_ORACLE, failure: None }}) }} else {{ equals_oracle(assertion::KILLED_ORACLE, dir) }};
    if let Err(e) = compare_and_remove(run, killed, compare) {{'''),
# mutants
(U,'''        list.push(Mutant { id, covers, file, test, silent, find, replace });''',f'''        let mut entry = Mutant {{ id, covers, file, test, silent, find, replace }};
        if entry.id == "M-LIMIT-ZERO" && {on("ENTRY-GONE")} {{ continue; }}
        if entry.id == "M-LIMIT-ONE-MORE" && {on("ENTRY-OTHER-CASE")} {{ entry.test.name = entry.test.name.replace("_k1_", "_k2_"); }}
        if entry.id == "M-LIMIT-ONE-MORE" && {on("ENTRY-OTHER-CHANGE")} {{ entry.replace = entry.replace.replace(" > ", " == "); }}
        if entry.id == "M-LIMIT-MEMORY" && {on("SILENT-GONE")} {{ entry.silent = None; }}
        list.push(entry);'''),
# the program, for Y1 without a stop
('src/settle/settlement.rs','            self.auth(account).set_cycle_requests(0);',f'            if !{on("NEVER-RESET")} {{ self.auth(account).set_cycle_requests(0); }}'),
# the harness of the allocations
(A,'''        if let Some(first) = log.first {
''','''        if names.len() == 4 && index == 2 && nc_gym_card::plant("LIMIT-NOT-JUDGED") {
            continue;
        }
        if let Some(first) = log.first {
'''),
(A,'    if threads != stages {','    if threads != stages && !(names.len() == 4 && nc_gym_card::plant("THREADS-NOT-JUDGED")) {'),
(A,'        if self.manifest.rules_version() >= 5 { &OPERATORS_OF_VERSION_5 }','        if self.manifest.rules_version() >= 5 && nc_gym_card::plant("NAMES-SHIFTED") { &["card.edge", "card.limit", "card.network", "card.issuer"] } else if self.manifest.rules_version() >= 5 { &OPERATORS_OF_VERSION_5 }'),
]
T='lib proof::kills::tests::'; P='proof-matrix '; X='proof-matrix limits::'; E='proof-evidence mutants::'
SC=T+'at_every_scale_y1_has_its_fixed_plans_and_one_aimed_run'
PL=T+'the_fixed_plans_split_the_operators_of_the_rules_version_of_their_stream'
V=T+'a_killed_run_of_y1_with_another_limit_or_count_or_next_number_or_another_egress_fails'
OW=T+'a_finished_schedule_over_year_that_was_not_compared_does_not_pass_as_a_single_case_or_in_the_suite'
LI=T+'the_kills_over_each_stream_of_rules_version_5_are_on_its_lines_and_on_those_of_no_other_version'
SE=T+'from_the_scale_release_on_limits_runs_under_three_seeds_with_25_kills_each'
KE=T+'the_schedule_over_year_keeps_its_killed_run_and_alone_gives_each_life_3600_seconds_and_no_reference_of_it_is_compared'
PK='proof-kill a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle'
FULL=P+'from_version_5_on_the_full_matrix_is_every_combination_over_the_eight_partitions_of_four_operators'
FAST=P+'from_version_5_on_the_fast_matrix_is_eight_default_cells_one_verified_stage_and_sixteen_corner_cells'
COUNT=P+'a_stream_of_version_5_with_another_number_of_cells_than_25_or_132_fails_the_suite'
PROC=P+'the_partitions_of_version_5_that_run_as_processes_are_one_two_and_four_stages'
MS=P+'each_scale_of_the_matrix_adds_streams_to_the_one_before'; DS=P+'each_scale_of_determinism_adds_a_stream_to_the_one_before'
BOTH=X+'a_cell_and_a_process_and_two_processes_over_limits_pass'; TWO=X+'two_runs_of_limits_whose_exports_differ_in_the_count_of_one_account_do_not_agree'
CELL='lib proof::matrix::tests::a_cell_over_limits_whose_export_has_another_count_of_one_account_is_a_failed_case'
LIST=E+'the_list_holds_each_mutant_of_the_request_limit_of_the_design_with_the_case_named_there_as_its_test'
SIL=E+'each_mutant_that_decides_from_its_own_memory_is_listed_with_its_case_without_a_restart'
Y='proof-compare the_limit_case_y1_without_a_stop_holds_of_the_program_a_user_runs'
AL='alloc each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row'
RUNS_S=[('1254','PARTITION-GONE',FULL),('1254','RINGS-OF-ONE-STAGE',FULL),('1255','PARTITION-GONE',FAST),('1255','OTHER-CORNERS',FAST),('1255','VERIFIED-SPLIT',FAST),
('1256','COUNT-21',COUNT),('1256','COUNT-60',COUNT),('1257','SEPARATE-SPLIT',CELL),('1257','MATRIX-BLIND',CELL),('1257','MATRIX-BLIND-EPOCHS',CELL),
('1258','PROCESSES-TWO',PROC),('1258','PROCESS-OTHER',PROC),('1258','PROCESSES-TWO',BOTH),
('1267','SEEDS-2',SE),('1267','SEEDS-AT-FAST',SE),('1267','KILLS-24',SE),
('1268','MATRIX-WITHOUT',MS),('1268','MATRIX-NOT-AT-FAST',MS),('1268','MATRIX-NOT-AT-FAST',BOTH),('1269','DETERMINISM-WITHOUT',DS),('1269','DETERMINISM-WITHOUT',BOTH),
('1291','Y1-FIXED-GONE',SC),('1291','Y1-AT-FAST-GONE',SC),*[('1291',p,PK) for p in ('KILL-1-LATE','KILL-2-EARLY','KILL-3-LATE','KILL-4-LATE')],('459 at 5','PLANS-OF-THREE',PL),
('1292','Y1-AS-4',LI),('1292','LIMITS-AS-4',LI),('1292','NO-LINES-OF-5',LI),('1292','NO-LINES-OF-5',PK),
*[('1293, 1295',p,V) for p in ('NO-LAST-LIMIT','NO-LAST-COUNT','NO-LAST-NEXT','ONLY-TOO-LOW','ONLY-TOO-HIGH','Y1-NOT-COMPARED')],
('1293','ENDS-NOT-OWED',OW),('1293','Y1-NOT-OWED',OW),('1293','Y1-NOT-KEPT',KE),('1293','Y1-NOT-KEPT',PK),
('1297','MATRIX-BLIND',CELL),('1297','DETERMINISM-BLIND-DIGEST',TWO),('1297','DETERMINISM-BLIND-ROOT',TWO),
('1312','ENTRY-GONE',LIST),('1312','ENTRY-OTHER-CASE',LIST),('1312','ENTRY-OTHER-CHANGE',LIST),('1313','SILENT-GONE',SIL),('1313','NEVER-RESET',Y),
('1315','LIMIT-NOT-JUDGED',AL),('1315','THREADS-NOT-JUDGED',AL),('1315','NAMES-SHIFTED',AL)]
exec(compile(src.replace('def test(plant','EDITS=EDITS_S; RUNS=RUNS_S\ndef test(plant',1),'plants4.py','exec'))
