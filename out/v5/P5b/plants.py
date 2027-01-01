#!/usr/bin/env python3
"""plants.py CLONE apply|run [NAME..] : the plants of lane P5b, one build, each behind the variable PLANT, which the program
`card-year` inherits from the test that starts it. Every plant errs at version 5 alone. PIPE-* errs in the pipeline alone and
ORACLE-* in the oracle alone. The named tests must be green without the plant and red with it. The runner is that of
out/v4/L4b/plants4.py."""
src=open('/home/julian/Projects/nanocrick-notes/out/v4/L4b/plants4.py').read()
on=lambda n:f'crate::plant("{n}")'
HELPER='''
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name)
}
'''
F='src/proof/fixtures.rs'; X='src/proof/compare.rs'; Y='src/proof/compare/payments.rs'; Z='src/proof/compare/payments/limit.rs'; W='src/proof/compare/payments/worked.rs'
D='src/proof/digest.rs'; R5='src/proof/report_cmd.rs'; OL='src/ops/limit.rs'; GL='oracle/src/legs.rs'; GS='oracle/src/settle.rs'; TL='src/proof/compare/payments/tests/limit.rs'
EDITS5=[
('src/lib.rs','pub mod world;\n','pub mod world;\n'+HELPER),
('oracle/src/lib.rs','mod plan;\n','mod plan;\n'+HELPER.replace('pub fn','pub(crate) fn')),
# the fixtures
(F,'''    let mutations = (!kinds.is_empty()).then_some(MutationRequest { seed: 1, kinds });
    Some(Fixture { name: name.to_owned(), params: limits.clone(), mutations })''',f'''    let mut kinds: Vec<(String, u32)> = kinds;
    if name == "hostile-limits" {{
        if {on("KIND-MISSING")} {{ kinds.pop(); }}
        if {on("NO-CHANGED")} {{ kinds.retain(|(k, _)| k != "limit_changed"); }}
        if {on("NO-BEFORE-OPENING")} {{ kinds.retain(|(k, _)| k != "limit_before_opening"); }}
        if {on("NO-REFUSED")} {{ kinds.retain(|(k, _)| k == "limit_changed" || k == "limit_before_opening"); }}
    }} else if let Some(first) = kinds.first_mut() {{
        if {on("COUNT-2")} {{ first.1 = 2; }}
        if {on("OTHER-KIND")} && first.0 == "request_repeated_after_limit" {{ first.0 = "limit_repeated".to_owned(); }}
    }}
    let mutations = (!kinds.is_empty()).then_some(MutationRequest {{ seed: if {on("SEED-2")} {{ 2 }} else {{ 1 }}, kinds }});
    let mut params = limits.clone();
    if {on("PARAMS")} {{ params.end_date -= 1; }}
    Some(Fixture {{ name: name.to_owned(), params, mutations }})'''),
(X,'of_every_scale.map(whole).into();',f'of_every_scale.map(whole).into();\n    if {on("CASE-MISSING")} {{ cases.pop(); }}\n    if {on("CASE-LAST")} {{ cases.last_mut().unwrap().epochs = EpochSelection::Last; }}'),
(X,'cases.extend(fixtures::hostile_limits_kinds().iter().map(|name| whole(name)));',f'cases.extend(fixtures::hostile_limits_kinds().iter().skip(usize::from({on("KIND-CASE-MISSING")})).map(|name| whole(name)));'),
# what the two sides of a comparison are made with
(X,'    fields(kind, rules_version).iter().find(|f| f.range().contains(&byte) && f.read(a) != f.read(b))',f'''    let rules_version = if rules_version == 5 && {on("FIELDS-OF-2")} {{ 2 }} else {{ rules_version }};
    let mut found = fields(kind, rules_version).iter().filter(|f| f.range().contains(&byte) && f.read(a) != f.read(b));
    if rules_version == 5 && {on("OWED-FIRST")} {{ found.last() }} else {{ found.next() }}'''),
('src/proof/predict.rs','        late_fee_first: params.late_fee_first,\n        late_fee_repeat: params.late_fee_repeat,\n        hold_days: params.hold_days,',f'''        late_fee_first: if params.rules_version == 5 && {on("FIRST-DEFAULT")} {{ 3_000 }} else {{ params.late_fee_first }},
        late_fee_repeat: if params.rules_version == 5 && {on("REPEAT-DEFAULT")} {{ 4_100 }} else {{ params.late_fee_repeat }},
        hold_days: if params.rules_version == 5 && {on("TERM-DEFAULT")} {{ 7 }} else {{ params.hold_days }},'''),
(Y,'            Rules::V5(payments, _, _, limits) => Rules::V5(payments, late_fees, holds, limits),',f'''            Rules::V5(payments, a, b, limits) => {{
                let (default_fees, default_holds) = ({on("WRITE-FEES")}, {on("WRITE-HOLDS")});
                Rules::V5(payments, if default_fees {{ a }} else {{ late_fees }}, if default_holds {{ b }} else {{ holds }}, limits)
            }}'''),
# the limit streams and their values
(Z,'    EXAMPLES.iter().map(limit_case).collect()\n',f'''    let mut cases: Vec<LimitCase> = EXAMPLES.iter().map(limit_case).collect();
    if {on("STREAM-GONE")} {{ cases.pop(); }}
    if {on("K1-TERM")} {{ cases[0].worked.stream.hold_days += 1; }}
    if {on("K33-TWO-TICKS-A-DAY")} {{ let k33 = &mut cases[32].worked.stream.records; k33.retain(|r| r.status_flag != status::TICK || r.timestamp_ns % (DAY_NS / 2) == 0); }}
    cases
'''),
(Z,'    // Stable, so that of two rows',f'    if {on("RESPONSES-GONE")} {{ values.retain(|(_, _, field, _)| *field != "response"); }}\n    // Stable, so that of two rows'),
(Z,'values.sort_by_key(|(at, ..)| ns(*at));',f'if {on("EARLIER-ROW")} {{ values.sort_by_key(|(at, ..)| std::cmp::Reverse(ns(*at))) }} else {{ values.sort_by_key(|(at, ..)| ns(*at)) }}'),
(Z,'take(if statement { usize::MAX } else { 1 })',f'take(if statement && !{on("CUT-ONLY")} {{ usize::MAX }} else {{ 1 }})'),
# the suite
(Y,'LIMIT_STREAMS, limit_streams);',f'LIMIT_STREAMS, if {on("COUNT-NOT-ASKED")} {{ LIMIT_STREAMS }} else {{ limit_streams }});'),
(Y,'''                    judged.push(limit::digest_failures(case, "oracle", &tagged));
                }
''',f'''                    judged.push(limit::digest_failures(case, "oracle", &tagged));
                }}
                for (n, muted) in [{on("AGREE-MUTE")}, {on("PIPE-MUTE")}, {on("ORACLE-MUTE")}, {on("DIGESTS-PIPE-MUTE")}, {on("DIGESTS-ORACLE-MUTE")}].into_iter().enumerate() {{
                    if muted && n < judged.len() {{ judged[n].clear(); }}
                }}
'''),
(Z,'    let wrong = sinks.into_iter()',f'    if {on("COUNTS-MUTE")} {{ return vec![]; }}\n    let wrong = sinks.into_iter()'),
(Y,'programs.oracle_with_tag(stream, limits::RUN_TAG)?',f'programs.oracle_with_tag(stream, if {on("TAG-76")} {{ 76 }} else {{ limits::RUN_TAG }})?'),
(Y,'both_versions(&four, &four.at_version(5))?',f'both_versions(&four, &if {on("SHORT-TERM")} {{ four.at_version(5).with_hold_days(3) }} else {{ four.at_version(5) }})?'),
(Y,'    let version = later.rules_version;\n    Ok(difference',f'''    let version = later.rules_version;
    let difference = difference.filter(|_| version != 5 || !({on("EQUAL-PIPE")} && program == "pipeline" || {on("EQUAL-ORACLE")} && program == "oracle"));
    Ok(difference'''),
(W,'            (Some(required), Some(found)) if required == found => None,',f'            (Some(required), Some(found)) if required == found || constants.rules_version() == 5 && {on("LIMIT-FREE")} && of.1 == "request_limit" => None,\n            (Some(_), Some(found)) if {on("NO-REQUIRED")} => Some(format!("{{}}: found {{found}}", place())),'),
# the pipeline
(OL,'        if auth.request_limit() == 0 {\n            return WITHIN_LIMIT;\n        }\n',f'''        if auth.request_limit() == 0 {{
            if {on("PIPE-COUNTS-WITHOUT-LIMIT")} {{ auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1)); }}
            return WITHIN_LIMIT;
        }}
'''),
(OL,'if auth.cycle_requests() >= auth.request_limit() {',f'if auth.cycle_requests() >= auth.request_limit().wrapping_add(u16::from({on("PIPE-ONE-MORE")})) {{'),
(OL,'|| n < u64::from(auth.limit_next())',f'|| n < u64::from(auth.limit_next()) && !{on("PIPE-REPEATS")}'),
(OL,'        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));\n        WITHIN_LIMIT',f'''        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));
        if {on("PIPE-OTHER-BYTE")} {{ auth.set_window_next(auth.window_next().wrapping_add(1)); }}
        WITHIN_LIMIT'''),
# the mask widened with it: the test has to find the byte where the engine's own check does not
(OL,'            owned_slot_bytes: OWNED_SLOT_BYTES,',f'            owned_slot_bytes: OWNED_SLOT_BYTES | if {on("PIPE-OTHER-BYTE")} {{ 0x30 }} else {{ 0 }},'),
# the oracle
(GL,'        slot.write(REQUEST_LIMIT, requests.to_le_bytes());',f'''        slot.write(REQUEST_LIMIT, requests.to_le_bytes());
        if {on("ORACLE-OLD-NUMBERS")} {{ slot.write::<2>(LIMIT_NEXT, slot.read(4)); }}'''),
(GL,'    if request_limit == 0 {\n        return true;',f'    if request_limit == 0 {{\n        if {on("ORACLE-COUNTS-WITHOUT-LIMIT")} {{ slot.write(CYCLE_REQUESTS, cycle_requests.wrapping_add(1).to_le_bytes()); }}\n        return true;'),
(GL,'if cycle_requests >= request_limit {',f'if cycle_requests >= request_limit + u16::from({on("ORACLE-ONE-MORE")}) {{'),
(GS,'        minimum_due: if plan.version_2 {\n            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))',f'''        minimum_due: if plan.version_2 {{
            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))
                - if params.rules_version == 5 && {on("NO-FEE")} {{ u32::from(u16::from_le_bytes(read(table, slot, statement::LATE_FEE))) }} else {{ 0 }}'''),
# the counts of a run and the statements, whose code is not this lane's
(D,'                counts.credited = counts.credited.wrapping_add(statement.payments());\n                counts.due = counts.due.wrapping_add(u64::from(statement.minimum_due()));\n                if statement.flags()',f'''                let five = constants.rules_version() == 5;
                if !(five && {on("CREDITED-LEDGERS-ONLY")}) {{ counts.credited = counts.credited.wrapping_add(statement.payments()); }}
                let fee = if five && {on("DUE-WITHOUT-FEE")} {{ u32::from(statement.late_fee()) }} else {{ 0 }};
                counts.due = counts.due.wrapping_add(u64::from(statement.minimum_due() - fee));
                if !(five && {on("MISSED-LEDGERS-ONLY")}) && statement.flags()'''),
(D,'            counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());\n            counts.waiting = counts.waiting.wrapping_add(ledger.payments_window(constants.rules_version()));\n            if ledger.past_due()',f'''            let five = constants.rules_version() == 5;
            if !(five && {on("CREDITED-STATEMENTS-ONLY")}) {{ counts.credited = counts.credited.wrapping_add(ledger.cycle_payments()); }}
            counts.waiting = counts.waiting.wrapping_add(ledger.payments_window(if five && {on("WAITING-WITH-OWED")} {{ 2 }} else {{ constants.rules_version() }}));
            if !(five && {on("MISSED-STATEMENTS-ONLY")}) && ledger.past_due()'''),
(D,'FeeCounts { on_statements: cut.map(|s| u64::from(s.late_fee())).sum(), not_on_a_statement: ledgers.map(|l| u64::from(l.cycle_late_fee())).sum() }',f'''{{
            let muted = |name| u64::from(!(constants.rules_version() == 5 && crate::plant(name)));
            FeeCounts {{ on_statements: cut.map(|s| u64::from(s.late_fee())).sum::<u64>() * muted("FEES-LEDGERS-ONLY"), not_on_a_statement: ledgers.map(|l| u64::from(l.cycle_late_fee())).sum::<u64>() * muted("FEES-STATEMENTS-ONLY") }}
        }}'''),
(R5,'*this_year += u64::from(s.late_fee());',f'if constants.rules_version() == 5 && {on("YEAR-OF-ONE")} {{ *this_year = 0; }}\n                *this_year += u64::from(s.late_fee());'),
(R5,'fees this year {this_year}, late fee up to {}", s.late_fee(),',f'fees this year {{this_year}}, late fee up to {{}}", if constants.rules_version() == 5 && {on("LATE-FEE-0")} {{ 0 }} else {{ s.late_fee() }},'),
# the look at each step, which is a test
(TL,'        let now = &alone.as_bytes()[..held.len()];\n',f'''        if {on("STEP-BLIND")} {{ for slot in 0..held.len() / 64 {{ if slot != record.domain_id as usize {{ alone.write_slot(slot as u32, &held.as_chunks::<64>().0[slot]); }} }} }}
        let now = &alone.as_bytes()[..held.len()];
'''),
]
M='proof-matrix limits::'; C='proof-compare '; U='lib proof::compare::payments::tests::limit::'; V='lib proof::compare::tests::'
M59=M+'limits_is_the_set_of_the_world_leaf_with_nothing_changed'; M60=M+'hostile_limits_applies_every_kind_of_version_five_once_in_one_request_under_seed_one'
M61=M+'each_kind_that_only_version_five_has_gets_a_fixture_with_three_applications_over_limits_under_seed_one'
M62=M+'hostile_limits_has_a_limit_that_is_refused_one_that_changes_nothing_and_one_before_the_opening'
M63=M+'the_fixture_of_the_requests_repeated_after_a_limit_has_a_leg_from_before_the_limit_that_the_oracle_counts_after_it'
HELD=M+'a_run_of_hostile_limits_prints_the_digest_held_here'; HASH=M+'the_ingress_of_the_seven_fixtures_of_one_kind_has_the_one_hash_held_here'
CASES5=V+'every_scale_compares_every_barrier_of_the_two_streams_with_limits_and_release_and_long_those_of_each_new_mutation_kind'
AGREE5=C+'the_oracle_agrees_with_the_engine_at_every_barrier_of_the_streams_with_limits'
IDS=U+'the_limit_cases_are_the_42_examples_of_the_page_with_records_of_their_own'; NUMBER=U+'a_suite_that_ran_another_number_of_limit_streams_fails'
STREAMS=U+'every_limit_case_is_the_stream_the_page_describes'; TERMS=U+'every_limit_stream_is_written_with_the_term_of_its_example_and_the_start_checks_accept_it'
WRITE=U+'a_stream_of_version_5_is_written_with_its_amounts_its_term_no_uncleared_purchases_and_the_default_limit_settings'
HOLD=U+'the_limit_cases_hold_every_value_the_page_states_of_a_barrier_and_no_other'; DIFF=U+'a_run_that_differs_from_the_oracle_fails_its_limit_case'
SELF=U+'each_program_is_held_to_the_limit_cases_by_itself'; GIVES=U+'the_oracle_gives_every_value_number_and_digest_stated_for_every_limit_case'
DSELF=U+'each_program_is_held_to_the_digests_of_y1_and_y16_by_itself'; ONE=U+'each_stated_value_of_a_limit_case_changed_by_one_in_either_program_is_a_failure_that_names_it'
STEPS=U+'card_limit_alone_changes_the_bytes_40_to_45_of_the_auth_slot_it_is_given_and_no_other'; NOTES=U+'an_operator_that_notes_the_count_in_the_ledger_as_well_fails_the_look_at_each_step'
ENDS=U+'a_limit_that_is_accepted_fails_the_comparison_of_the_versions_4_and_5'; OTHER=U+'a_program_that_runs_a_stream_without_a_limit_otherwise_at_version_5_fails_the_case_of_the_two_versions'
SAME=U+'the_cases_of_the_two_versions_run_the_records_of_expiry_and_of_l1_with_one_term'
RAN=C+'the_program_a_user_runs_takes_the_limit_of_k1_at_version_5_and_so_fails_the_comparison_of_the_versions'
case=lambda i:C+f'limit_case_{i}_holds_of_the_program_a_user_runs'
E45=C+'expiry_runs_alike_under_the_rules_versions_4_and_5'; L45=C+'l1_runs_alike_under_the_rules_versions_4_and_5'
OWN=C+'a_run_of_version_5_with_fee_amounts_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest'
T5=C+'a_run_of_version_5_with_a_term_of_its_own_agrees_with_the_model_compare_makes_from_the_manifest'; P5='lib proof::predict::tests::the_model_of_a_manifest_of_version_5_ends_holds_by_the_term_of_the_manifest'
B77=V+'the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_5'; C77=C+'an_owed_bit_turned_over_in_a_kept_image_of_version_5_is_reported_under_the_same_two_names'
Y1=C+'a_run_of_version_5_prints_the_payments_minimums_and_fees_of_y1'; LEFT=C+'a_run_of_version_5_prints_what_is_still_on_the_ledger_at_its_end'
PRINT=C+'the_statements_of_the_fee_cases_at_version_5_print_the_late_fees_and_the_totals_of_the_year_the_rules_state'
RUNS5=[
('PROOF-1259','PARAMS',M59),('PROOF-1260','KIND-MISSING',M60),('PROOF-1260','SEED-2',M60),('PROOF-1261','COUNT-2',M61),('PROOF-1261','SEED-2',M61),('PROOF-1261','OTHER-KIND',M61),('PROOF-1261','OTHER-KIND',HASH),
('PROOF-1262','NO-CHANGED',M62),('PROOF-1262','NO-BEFORE-OPENING',M62),('PROOF-1262','NO-REFUSED',M62),
('PROOF-1263','ORACLE-OLD-NUMBERS',M63),('PROOF-1263','OTHER-KIND',M63),
('PROOF-1264','CASE-MISSING',CASES5),('PROOF-1264','CASE-LAST',CASES5),('PROOF-1264','CASE-LAST',AGREE5),('PROOF-1264, 1265','PIPE-ONE-MORE',AGREE5),('PROOF-1264, 1265','ORACLE-ONE-MORE',AGREE5),('PROOF-1265','KIND-CASE-MISSING',CASES5),
('PROOF-1281','STREAM-GONE',IDS),('PROOF-1281','COUNT-NOT-ASKED',NUMBER),('PROOF-1281','K1-TERM',STREAMS),('PROOF-1281','K33-TWO-TICKS-A-DAY',STREAMS),('PROOF-1281','WRITE-HOLDS',TERMS),
('PROOF-1282','AGREE-MUTE',DIFF),('PROOF-1282','PIPE-REPEATS',case('k7')),
('PROOF-1284','PIPE-MUTE',SELF),('PROOF-1284','RESPONSES-GONE',HOLD),('PROOF-1284','EARLIER-ROW',HOLD),('PROOF-1284','CUT-ONLY',HOLD),('PROOF-1284','PIPE-ONE-MORE',case('k1')),('PROOF-1284, 1285','COUNTS-MUTE',ONE),
('PROOF-1285','ORACLE-MUTE',SELF),('PROOF-1285','ORACLE-ONE-MORE',GIVES),('PROOF-1285','ORACLE-ONE-MORE',case('k1')),
('PROOF-1286','DIGESTS-PIPE-MUTE',DSELF),('PROOF-1286','DIGESTS-ORACLE-MUTE',DSELF),('PROOF-1286','TAG-76',case('y1')),('PROOF-1286','TAG-76',case('y16')),
('PROOF-1287','PIPE-OTHER-BYTE',STEPS),('PROOF-1288','STEP-BLIND',NOTES),
('PROOF-1289','PIPE-COUNTS-WITHOUT-LIMIT',E45),('PROOF-1289','PIPE-COUNTS-WITHOUT-LIMIT',L45),('PROOF-1289','ORACLE-COUNTS-WITHOUT-LIMIT',E45),('PROOF-1289','ORACLE-COUNTS-WITHOUT-LIMIT',L45),('PROOF-1289','SHORT-TERM',SAME),('PROOF-1289','EQUAL-PIPE',OTHER),('PROOF-1289','EQUAL-ORACLE',OTHER),
('PROOF-1290','EQUAL-PIPE',ENDS),('PROOF-1290','EQUAL-ORACLE',ENDS),('PROOF-1290','EQUAL-PIPE',RAN),('PROOF-1290','EQUAL-ORACLE',RAN),
('PROOF-1294','LIMIT-FREE',ONE),('PROOF-1294','NO-REQUIRED',ONE),
('the arm of EdgeStream','WRITE-FEES',WRITE),('the arm of EdgeStream','WRITE-HOLDS',WRITE),
('PROOF-1067','NO-FEE','late_fee at_version_5_the_last_statement_asks_for_the_late_fee_as_well'),
('PROOF-1068','FIRST-DEFAULT',OWN),('PROOF-1068','REPEAT-DEFAULT',OWN),('PROOF-1234','TERM-DEFAULT',T5),('PROOF-1234','TERM-DEFAULT',P5),
('PROOF-1177','FIELDS-OF-2',B77),('PROOF-1177','OWED-FIRST',B77),('PROOF-1177','FIELDS-OF-2',C77),('PROOF-1177','OWED-FIRST',C77),
('PROOF-583','CREDITED-LEDGERS-ONLY',Y1),('PROOF-583','CREDITED-STATEMENTS-ONLY',LEFT),('PROOF-583','WAITING-WITH-OWED',LEFT),
('PROOF-584','DUE-WITHOUT-FEE',Y1),('PROOF-584','MISSED-LEDGERS-ONLY',Y1),('PROOF-584','MISSED-STATEMENTS-ONLY',LEFT),
('PROOF-1055','FEES-LEDGERS-ONLY',Y1),('PROOF-1055','FEES-STATEMENTS-ONLY',LEFT),
('PROOF-1052','LATE-FEE-0',PRINT),('PROOF-1053','YEAR-OF-ONE',PRINT),
('the pinned digest','PIPE-ONE-MORE',HELD),
]
exec(compile(src.replace('def test(plant','EDITS=EDITS5; RUNS=RUNS5\ndef test(plant',1),'plants4.py','exec'))
