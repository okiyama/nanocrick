"""The inspector's plants, each behind NC_INSPECT_PLANT=<id>, written into a clone at 068c789d."""
import sys, pathlib
R = pathlib.Path(sys.argv[1]) / "gym/card-year/src"
def sub(path, old, new, count=1):
    p = R / path; t = p.read_text()
    assert t.count(old) == count, (path, old[:60], t.count(old))
    p.write_text(t.replace(old, new))
P = 'crate::plant("%s")'
def pl(i): return P % i

sub("lib.rs", "pub mod limits;", '''/// Inspector: whether this plant is switched on.
pub fn plant(id: &str) -> bool {
    static ON: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ON.get_or_init(|| std::env::var("NC_INSPECT_PLANT").unwrap_or_default()) == id
}

pub mod limits;''')

S = "settle/settlement.rs"
sub(S, "current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current;", f"current.saturating_sub(if {pl('SETTLE-069')} || {pl('SETTLE-069b')} && current >= 13 {{ 5 }} else {{ u32::from(LATE_FEE_CYCLES) }})..current;")
sub(S, "self.statement(account, cycle).late_fee() != 0));", f"if {pl('SETTLE-091')} {{ self.statement(account, cycle).flags() & statement_flags::PAST_DUE != 0 }} else {{ self.statement(account, cycle).late_fee() != 0 }}));")
sub(S, "let fee = u32::from(amount).min(self.statement(account, current - 1).minimum_due()) as u16;",
    f"let unpaid = if {pl('SETTLE-072')} {{ ledger.cycle_payments().max(0) as u32 }} else {{ 0 }};\n        let fee = u32::from(amount).min(self.statement(account, current - 1).minimum_due() - unpaid) as u16;")
sub(S, "if statement.due_day() == day && ledger.cycle_payments() < i64::from(statement.minimum_due()) {",
    f"let on_the_day = statement.due_day() == day || {pl('SETTLE-074')} && statement.due_day() + 1 == day;\n            let credited = ledger.cycle_payments();\n            let minimum = i64::from(statement.minimum_due());\n            if on_the_day && (credited < minimum || {pl('SETTLE-073')} && credited == minimum) {{")
sub(S, "ledger.set_payments_window(0, self.k.rules_version());\n    }", f'''ledger.set_payments_window(0, self.k.rules_version());
        if self.k.rules_version() >= 3 && {pl('SETTLE-092')} {{
            ledger.set_payments_owed(0);
        }}
        if self.k.rules_version() >= 3 && {pl('SETTLE-075')} && ledger.cycle_late_fee() != 0 {{
            let last = self.statement(account, u32::from(ledger.cycles_closed()) - 1);
            if ledger.cycle_payments() >= i64::from(last.minimum_due()) {{
                ledger.set_posted_balance(ledger.posted_balance() - i64::from(ledger.cycle_late_fee()));
                ledger.set_cycle_late_fee(0);
            }}
        }}
    }}''')
sub(S, "            if self.has_payments() {\n                self.credit_payments(account);", f"            if self.has_payments() && !{pl('SETTLE-093')} {{\n                self.credit_payments(account);")
sub(S, "        for account in 0..self.k.accounts() {\n            self.derive_open_to_buy(account);", f"        for account in 0..self.k.accounts() {{\n            if self.has_payments() && {pl('SETTLE-093')} {{\n                self.credit_payments(account);\n            }}\n            self.derive_open_to_buy(account);")
sub(S, "    ledger.set_cycle_late_fee(0);\n    fee\n", f"    if !{pl('STMT-061')} {{\n        ledger.set_cycle_late_fee(0);\n    }}\n    fee\n")
sub(S, "    // At most `MAX_AMOUNT`, so the cast keeps the value.\n", f"    if {pl('STMT-059')} {{\n        return ((balance / MINIMUM_PAYMENT_DIVISOR).max(MINIMUM_PAYMENT_FLOOR) + i64::from(late_fee)).min(balance).min(MAX_AMOUNT) as u32;\n    }}\n    // At most `MAX_AMOUNT`, so the cast keeps the value.\n")

N = "ops/network.rs"
sub(N, "    if below < 2 || below > OWED_NUMBERS + 1 {", f"    if below == OWED_NUMBERS + 1 && {pl('AUTH-056')} {{\n        return false;\n    }}\n    if below == OWED_NUMBERS + 2 && {pl('AUTH-074')} {{\n        return true;\n    }}\n    if below < 2 || below > OWED_NUMBERS + 1 {{")
sub("wire/plan.rs", "            if !range.contains(&value) {", f"            if value == 65_536 && {pl('WIRE-141')} {{\n                continue;\n            }}\n            if !range.contains(&value) {{")

C = "proof/report_cmd.rs"
sub(C, "let this_year = of_year.entry(civil(s.closing_day()).year).or_default();",
    f"let before: u64 = of_year.get(&civil(s.closing_day()).year).copied().unwrap_or_default();\n                let year_day = if {pl('STMT-064')} {{ s.cut_day() }} else if {pl('STMT-101')} {{ s.due_day() }} else {{ s.closing_day() }};\n                let this_year = of_year.entry(civil(year_day).year).or_default();")
sub(C, '*text += &format!(", late fee {}, fees this year {this_year}, late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));',
    f'''let shown = if {pl('STMT-063')} {{ s.late_fee().min(amounts.first) }} else {{ s.late_fee() }};
                let year = if {pl('STMT-075')} {{ before }} else {{ *this_year }};
                *text += &format!(", late fee {{shown}}, fees this year {{year}}");
                if s.minimum_due() != 0 || !{pl('STMT-103')} {{
                    *text += &format!(", late fee up to {{}}", amounts.first.max(amounts.repeat));
                }}''')
