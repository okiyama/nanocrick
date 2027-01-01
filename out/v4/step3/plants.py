#!/usr/bin/env python3
"""plants.py CLONE apply|run [NAME..] : the plants of step 3 in the suites, one build. The runner is that of L4b/plants4.py."""
import sys,os,re,subprocess
src=open('/home/julian/Projects/nanocrick-notes/out/v4/L4b/plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
K='src/proof/kills.rs'; M='src/proof/matrix.rs'; D='src/proof/determinism.rs'
EDITS_S=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
# the aimed run over L26
(K,'        cases.extend([Schedule::Survivor0, aimed].map(|schedule| KillCase { stream, schedule }));\n    }\n',f'''        cases.extend([Schedule::Survivor0, aimed].map(|schedule| KillCase {{ stream, schedule }}));
    }}
    cases.retain(|c| !({on("L26-FIXED-GONE")} && c.id() == "L26-survivor-0" || {on("L26-AT-FAST-GONE")} && scale == Scale::Fast && c.id() == "L26-aimed"));
'''),
(K,'    plans_around(barriers, ONE_HOLD, FIRST_END, SECOND_END)',f'''    let off = |name| u64::from(crate::plant(name));
    plans_around(barriers, ONE_HOLD - off("KILL-1-EARLY"), FIRST_END - off("KILL-2-EARLY"), SECOND_END - off("KILL-4-EARLY"))'''),
(K,'[after(before), tick(first), after(first), tick(second)]',f'[after(before), tick(first), after(first + u64::from({on("KILL-3-LATE")})), tick(second)]'),
(K,'    let wrong = required.iter().filter_map(',f'''    let required = if {on("NO-LAST-HOLDS")} {{ &required[..required.len() - 1] }} else {{ required }};
    let skipped = [("NO-LAST-7", 7, "state"), ("NO-LAST-7", 7, "settled_s"), ("NO-LAST-STATE-8", 8, "state"), ("NO-LAST-SECOND-8", 8, "settled_s")];
    let wrong = required.iter().filter(|v| !skipped.iter().any(|(p, slot, name)| crate::plant(p) && (v.1, v.2) == (*slot, *name))).filter_map('''),
(K,'        (found != required).then(',f'        (found != required && !({on("ONLY-TOO-LOW")} && found > required) && !({on("ONLY-TOO-HIGH")} && found < required)).then('),
(K,'        owed.extend([(assertion::AT_REST, 2), (assertion::EXPIRIES, 1)]);',f'        if !{on("ENDS-NOT-OWED")} {{ owed.extend([(assertion::AT_REST, 2), (assertion::EXPIRIES, 1)]); }}'),
(K,'keep_killed: year || is_aimed(case.schedule)',f'keep_killed: year || is_aimed(case.schedule) && !(case.stream == EXPIRIES && {on("L26-NOT-KEPT")})'),
(K,'uncredited || fees || expiries ||',f'uncredited || fees || expiries && !{on("L26-NOT-OWED")} ||'),
(K,'    if let Err(e) = compare_and_remove(run, killed, |dir| equals_oracle(assertion::KILLED_ORACLE, dir)) {',f'''    let blind = case.stream == EXPIRIES && {on("L26-NOT-COMPARED")};
    let compare = |dir: &Path| if blind {{ Ok(Checked {{ assertion: assertion::KILLED_ORACLE, failure: None }}) }} else {{ equals_oracle(assertion::KILLED_ORACLE, dir) }};
    if let Err(e) = compare_and_remove(run, killed, compare) {{'''),
(K,'        EXPIRIES => 4,\n',f'        EXPIRIES => if {on("L26-AS-3")} {{ 3 }} else {{ 4 }},\n        "expiry" if {on("EXPIRY-AS-2")} => 2,\n'),
(K,'for noted in [2, 3, 4] {',f'for noted in [2, 3, 4].into_iter().filter(|v| !(*v == 4 && {on("NO-LINES-OF-4")})) {{'),
(K,'(expiry, n.expiry_kill_seeds, n.kills_per_run),',f'(expiry, if {on("SEEDS-2")} {{ n.expiry_kill_seeds.min(2) }} else if {on("SEEDS-AT-FAST")} {{ 3 }} else {{ n.expiry_kill_seeds }}, n.kills_per_run - u32::from({on("KILLS-24")})),'),
# matrix and determinism
(M,'    streams.push("hostile-payments");',f'    streams.retain(|s| !(*s == "expiry" && {on("MATRIX-WITHOUT")}));\n    streams.push("hostile-payments");'),
(M,'        ("export", expected.export == found.export),\n        ("digest", expected.digest == found.digest),',f'        ("export", expected.export == found.export || {on("MATRIX-BLIND")}),\n        ("digest", expected.digest == found.digest || {on("MATRIX-BLIND")}),'),
(D,'        streams.extend(["golden", "fees", "expiry"]);',f'        streams.extend(["golden", "fees", "expiry"]);\n        streams.retain(|s| !(*s == "expiry" && {on("DETERMINISM-WITHOUT")}));'),
(D,'            for dir in twice(name, scratch, prefix)? {',f'''            let dirs = twice(name, scratch, prefix)?;
            if {on("DETERMINISM-OTHER-STREAM")} {{
                for dir in &dirs {{
                    std::fs::remove_dir_all(dir).unwrap();
                    std::fs::create_dir_all(dir).unwrap();
                    make(&needed("hostile-expiry")?, dir)?;
                }}
            }}
            for dir in dirs {{
                if {on("DETERMINISM-RUNS-ONE")} && dir.to_string_lossy().ends_with("-2") {{
                    let first: &ProcessRun = &runs[0];
                    runs.push(first.clone());
                    continue;
                }}'''),
(D,'            let mut runs = Vec::new();','            let mut runs: Vec<ProcessRun> = Vec::new();'),
(D,'    if first.digest != second.digest {',f'    if first.digest != second.digest && !{on("DETERMINISM-BLIND-DIGEST")} {{'),
(D,'        y.life = x.life;',f'        y.life = x.life;\n        if {on("DETERMINISM-BLIND-ROOT")} {{ y.state_root = x.state_root; }}'),
]
T='lib proof::kills::tests::'
SC=T+'at_every_scale_l26_has_its_fixed_plans_and_one_aimed_run'; V=T+'a_killed_run_of_l26_with_an_open_hold_or_held_credit_or_another_second_or_another_egress_fails'
OW=T+'a_finished_schedule_over_year_that_was_not_compared_does_not_pass_as_a_single_case_or_in_the_suite'
LI=T+'the_kills_over_each_stream_of_rules_version_4_are_on_its_lines_and_on_those_of_no_other_version'
SE=T+'from_the_scale_release_on_expiry_runs_under_three_seeds_with_25_kills_each'
PK='proof-kill a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle'
KE=T+'the_schedule_over_year_keeps_its_killed_run_and_alone_gives_each_life_3600_seconds_and_no_reference_of_it_is_compared'
X='proof-matrix expiry::'; BOTH=X+'a_cell_and_a_process_and_two_processes_over_expiry_pass_at_the_scale_release'; TWO=X+'two_runs_of_expiry_whose_exports_differ_in_the_second_of_one_expiry_do_not_agree'
CELL='lib proof::matrix::tests::a_cell_over_expiry_whose_export_has_another_second_at_one_expiry_is_a_failed_case'
RUNS_S=[('PROOF-459','L26-FIXED-GONE',SC),('PROOF-1223','L26-AT-FAST-GONE',SC),*[('PROOF-1223',p,PK) for p in ('KILL-1-EARLY','KILL-2-EARLY','KILL-3-LATE','KILL-4-EARLY')],
('PROOF-1224','NO-LAST-7',V),('PROOF-1224','NO-LAST-STATE-8',V),('PROOF-1224','NO-LAST-SECOND-8',V),('PROOF-1224','NO-LAST-HOLDS',V),('PROOF-1224','ENDS-NOT-OWED',OW),
('PROOF-1226','ONLY-TOO-LOW',V),('PROOF-1226','ONLY-TOO-HIGH',V),('PROOF-1226','L26-NOT-COMPARED',V),
('PROOF-1235','L26-NOT-KEPT',KE),('PROOF-1235','L26-NOT-KEPT',PK),('PROOF-1235','L26-NOT-OWED',OW),
('PROOF-1225','L26-AS-3',LI),('PROOF-1225','EXPIRY-AS-2',LI),('PROOF-1225','NO-LINES-OF-4',LI),('PROOF-1225','L26-AS-3',PK),
('PROOF-1227','SEEDS-2',SE),('PROOF-1227','SEEDS-AT-FAST',SE),('PROOF-1227','KILLS-24',SE),
('PROOF-1228','MATRIX-WITHOUT',BOTH),('PROOF-1229','DETERMINISM-WITHOUT',BOTH),('PROOF-1229','DETERMINISM-OTHER-STREAM',BOTH),('PROOF-1229','DETERMINISM-RUNS-ONE',BOTH),
('PROOF-1230','MATRIX-BLIND',CELL),('PROOF-1230','DETERMINISM-BLIND-DIGEST',TWO),('PROOF-1230','DETERMINISM-BLIND-ROOT',TWO)]
exec(compile(src.replace('def test(plant','EDITS=EDITS_S; RUNS=RUNS_S\ndef test(plant',1),'plants4.py','exec'))
