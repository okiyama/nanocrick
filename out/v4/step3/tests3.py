import re
def edit(path, pairs):
    s=open(path).read()
    for a,b in pairs:
        assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
    open(path,'w').write(s)
edit('src/proof/kills/tests.rs',[('&slots[*at..at + bytes.len()], &bytes[..]','&slots[*at..*at + bytes.len()], &bytes[..]'),('slots[*at..at + bytes.len()].copy','slots[*at..*at + bytes.len()].copy')])
rows=[
("M-HOLD-NEVER-ENDS","rules-6.1","L1",["self.end_holds(account, hold_days);"],"let _ = hold_days;","end_holds"),
("M-HOLD-AT-VERSION-3","rules-6.1","L21",["(closed.is_empty(), self.k.hold_days())"],"(self.k.rules_version() == 3).then_some(7)",">= 4"),
("M-HOLD-END-EXCLUSIVE","rules-6.1","L2",[">= term"],"> term",">="),
("M-HOLD-FROM-REQUEST","rules-6.1","L23",["i64::from(second) - i64::from(approval.settled_s())"],"i64::from(second) - i64::from(approval.request_s())","settled_s"),
("M-HOLD-AT-ANY-STEP","rules-6.1","L25",["if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {"],"if let Some(hold_days) = self.k.hold_days() {","closed"),
("M-HOLD-TERM-OF-7","rules-6.1","L20",["i64::from(hold_days) * i64::from(DAY_S)"],"7 * i64::from(DAY_S)","i64::from(hold_days)"),
("M-HOLD-BEFORE-POSTING","rules-6.1","L4",["self.settle_approvals(account, ","self.end_holds(account, hold_days);"],"approval.state() == state::OPEN && i64::from(second) - i64::from(approval.settled_s()) >= term","self.end_holds"),
("M-HOLD-END-OF-CLOSED-DAY","rules-6.1","L31",["i64::from(second) - i64::from(approval.settled_s())"],"i64::from(second / DAY_S * DAY_S) - i64::from(approval.settled_s())","i64::from(second) -"),
("M-HOLD-ONE-PER-STEP","rules-6.1","L31",["approval.set_state(state::EXPIRED);","approval.set_settled_s(second);"],"approval.set_settled_s(second);\n                break;","over"),
("M-HOLD-FIRST-WITHIN-TERM","rules-6.1","L32",["if over && !is_due(&approval) {"],"if approval.state() == state::OPEN && !over {\n                break;","set_settled_s"),
("M-HOLD-MIDNIGHT-WRITTEN","rules-6.1","L10",["approval.set_state(state::EXPIRED);","approval.set_settled_s(second);"],"approval.set_settled_s(second / DAY_S * DAY_S);","set_settled_s(second)"),
("M-HOLD-LATE-KEEPS-SECOND","rules-6.3","L5",["if confirmed || posted {","approval.set_settled_s(second);"],"if approval.state() != state::EXPIRED {","set_settled_s(0)"),
("M-HOLD-LATE-NOT-COUNTED","rules-6.3","L5",["ledger.set_cycle_purchase_count(ledger.cycle_purchase_count().wrapping_add(1));"],"if approval.state() != state::EXPIRED {","set_cycle_purchases"),
("M-HOLD-ONLY-NAMED","rules-6.1","L1",["self.settle_approvals(account, (window.start..window.end).chain(beside), &mut settled);","self.end_holds(account, hold_days);"],"for n in named {","self.end_holds"),
("M-HOLD-SECOND-KEPT","rules-6.1","L1",["approval.set_state(state::EXPIRED);","approval.set_settled_s(second);"],"approval.set_state(state::EXPIRED);","set_settled_s"),
("M-HOLD-NOT-RELEASED","rules-6.1","L1",["ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));"],"","set_confirmed_holds"),
("M-HOLD-AFTER-OPEN-TO-BUY","rules-6.1","L11",["self.end_holds(account, hold_days);","self.derive_open_to_buy(account);"],"self.derive_open_to_buy(account);\n            if let (false, Some(hold_days))","self.credit_payments(account);\n            }\n            if let (false"),
("M-HOLD-LATE-NOT-POSTED","rules-6.3","L5",["state::EXPIRED if rules_version >= 4 => {"],"return false;","set_posted"),
("M-HOLD-LATE-CAPPED","rules-6.3","L27",["let posted = post(&mut approval, &mut ledger, self.k.rules_version());"],"self.auth(account).open_to_buy().clamp(0, ","set_flags"),
("M-HOLD-LATE-CLEARS","rules-6.3","L5",["approval.set_flags(flags::AFTER_END | over);"],"approval.set_state(state::CLEARED);","set_hold"),
("M-HOLD-LATE-UNMARKED","rules-6.3","L5",["approval.set_flags(flags::AFTER_END | over);"],"approval.set_flags(over);","AFTER_END"),
("M-HOLD-LATE-OVER-UNMARKED","rules-6.3","L7",["flags::OVER_CLEARED","approval.set_flags(flags::AFTER_END | over);"],"approval.set_flags(flags::AFTER_END);","OVER_CLEARED"),
("M-HOLD-LATE-RELEASES-AGAIN","rules-6.3","L12",["approval.set_flags(flags::AFTER_END | over);"],"ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));","set_state"),
("M-HOLD-MEMORY","rules-6.1","L26-aimed",["self.end_holds(account, hold_days);"],"static ENDS: ","self.end_holds"),
]
assert len(rows)==24
def q(t): return '"'+t.replace('\\','\\\\').replace('"','\\"').replace('\n','\\n')+'"'
body=''.join(f'''    Row {{ id: {q(i)}, covers: {q(c)}, file: SETTLEMENT, case: {"L26_AIMED" if l=="L26-aimed" else q(l)},
        find: &[{", ".join(map(q,f))}],
        with: {q(w)}, without: {q(wo)} }},
''' for i,c,l,f,w,wo in rows)
E='tests/proof-evidence/mutants.rs'
edit(E,[
('const F0_AIMED: &str = "F0-aimed";\n','const F0_AIMED: &str = "F0-aimed";\n/// The kill schedule over L26, a case of `attack kills`.\nconst L26_AIMED: &str = "L26-aimed";\n'),
('fn rows() -> impl Iterator<Item = &\'static Row> {\n    PAYMENT_MUTANTS.iter().chain(&FEE_MUTANTS).chain(&OWED_MUTANTS)\n}',
'''/// The table of the mutants of the expiry, in its order.
#[rustfmt::skip]
const HOLD_MUTANTS: [Row; 24] = [
'''+body+'''];

fn rows() -> impl Iterator<Item = &'static Row> {
    PAYMENT_MUTANTS.iter().chain(&FEE_MUTANTS).chain(&OWED_MUTANTS).chain(&HOLD_MUTANTS)
}

/// Whether the case is one of the suite `kills`, and not of `oracle`.
fn is_aimed(case: &str) -> bool {
    [F0_AIMED, L26_AIMED].contains(&case)
}'''),
('/// The test of a case of `proof-design.md` §9.3 and §9.4, which','/// The test of a case of `proof-design.md` §9.3 to §9.5, which'),
('''        return NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name };
    }
''','''        return NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name };
    }
    if case == L26_AIMED {
        let name = "a_run_killed_on_both_sides_of_two_expiries_ends_each_hold_once_and_equals_the_oracle".to_owned();
        return NamedTest { package: "nc-gym-card".into(), target: "proof-kill".into(), name };
    }
'''),
('''                let family = if case.starts_with('T') { "overtaken" } else if case.starts_with('P') { "payment" } else { "fee" };''',
'''                let family = match &case[..1] {
                    "T" => "overtaken",
                    "P" => "payment",
                    "L" => "expiry",
                    _ => "fee",
                };'''),
('row.case != F0_AIMED && killer(row.case) == *test','!is_aimed(row.case) && killer(row.case) == *test'),
('// The kill schedule has a test','// A kill schedule has a test'),
('rows().filter(|row| row.case != F0_AIMED)','rows().filter(|row| !is_aimed(row.case))'),
('''// @spec NC-GYM-CARD-PROOF-640, NC-GYM-CARD-PROOF-1094, NC-GYM-CARD-PROOF-1189
#[test]''','''// @spec NC-GYM-CARD-PROOF-640, NC-GYM-CARD-PROOF-1094, NC-GYM-CARD-PROOF-1189, NC-GYM-CARD-PROOF-1231
#[test]'''),
('''/// What the defect changes shows after a restart alone''','''// @spec NC-GYM-CARD-PROOF-1231
#[test]
fn the_list_holds_each_mutant_of_the_expiry_of_the_design_with_the_case_named_there_as_its_test() {
    assert_eq!(unlisted(&HOLD_MUTANTS, "M-HOLD-"), Vec::<String>::new());
}

/// The cases of the design's table, read from it, in its order.
// @spec NC-GYM-CARD-PROOF-1231
#[test]
fn the_rows_of_the_expiry_mutants_name_the_cases_of_the_table_of_the_design() {
    let design = read(&workspace().join("docs/intent/gym/card-year/proof/proof-design.md"));
    let table = design.split_once("\\nThe expiry has these mutants, made in settlement").expect("the table").1;
    let rows = table.lines().skip_while(|l| !l.starts_with("|---|")).skip(1).take_while(|l| l.starts_with('|'));
    let named: Vec<&str> = rows.map(|l| l.split('|').nth(2).expect("a second column").trim().split([' ', '.']).next().unwrap().trim_matches('`')).collect();
    assert_eq!(named, HOLD_MUTANTS.iter().map(|row| row.case).collect::<Vec<_>>());
}

/// What the defect changes shows after a restart alone'''),
('NC-GYM-CARD-PROOF-1095, NC-GYM-CARD-PROOF-1096, NC-GYM-CARD-PROOF-1190\n#[test]\nfn each_mutant','NC-GYM-CARD-PROOF-1095, NC-GYM-CARD-PROOF-1096, NC-GYM-CARD-PROOF-1190, NC-GYM-CARD-PROOF-1232\n#[test]\nfn each_mutant'),
('''    assert_eq!(silent("M-OWED-MEMORY"), Some(without_a_stop));
''','''    assert_eq!(silent("M-OWED-MEMORY"), Some(without_a_stop));
    let without_a_stop = NamedTest { name: "the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs".into(), ..killer("L26") };
    assert_eq!(silent("M-HOLD-MEMORY"), Some(without_a_stop));
'''),
('''// ---- The runner, over a scripted Cargo ---''','''/// The part of `attack mutants` that rules version 4 added, over the same baseline. `NC_CARD_MUTANTS` as above.
// @spec NC-GYM-CARD-PROOF-1231, NC-GYM-CARD-PROOF-1232
#[test]
#[ignore = "run by hand: a part of `attack mutants`, which is in no fast tier"]
fn the_mutants_of_rules_version_4_are_killed() {
    let mut list: Vec<Mutant> = list().into_iter().filter(|m| m.id.starts_with("M-HOLD-")).collect();
    assert_eq!(list.len(), HOLD_MUTANTS.len());
    if let Ok(ids) = std::env::var("NC_CARD_MUTANTS") {
        list.retain(|m| ids.split(',').any(|id| id == m.id));
        assert_eq!(list.len(), ids.split(',').count(), "{ids}");
    }
    let copy = scratch("mutants-of-version-4").join("copy");
    copy_workspace(&workspace(), &copy).unwrap();
    let run = run_mutants(&list, &copy, &mut ProcessCargo::from_env()).unwrap();
    println!("{}", run.render(&[]));
    assert_eq!(run.exit_code(), 0, "{}", run.render(&[]));
}

// ---- The runner, over a scripted Cargo ---'''),
])
edit('tests/proof-compare.rs',[('''/// A finished run of a stream in a directory of its own, every image kept.''','''/// The case L26 of the suite is also stopped and resumed, between the approval and the expiry. The suite `mutants` runs this
/// test on a settlement that lists the ends of terms in its own memory, where it has to pass as it does here.
// @spec NC-GYM-CARD-PROOF-1232
#[test]
fn the_expiry_case_l26_without_a_stop_holds_of_the_program_a_user_runs() {
    let case = expiry_cases().into_iter().find(|c| c.id == "L26").unwrap();
    let ran = CardYear { binary: EXE.into(), scratch: scratch("l26-without-a-stop") }.pipeline("L26", &case.stream).unwrap();
    assert!(ran.comparison.passed() && ran.comparison.sinks_whole == Some(true), "{:?}", ran.comparison.difference);
    assert_eq!((ran.comparison.compared.len(), ran.checked, &ran.violations), (ran.outputs.tables.len(), ran.outputs.tables.len(), &vec![]));
    assert_eq!(value_failures(&case, "pipeline", &ran.outputs), Vec::<String>::new());
    assert_eq!(savepoint_failures("pipeline", &ran.outputs), Vec::<String>::new());
}

/// A finished run of a stream in a directory of its own, every image kept.''')])