K = "proof/check.rs"
sub(K, "let charged = statement_fees(input, account) + cycle_fee(input, account);", f"let charged = statement_fees(input, account) + if {pl('INV-002')} {{ 0 }} else {{ cycle_fee(input, account) }};")
sub(K, "let late_fee = if c.rules_version() >= 3 { i128::from(s.late_fee()) } else { 0 };", f"let late_fee = if c.rules_version() >= 3 && !{pl('INV-003')} {{ i128::from(s.late_fee()) }} else {{ 0 }};")
sub(K, "- cycle_payments(input, account) + cycle_fee(input, account);", f"- cycle_payments(input, account) + if {pl('INV-004')} {{ 0 }} else {{ cycle_fee(input, account) }};")
sub(K, ".find(|&at| bytes[at] != 0) {", f".find(|&at| bytes[at] != 0 && !(at == 57 && kind == SlotKind::Ledger && rules_version == 3 && {pl('INV-013')})) {{")
sub(K, "    let (base, next) = (auth.window_base(), auth.window_next());\n    f.require(next >= base", f"    if input.clean != Some(true) && c.rules_version() >= 3 && {pl('INV-019')} {{\n        f.equal(Invariant::V(21), ledger_id, \"payments_window\", 0, ledger.payments_window(c.rules_version()).into());\n    }}\n    let (base, next) = (auth.window_base(), auth.window_next());\n    f.require(next >= base")
sub(K, "    balance.min(MAX_AMOUNT).min(", f"    if {pl('INV-030')} {{\n        return balance.min(MAX_AMOUNT).min((balance / MINIMUM_PAYMENT_DIVISOR).max(MINIMUM_PAYMENT_FLOOR) + i64::from(late_fee));\n    }}\n    balance.min(MAX_AMOUNT).min(")
sub(K, 'f.equal(v22, id, "payments_owed", expected.into(), LedgerSlot(slot(input.slots, id)).payments_owed().into());', f'let judged: u8 = if {pl("INV-033")} {{ 0b0_1111 }} else {{ 0b1_1111 }};\n            f.equal(v22, id, "payments_owed", (expected & judged).into(), (LedgerSlot(slot(input.slots, id)).payments_owed() & judged).into());')
sub(K, "let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize)..cycle];", f"let searched = &cut[cycle.saturating_sub(if {pl('INV-036')} && cycle < cut.len() {{ 7 }} else {{ CYCLES_LOOKED_BACK as usize }})..cycle];")
sub(K, "        amount.min(cut[last].minimum_due())", f"        if {pl('INV-037')} && cycle == cut.len() {{\n            return amount;\n        }}\n        amount.min(cut[last].minimum_due())")
sub(K, "        if version_3 {\n            late_fees(input, account, &mut f);", f"        if version_3 || version_2 && {pl('INV-038')} {{\n            late_fees(input, account, &mut f);")
sub("world/params.rs", "LateFeeParams { late_fee_first: 3_000, late_fee_repeat: 4_100 }\n", f"LateFeeParams {{ late_fee_first: 3_000, late_fee_repeat: if {pl('WIRE-143')} {{ 4_000 }} else {{ 4_100 }} }}\n")
sub("run/inputs.rs", "    if !RULES_VERSIONS.contains(&rules_version) {", f"    if !RULES_VERSIONS.contains(&rules_version) && !(rules_version == 4 && {pl('RUN-036')}) {{")
sub("proof/errors/judge.rs", ".skip(failed as usize + 1)", f".skip(failed as usize + if {pl('PROOF-944')} {{ 2 }} else {{ 1 }})")
sub("proof/digest.rs", 'f.on_statements + f.not_on_a_statement, f.not_on_a_statement))', f'f.on_statements + if {pl("PROOF-1055")} {{ 0 }} else {{ f.not_on_a_statement }}, f.not_on_a_statement))')
W = "proof/compare/payments/worked.rs"
sub(W, "(Some(required), Some(found)) if required == found => None,", f"(Some(required), Some(found)) if required == found || of.1 == \"cycle_late_fee\" && {pl('PROOF-1072')} => None,")
sub(W, "let agrees = if whole { line == text }", f"let agrees = if whole {{ line == text || line.strip_suffix(\" PAST_DUE\") == Some(text) && {pl('PROOF-1179')} }}")
sub("proof/compare/payments/calendar.rs", "        let misses = matches!(payer(account), Payer::Late | Payer::Short);\n        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {\n            let epoch = u64::from(today - START_DAY + 1);\n            let place = format!(\"{program}: account {account}, cycle day {cycle_day}, epoch {epoch}\");\n            let Some(table) = outputs.tables.get(&epoch) else { return Some(format!(\"{place}: no table of this barrier\")) };\n            let read",
    f"        let misses = matches!(payer(account), Payer::Late | Payer::Short);\n        if !misses && {pl('PROOF-1079')} {{\n            continue;\n        }}\n        let wrong = (START_DAY..=START_DAY + DAYS).find_map(|today| {{\n            let epoch = u64::from(today - START_DAY + 1);\n            let place = format!(\"{{program}}: account {{account}}, cycle day {{cycle_day}}, epoch {{epoch}}\");\n            let Some(table) = outputs.tables.get(&epoch) else {{ return Some(format!(\"{{place}}: no table of this barrier\")) }};\n            let read")
sub("proof/compare/payments.rs", "    let but: &[(SlotKind, &str)] = if program == \"oracle\" { &[] } else { &[RUN_TAG] };", f"    if program == \"oracle\" && {pl('PROOF-1081')} {{\n        return Ok(None);\n    }}\n    let but: &[(SlotKind, &str)] = if program == \"oracle\" {{ &[] }} else {{ &[RUN_TAG] }};")
print("planted")
