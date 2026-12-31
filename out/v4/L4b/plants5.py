#!/usr/bin/env python3
"""plants5.py CLONE apply|run [NAME..] : the plants of L4b part 2, one build. The runner is that of plants4.py."""
N='/home/julian/Projects/nanocrick-notes/out/v4/L4b/'
src=open(N+'plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
K='src/proof/check.rs'; Y='src/proof/compare/payments.rs'; X='src/proof/compare/payments/expiry.rs'; W='src/proof/compare/payments/worked.rs'
S='src/settle/settlement.rs'; OS='oracle/src/settle.rs'; OP='oracle/src/plan.rs'; WP='src/wire/plan.rs'
EDITS_C=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
('oracle/src/lib.rs','mod plan;\n','mod plan;\n'+HELPER.replace('pub fn','pub(crate) fn')),
# the checker
(K,'        report.floor(&name("image judged"), all.max(1));',f'        report.floor(&name("image judged"), if {on("JUDGED-NO-FLOOR")} {{ 0 }} else {{ all.max(1) }});'),
(K,'report.assert(&name("image judged"), !checked.evaluated.is_empty(),',f'report.assert(&name("image judged"), {on("JUDGED-ALWAYS")} || !checked.evaluated.is_empty(),'),
(K,'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,',f'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4 && !{on("V18-OLD")},'),
# the streams and values
(X,'    EXAMPLES.iter().map(expiry_case).collect()\n',f'''    let mut cases: Vec<WorkedCase> = EXAMPLES.iter().map(expiry_case).collect();
    if {on("STREAM-GONE")} {{ cases.pop(); }}
    if {on("L21-AT-4")} {{ let l21 = &mut cases[20]; l21.stream = l21.stream.with_hold_days(7); }}
    if {on("L31-MIDNIGHT")} {{ let l31 = &mut cases[30].stream; let at = l31.records.iter().position(|r| (r.status_flag, r.sequence_id) == (status::CHECKPOINT, 9)).unwrap(); l31.records.remove(at); }}
    cases
'''),
(X,'    held.into_iter().map(',f'''    if {on("VALUE-GONE")} {{ held.retain(|(_, _, field), _| *field != "response"); }}
    if {on("ONE-VALUE-GONE")} && example.id == "L28" {{ held.remove(&(60, 6, "late_fee")).expect("a value"); }}
    if {on("L31-ROWS-GONE")} && example.id == "L31" {{ held.retain(|(epoch, _, _), _| *epoch != 9); }}
    held.into_iter().map('''),
(X,'        held.extend(FIELDS.1',f'        if {on("FIRST-ROW")} && held.contains_key(&(epoch, LEDGER, FIELDS.1[1])) {{ continue; }}\n        held.extend(FIELDS.1'),
(X,'span(cut, end, *slot, field, value)',f'span(cut, if {on("CUT-ONLY")} {{ cut }} else {{ end }}, *slot, field, value)'),
# the suite
(Y,'EXPIRY_STREAMS, expiry_streams);',f'EXPIRY_STREAMS, if {on("COUNT-NOT-ASKED")} {{ EXPIRY_STREAMS }} else {{ expiry_streams }});'),
(Y,'    if id == "L30" { 2 } else { 5 }',f'    if id == "L30" {{ if {on("L30-STOP-3")} {{ 3 }} else {{ 2 }} }} else if {on("STOP-4")} {{ 4 }} else {{ 5 }}'),
(Y,'''                vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                    resumed_failures(&case.stream.constants(1)?, epoch_id, &ran, &resumed),
                ]''',f'''                let mut judged = vec![
                    disagreement(&ran, &oracle),
                    worked::value_failures(case, "pipeline", &ran.outputs),
                    worked::value_failures(case, "oracle", &oracle),
                    unsound(&ran),
                    resumed_failures(&case.stream.constants(1)?, epoch_id, &ran, &resumed),
                ];
                for (n, muted) in [{on("AGREE-MUTE")}, {on("PIPE-MUTE")}, {on("ORACLE-MUTE")}, {on("UNSOUND-MUTE")}, {on("RESUMED-MUTE")}].into_iter().enumerate() {{
                    if muted {{ judged[n].clear(); }}
                }}
                judged'''),
(Y,'expiry::expiry_stream("L1").expect("a worked example").at_version(3) } else { worked::f0() }',f'expiry::expiry_stream("L1").expect("a worked example").at_version(3) }} else if {on("F0-IS-F8")} {{ worked::f8() }} else {{ worked::f0() }}'),
(Y,'three.with_hold_days(LONGEST_TERM)',f'three.with_hold_days(if {on("SHORT-TERM")} {{ 30 }} else {{ LONGEST_TERM }})'),
(Y,'    let version = later.rules_version;\n',f'''    let version = later.rules_version;
    let difference = difference.filter(|_| version != 4 || !({on("EQUAL-PIPE")} && program == "pipeline" || {on("EQUAL-ORACLE")} && program == "oracle"));
'''),
(W,'            (Some(required), Some(found)) if required == found => None,',f'            (Some(required), Some(found)) if required == found || constants.rules_version() == 4 && {on("HOLD-FREE")} && of.1 == "hold" => None,\n            (Some(_), Some(found)) if {on("NO-REQUIRED")} => Some(format!("{{}}: found {{found}}", place())),'),
# the pipeline
(S,'let over = approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term;',f'''static FIRST: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
            let first = *FIRST.get_or_init(|| second);
            let judged = if {on("CLOSED-DAY")} {{ second - second % 86_400 }} else {{ second }};
            let term = if {on("MIN-7")} {{ term.min(604_800) }} else {{ term }};
            let over = approval.state() == state::OPEN && i64::from(judged) - i64::from(approval.settled_s()) >= term;
            let over = over && !({on("FORGETS")} && approval.settled_s() < first);
            let over = over && !({on("LAST-HOLD")} && n == 0 && self.approval(account, 1).state() == state::OPEN);'''),
(S,'                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(second);',f'                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(if {on("SETTLED-MIDNIGHT")} {{ second - second % 86_400 }} else {{ second }});'),
(S,'approval.set_flags(flags::AFTER_END | over);',f'approval.set_flags(if {on("NO-MARK")} {{ over }} else {{ flags::AFTER_END | over }});'),
(WP,'let hold_days = if p.rules_version >= 4 { p.hold_days }',f'let hold_days = if {on("PIPE-ANY-TERM")} {{ 7 }} else if p.rules_version >= 4 || {on("PIPE-TERM-AT-3")} {{ p.hold_days }}'),
# the oracle
(OS,'    if t.u8(slot, approval::STATE) != OPEN || i64::from(now) - i64::from(confirmed_s) < term_s {',f'''    let term_s = if {on("MIN-7")} {{ term_s.min(604_800) }} else {{ term_s }};
    let judged = if {on("ORACLE-CLOSED-DAY")} {{ now - now % 86_400 }} else {{ now }};
    let now = if {on("ORACLE-MIDNIGHT")} {{ now - now % 86_400 }} else {{ now }};
    if t.u8(slot, approval::STATE) != OPEN || i64::from(judged) - i64::from(confirmed_s) < term_s {{'''),
(OP,'if params.rules_version >= 4 && !(1..=3_660).contains(&params.hold_days) {',f'if (params.rules_version >= 4 && !{on("ORACLE-ANY-TERM")} || {on("ORACLE-TERM-AT-3")}) && !(1..=3_660).contains(&params.hold_days) {{'),
]
L='lib proof::compare::payments::tests::expiry::'; P='proof-compare '
IDS=L+'the_expiry_cases_are_those_of_the_page_and_x2_has_no_stream'
STREAMS=L+'every_expiry_case_is_the_stream_the_page_describes'
HOLD=L+'the_expiry_cases_hold_every_value_the_page_states_of_a_barrier_and_no_other'
COUNT=L+'each_example_has_as_many_stated_values_as_the_page'
ONE=L+'each_stated_value_changed_by_one_in_either_program_is_a_failure_that_names_it'
GIVES=L+'the_oracle_gives_every_value_stated_for_every_expiry_case'
NOON=L+'l31_requires_of_each_program_both_holds_ended_with_the_second_of_the_step_at_noon'
X2=L+'both_programs_accept_and_refuse_the_run_parameters_of_x2'
SELF=L+'each_program_is_held_to_the_expiry_cases_by_itself'
DIFF=L+'a_run_that_differs_from_the_oracle_fails_its_expiry_case'
VIOL=L+'a_violated_invariant_or_a_barrier_that_was_not_judged_fails_an_expiry_case'
NUMBER=L+'a_suite_that_ran_another_number_of_expiry_streams_fails'
STOP=L+'an_expiry_case_is_stopped_at_its_fifth_barrier_or_l30_at_its_second_and_must_go_on_as_the_uninterrupted_run'
RECORDS=L+'the_cases_of_the_two_versions_run_the_records_of_l1_and_of_f0_with_the_longest_term'
ENDS=L+'a_hold_that_ends_fails_the_comparison_of_the_versions_3_and_4'
RAN=P+'the_program_a_user_runs_ends_the_hold_of_l1_at_version_4_and_so_fails_the_comparison_of_the_versions'
case=lambda i:P+f'expiry_case_{i}_holds_of_the_program_a_user_runs'
V34=P+'l1_runs_alike_under_the_rules_versions_3_and_4_with_a_term_that_outlasts_it'
RUNS_C=[
('PROOF-1237','JUDGED-NO-FLOOR','proof-check the_suite_invariants_holds_at_every_barrier_of_its_streams'),
('PROOF-1237','JUDGED-ALWAYS','lib proof::check::tests::an_image_that_no_invariant_judged_fails_the_suite'),
('PROOF-1207','STREAM-GONE',IDS),('PROOF-1207','COUNT-NOT-ASKED',NUMBER),('PROOF-1207','L21-AT-4',STREAMS),
('PROOF-1208','AGREE-MUTE',DIFF),('PROOF-1208','NO-MARK',case('l5')),('PROOF-1208','L31-MIDNIGHT',STREAMS),
('PROOF-1209','PIPE-MUTE',SELF),('PROOF-1209','VALUE-GONE',HOLD),('PROOF-1209','ONE-VALUE-GONE',HOLD),('PROOF-1209','ONE-VALUE-GONE',COUNT),('PROOF-1209','FIRST-ROW',HOLD),('PROOF-1209','CUT-ONLY',HOLD),
('PROOF-1210','ORACLE-MUTE',SELF),('PROOF-1210','ORACLE-MIDNIGHT',GIVES),
('PROOF-1211','HOLD-FREE',ONE),('PROOF-1211','NO-REQUIRED',ONE),
('PROOF-1212','PIPE-ANY-TERM',X2),('PROOF-1212','PIPE-TERM-AT-3',X2),('PROOF-1212','ORACLE-ANY-TERM',X2),('PROOF-1212','ORACLE-TERM-AT-3',X2),
('PROOF-1213','STOP-4',STOP),('PROOF-1213','L30-STOP-3',STOP),('PROOF-1213','RESUMED-MUTE',STOP),('PROOF-1213','FORGETS',case('l26')),('PROOF-1213','FORGETS',case('l30')),
('PROOF-1214','MIN-7',V34),('PROOF-1214','SHORT-TERM',RECORDS),('PROOF-1214','F0-IS-F8',RECORDS),('PROOF-1214','EQUAL-PIPE',L+'a_program_that_runs_a_stream_without_an_expiry_otherwise_at_version_4_fails_the_case_of_the_two_versions'),
('PROOF-1215','EQUAL-PIPE',ENDS),('PROOF-1215','EQUAL-ORACLE',ENDS),('PROOF-1215','EQUAL-PIPE',RAN),
('PROOF-1236','CLOSED-DAY',case('l31')),('PROOF-1236','SETTLED-MIDNIGHT',case('l31')),('PROOF-1236','LAST-HOLD',case('l31')),('PROOF-1236','ORACLE-CLOSED-DAY',case('l31')),('PROOF-1236','ORACLE-MIDNIGHT',case('l31')),('PROOF-1236','L31-ROWS-GONE',NOON),
('PROOF-1204','UNSOUND-MUTE',VIOL),('PROOF-1204','V18-OLD',case('l1')),
]
exec(compile(src.replace('def test(plant','EDITS=EDITS_C; RUNS=RUNS_C\ndef test(plant',1),'plants4.py','exec'))
