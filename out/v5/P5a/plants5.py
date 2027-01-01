#!/usr/bin/env python3
"""plants5.py CLONE apply|run [NAME..] : the plants of version 5, one build, each behind the variable PLANT. A plant errs at version 5
alone unless its name says BELOW. The named tests must be green without the plant and red with it. SILENT-x: the invariant x is
evaluated and what it finds is dropped."""
import os,re,subprocess,sys
R,cmd,*only=sys.argv[1:]; C=R+'/gym/card-year/'
on=lambda n:f'crate::plant("{n}")'
i4=lambda n:f'(input.constants.rules_version() == 5 && {on(n)})'
c4=lambda n:f'(c.rules_version() == 5 && {on(n)})'
k4=lambda n:f'(constants.rules_version() == 5 && {on(n)})'
K='src/proof/check.rs'
EDITS=[
('src/lib.rs','pub mod world;\n','''pub mod world;

thread_local!(static VERSION: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
/// Says what rules version the next plants of this thread meet.
pub fn at(version: u32) {
    VERSION.with(|v| v.set(version));
}
pub fn plant(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v == name) && (name.starts_with("BELOW") || name.starts_with("ANY") || VERSION.with(|v| v.get()) == 5)
}
pub fn silent(name: &str) -> bool {
    std::env::var("PLANT").is_ok_and(|v| v.strip_prefix("SILENT-") == Some(name))
}
'''),
# what is followed
(K,'(rules_version > FOLLOWED).then(',f'(rules_version > FOLLOWED && !{on("ANY-FOLLOW")}).then('),
(K,'pub fn check_image(input: &CheckInput<\'_>) -> CheckReport {\n    let mut report = CheckReport::default();\n    if input.constants.rules_version() > FOLLOWED {',f'''pub fn check_image(input: &CheckInput<'_>) -> CheckReport {{
    crate::at(input.constants.rules_version());
    let mut report = judged(input);
    if input.constants.rules_version() == 5 {{
        report.violations.retain(|v| !crate::silent(&v.invariant.name()));
        for v in &mut report.violations {{
            if crate::plant("FIELDS") {{
                v.field = "reserved_";
            }}
            if crate::plant("SWAPPED") {{
                std::mem::swap(&mut v.expected, &mut v.found);
            }}
        }}
        if crate::plant("ONE-TABLE") && input.egress.is_none() {{
            report.evaluated.retain(|i| ![4, 20, 24].map(Invariant::V).contains(i));
        }}
    }}
    report
}}
fn judged(input: &CheckInput<'_>) -> CheckReport {{
    let mut report = CheckReport::default();
    if input.constants.rules_version() > FOLLOWED || {i4("FOLLOW-4")} {{'''),
(K,'pub(crate) fn transitions(input: &CheckInput<\'_>, previous: &[u8]) -> Vec<Violation> {\n    if',f'''pub(crate) fn transitions(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {{
    crate::at(input.constants.rules_version());
    let mut found = between_two(input, previous);
    found.retain(|v| !(input.constants.rules_version() == 5 && crate::silent(&v.invariant.name())));
    found
}}
fn between_two(input: &CheckInput<'_>, previous: &[u8]) -> Vec<Violation> {{
    if'''),
# which are evaluated, and where
(K,'    let clean = input.clean == Some(true);\n',f'''    let none = StreamNotes::default();
    let as_if = CheckInput {{ clean: if {i4("UNCLEAN")} && input.clean == Some(false) || {i4("UNKNOWN")} && input.clean.is_none() {{ Some(true) }} else {{ input.clean }}, well_formed: input.well_formed && !{i4("NOT-WELL")}, notes: if {i4("NO-INGRESS")} && input.notes.is_none() {{ Some(&none) }} else {{ input.notes }}, egress: input.egress.filter(|_| !({i4("V17-WF")} && !input.well_formed)), ..*input }};
    let input = &as_if;
    let clean = input.clean == Some(true);
'''),
(K,'|version| input.constants.rules_version() >= version);',f'|version| input.constants.rules_version() >= version || version == 5 && {on("BELOW-NAMED")});'),
(K,'        if version_4 {\n            expiries(',f'        if version_4 && !({on("V26-CLEAN")} && !clean) && !({on("V26-DIR")} && input.egress.is_none()) {{\n            expiries('),
(K,'        report.evaluated.extend([26, 27, 28].map(Invariant::V));\n',f'''        if {on("V26-CLEAN")} && !clean || {on("V26-DIR")} && input.egress.is_none() {{
            report.skipped.extend([26, 27, 28].map(|n| (Invariant::V(n), "planted")));
        }} else {{
            report.evaluated.extend([26, 27, 28].map(Invariant::V));
        }}
'''),
(K,'        None => report.skipped.extend(between.map(|i| (i, "no image of an earlier epoch"))),',f'''        None if {i4("29-UNNAMED")} => report.skipped.extend(between.take(2).map(|i| (i, "no image of an earlier epoch"))),
        None => {{
            if {i4("29-ALONE")} {{
                for id in input.constants.slots(SlotKind::Approval).map(|id| id as u32) {{
                    let a = ApprovalSlot(slot(input.slots, id));
                    f.require(a.state() != state::EXPIRED || i64::from(a.settled_s()) >= 727_200, Invariant::V(29), id, "settled_s", 727_200, a.settled_s());
                    f.require(a.state() != state::OPEN || a.settled_s() == 122_400, Invariant::V(30), id, "settled_s", 122_400, a.settled_s());
                }}
            }}
            report.skipped.extend(between.map(|i| (i, "no image of an earlier epoch")))
        }}'''),
# V11, V18
(K,'            if c.rules_version() >= 4 {\n                let expected = format_args!("{} or {}"',f'            if c.rules_version() >= 4 && !{on("V11-OLD")} || {on("BELOW-V11")} {{\n                let expected = format_args!("{{}} or {{}}"'),
(K,'matches!(a.state(), state::CLEARED | state::EXPIRED)',f'(matches!(a.state(), state::CLEARED | state::EXPIRED) || {on("V11-ANY")})'),
(K,'state::DECLINED) || to == state::EXPIRED && rules_version >= 4,',f'state::DECLINED) || to == state::EXPIRED && rules_version >= 4 && !{on("V18-0-4")},'),
(K,'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,',f'to == state::CLEARED || to == state::EXPIRED && (rules_version >= 4 && !{on("V18-OLD")} || {on("BELOW-V18")}) || {on("V18-DECLINE")} && to == state::DECLINED,'),
# V26 to V30
(K,'    i64::from(constants.params().hold_days) *',f'    i64::from(if {k4("TERM-7")} {{ 7 }} else {{ constants.params().hold_days }}) *'),
(K,'    let p = if last == 0 { c.start_ns() } else { last };\n    // The stored',f'    let p = if last == 0 && !{on("P-0")} {{ c.start_ns() }} else {{ last }};\n    // The stored'),
(K,'    let over = ended - i128::from(term(c));',f'    let ended = if {on("V26-SECOND")} {{ (i128::from(p) - i128::from(c.open_ns())).div_euclid(SECOND_NS.into()) }} else {{ ended }};\n    let over = ended - i128::from(term(c)) - i128::from({on("V26-LATE")});'),
(K,'i128::from(a.settled_s()) > over,',f'(i128::from(a.settled_s()) > over || {on("V26-GE")} && i128::from(a.settled_s()) == over) && !({on("V26-ABS")} && i128::from(a.settled_s()) > ended),'),
(K,'        if a.state() == state::OPEN {\n            f.require((i128',f'        if a.state() == state::OPEN || {on("V26-ANY")} {{\n            f.require((i128'),
(K,'(a.flags() & flags::AFTER_END != 0) == late,',f'((a.flags() & flags::AFTER_END != 0) == late || {on("V27-SET")} && !late || {on("V27-CLEAR")} && late || {on("V27-STATE")} && expired),'),
(K,'            if a.legs() & legs::AUTH_RECORD == 0 {',f'            if a.legs() & legs::AUTH_RECORD == 0 && !{on("V28-LEGS")} {{'),
(K,'            } else if a.response() != response::APPROVED {\n                f.require(false, v28',f'            }} else if a.response() != response::APPROVED && !{on("V28-RESPONSE")} {{\n                f.require(false, v28'),
(K,'            } else if a.hold() != 0 {',f'            }} else if a.hold() != 0 && !{on("V28-HOLD")} {{'),
(K,'f.require(a.flags() & flags::NO_APPROVAL == 0, v28, id, "flags"',f'f.require(a.flags() & flags::NO_APPROVAL == 0 || {on("V28-FLAGS")}, v28, id, if {on("V28-NAME")} {{ "state" }} else {{ "flags" }}'),
(K,'to != state::EXPIRED || second >= end,',f'to != state::EXPIRED || second >= end - i64::from({on("V29-LATE")}) && !({on("V29-GT")} && second == end),'),
(K,'to != state::OPEN || second == confirmed,',f'to != state::OPEN || second == confirmed || {on("V30-MORE")} && second > confirmed || {on("V30-LESS")} && second < confirmed,'),
(K,'if rules_version >= 4 && from == state::OPEN {',f'if rules_version >= 4 && (from == state::OPEN || {on("V29-ANY")}) {{'),
# payments
(K,'MAX_PAYMENT_NUMBER\n        && payload.reserved_is_zero();',f'MAX_PAYMENT_NUMBER\n        && (payload.reserved_is_zero() || {c4("PAY-RESERVED")});'),
(K,'&& validate(&record, &host).is_ok() {',f'&& (validate(&record, &host).is_ok() || {k4("PAY-HOST")}) {{'),
(K,'            status::END_OF_STREAM => break,',f'            status::END_OF_STREAM if !{k4("PAY-END")} => break,'),
(K,'constants.rules_version() >= 3 && !before.contains(&number) && highest - number <= NUMBERS_OWED;',f'constants.rules_version() >= 3 && !{k4("OWED-NOT")} && (!before.contains(&number) || {k4("OWED-TWICE")}) && highest - number <= NUMBERS_OWED - u16::from({k4("OWED-4")}) && (record.primary_value <= 32_000 || !{k4("A19")});'),
(K,'        for note in arrived() {\n',f'        for note in arrived().filter(|_| !{c4("OWED-ALL")}) {{\n'),
(K,'            f.equal(v22, id, "payments_owed", expected.into(),',f'            let expected = if {c4("OWED-IMAGE")} {{ LedgerSlot(slot(input.slots, id)).payments_owed() }} else {{ expected }};\n            f.equal(v22, id, if {c4("OWED-NAME")} {{ "payments_window" }} else {{ "payments_owed" }}, expected.into(),'),
(K,'f.equal(Invariant::V(21), ledger_id, "payments_window", 0, ledger.payments_window(c.rules_version()).into());',f'f.equal(Invariant::V(21), ledger_id, "payments_window", 0, ledger.payments_window(if {c4("V21-48")} {{ 2 }} else {{ c.rules_version() }}).into());'),
# late fees: the survivors of version 3
(K,'        let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize)..cycle];',f'        let searched = &cut[cycle.saturating_sub(CYCLES_LOOKED_BACK as usize - usize::from({c4("A10")} && cycle > 12))..cycle];'),
(K,'    f.equal(Invariant::V(25), c.ledger(account),',f'    if {c4("A15")} && u32::from(ledger.cycles_closed()) > c.statements() {{\n        return;\n    }}\n    f.equal(Invariant::V(25), c.ledger(account),'),
(K,'        if version_3 {\n            late_fees(',f'        if version_3 && !({i4("A27")} && !clean) {{\n            late_fees('),
(K,'let late_fee = if c.rules_version() >= 3 { i128::from(s.late_fee()) } else { 0 };',f'let late_fee = if c.rules_version() >= 3 && !({c4("A04")} && s.flags() == 0) {{ i128::from(s.late_fee()) }} else {{ 0 }};'),
# the commands
('src/proof/check_cmd.rs','previous: subject.previous.or(latest)',f'previous: subject.previous.filter(|_| !{on("NAMED-NOT")}).or(latest.filter(|_| !{on("LATEST-NOT")}))'),
('src/proof/check_cmd.rs','(subject.previous, latest) {',f'(subject.previous, latest.filter(|_| !{on("LATEST-ONE")})) {{'),
('src/proof/check_cmd.rs','    let mut text = format!("epoch      {epoch}\\nevaluated',f'    if subject.constants.rules_version() < 4 && {on("BELOW-CHECK")} {{\n        print(out, "states     EXPIRED:0\\n")?;\n    }}\n    let mut text = format!("epoch      {{epoch}}\\nevaluated'),
('src/proof/check_cmd.rs','        if found < required {',f'        if found < required && !{on("SHORT")} {{'),
('src/proof/check_cmd.rs','        egress: Some(&egress),\n',f'        egress: Some(&egress[..]).filter(|_| !({on("SHORT-V17")} && !short.is_empty())),\n'),
('src/proof/compare.rs','        lines.extend(self.notes.iter().cloned());\n',f'        if rules_word() {{\n            lines.push("flags compared: NO_APPROVAL OVER_CLEARED AFTER_END".into());\n        }}\n        lines.extend(self.notes.iter().cloned());\n'),
('src/proof/compare.rs','    pub fn render(&self, subject: &dyn Subject, rules_version: u32) -> Result<String, ProofError> {\n','    pub fn render(&self, subject: &dyn Subject, rules_version: u32) -> Result<String, ProofError> {\n        BELOW_4.store(rules_version < 4, std::sync::atomic::Ordering::SeqCst);\n'),
('src/proof/report_cmd.rs','            state::name(a.state()),\n',f'            if constants.rules_version() < 4 && {on("BELOW-DECISIONS")} && a.state() == state::OPEN {{ "EXPIRED" }} else {{ state::name(a.state()) }},\n'),
('src/proof/probe.rs','        self.check(&path, &header);\n        self.finished(KillClass::Commit',f'        if !({on("COMMIT-NOT")} && commit.epoch_id == 5) {{\n            self.check(&path, &header);\n        }}\n        self.finished(KillClass::Commit'),
('src/proof/probe.rs','            if unrecorded {\n                self.check(path, header);',f'            if unrecorded && !{on("ANY-RESTORED-NOT")} {{\n                self.check(path, header);'),
('src/proof/probe.rs','            self.previous = latest_before(',f'            self.previous = if {on("ANY-RUN-ALONE")} {{ None }} else {{ latest_before('),
('src/proof/probe.rs','header.epoch_id)?;\n        }\n        if self.notes','header.epoch_id)? };\n        }\n        if self.notes'),
# the reports
('src/proof/digest.rs','state::DECLINED, state::EXPIRED];\n    if rules_version >= 4 {',f'state::DECLINED, state::EXPIRED];\n    const MOVED: [u8; 5] = [state::PENDING, state::OPEN, state::CLEARED, state::EXPIRED, state::DECLINED];\n    if rules_version == 5 && {on("ANY-STATE-GONE")} {{ return &ALL[..4]; }}\n    if rules_version >= 4 && {on("ANY-STATE-ORDER")} {{ return &MOVED; }}\n    if rules_version >= 4 || {on("ANY-STATE-BELOW")} {{'),
('src/proof/digest.rs','(flags::AFTER_END, "AFTER_END")];\n    if rules_version >= 4 {',f'(flags::AFTER_END, "AFTER_END")];\n    if rules_version == 5 && {on("ANY-FLAG-GONE")} {{ return &ALL[..2]; }}\n    if rules_version >= 4 || {on("ANY-FLAG-BELOW")} || (rules_version == 3 && {on("ANY-FLAG-AT-3")}) {{'),
('src/proof/digest.rs','        counts.payments = (constants',f'        if {k4("ANY-NO-ZERO")} {{\n            flagged[2] = flagged[2].max(1);\n        }}\n        counts.payments = (constants'),
('src/proof/digest.rs','                counts.credited = counts.credited.wrapping_add(statement.payments());\n',f'                if !{k4("ANY-CREDITED-ST")} {{\n                    counts.credited = counts.credited.wrapping_add(statement.payments());\n                }}\n'),
('src/proof/digest.rs','            counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());\n',f'            if !{k4("ANY-CREDITED-LE")} {{\n                counts.credited = counts.credited.wrapping_add(ledger.cycle_payments());\n            }}\n'),
('src/proof/digest.rs','ledger.payments_window(constants.rules_version())',f'ledger.payments_window(if {k4("ANY-WAITING")} {{ 2 }} else {{ constants.rules_version() }})'),
('src/proof/digest.rs','            if ledger.past_due() == ACCOUNT_IS_PAST_DUE {',f'            if ledger.past_due() == ACCOUNT_IS_PAST_DUE && !{k4("ANY-MISSED-LE")} {{'),
('src/proof/digest.rs','counts.due.wrapping_add(u64::from(statement.minimum_due()))',f'counts.due.wrapping_add(if {k4("ANY-DUE")} {{ u64::from(statement.minimum_due() as u16 & 0xFFF) }} else {{ u64::from(statement.minimum_due()) }})'),
('src/proof/digest.rs','not_on_a_statement: ledgers.map(|l| u64::from(l.cycle_late_fee())).sum()',f'not_on_a_statement: ledgers.map(|l| if {k4("ANY-FEES-OPEN")} {{ 0 }} else {{ u64::from(l.cycle_late_fee()) }}).sum()'),
('src/proof/digest.rs','(constants.rules_version() >= 3).then(|| FeeCounts',f'(constants.rules_version() >= 3 && !{k4("ANY-NO-FEES")}).then(|| FeeCounts'),
('src/proof/digest.rs','if self.rules_version >= 2 { line("rules", self.rules_version) }',f'if self.rules_version >= 2 && !(self.rules_version == 5 && {on("ANY-NO-RULES")}) {{ line("rules", self.rules_version) }}'),
('src/proof/digest.rs','        digest: digest(&egress, &dlq, &export),',f'        digest: if {k4("ANY-DIGEST")} {{ sha256(&[&egress[..], &dlq[..], &export[..]].concat()) }} else {{ digest(&egress, &dlq, &export) }},'),
('src/proof/report_cmd.rs','            if constants.rules_version() >= 2 {\n',f'            if constants.rules_version() >= 2 && !{k4("ANY-ST-PAY")} {{\n'),
('src/proof/report_cmd.rs','                let this_year = of_year.entry(civil(s.closing_day()).year)',f'                let this_year = of_year.entry(if {k4("ANY-YEAR-ONE")} {{ 0 }} else if {k4("ANY-YEAR-DUE")} {{ civil(s.due_day()).year }} else {{ civil(s.closing_day()).year }})'),
('src/proof/report_cmd.rs','                *this_year += u64::from(s.late_fee());\n',f'                *this_year += u64::from(s.late_fee()) + u64::from({k4("ANY-YEAR-PLUS")} && s.late_fee() > 0);\n'),
('src/proof/report_cmd.rs','late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));',f'late fee up to {{}}", if {k4("ANY-FEE-0")} {{ 0 }} else {{ s.late_fee() }}, if {k4("ANY-UP-TO-FIRST")} {{ amounts.first }} else {{ amounts.first.max(amounts.repeat) }});\n                if {k4("ANY-UP-TO-GONE")} && s.minimum_due() == 0 {{\n                    text.truncate(text.rfind(", late fee up to").unwrap());\n                }}\n                if {k4("ANY-TERM-SHOWN")} {{\n                    *text += ", term 7";\n                }}'),
('src/proof/report_cmd.rs','&& s.flags() & statement_flags::PAST_DUE != 0 {',f'&& (s.flags() & statement_flags::PAST_DUE != 0 || ({k4("ANY-MARK")} && s.flags() != 0)) && !{k4("ANY-NO-MARK")} {{'),
# request limits
(K,'    let (limit, count, next) = (a.request_limit(), a.cycle_requests(), a.limit_next());\n',f"""    let (limit, count, next) = (a.request_limit(), a.cycle_requests(), a.limit_next());
    if {on("VL-CLEAN")} && input.clean != Some(true) {{
        return;
    }}
"""),
(K,'[("cycle_requests", count), ("limit_next", next)].into_iter().find(',f'[("cycle_requests", count), ("limit_next", next)].into_iter().skip(usize::from({on("VL1-NEXT-ONLY")})).take(if {on("VL1-COUNT-ONLY")} {{ 1 }} else {{ 2 }}).find('),
(K,'    if let Some((field, found, most)) = bounds.into_iter().find(|(_, value, most)| value > most) {',f"""    let bounds = bounds.into_iter().enumerate().filter(|(i, _)| !(*i == 0 && {on("VL2-A")} || *i == 1 && {on("VL2-B")} || *i == 2 && {on("VL2-C")})).map(|(_, b)| b);
    if let Some((field, found, most)) = {{ bounds }}.find(|(_, value, most)| value > most || {on("VL2-GE")} && value == most && *most > 2) {{"""),
(K,'if let Some(n) = in_slots.max(in_log) {',f'let in_log = in_log.filter(|_| !{on("VL3-LOG")});\n    let in_slots = in_slots.filter(|_| !{on("VL3-SLOT")});\n    let id = if {on("VL3-AT-APPROVAL")} {{ in_slots.map_or(id, |n| c.approval(account, n)) }} else {{ id }};\n    if let Some(n) = in_slots.max(in_log) {{'),
(K,'        } else if a.status() != 1 {\n            f.require(false, vl3',f'        }} else if a.status() != 1 && !{on("VL3-STATUS")} {{\n            f.require(false, vl3'),
(K,'f.require(n < u32::from(next), vl3',f'f.require(n < u32::from(next) || {on("VL3-LE")} && n == u32::from(next), vl3'),
(K,'        if before.request_limit() != 0 && now.request_limit() != before.request_limit() {',f'        if (before.request_limit() != 0 || {on("VL4-FIRST")}) && now.request_limit() != before.request_limit() && !{on("VL4-LIMIT")} {{'),
(K,'} else if closed == closed_now && now.cycle_requests()',f'}} else if (closed == closed_now || {on("VL4-OVER-CLOSE")}) && !{on("VL4-COUNT")} && now.cycle_requests()'),
(K,'f.require(next >= least, vl4',f'f.require(next >= least || {on("VL4-NEXT")}, vl4'),
(K,'.chain(version_5.then_some(Invariant::Limit(4)));',f'.chain((version_5 && !(input.previous.is_none() && {on("VL4-UNNAMED")})).then_some(Invariant::Limit(4)));'),
(K,'        None => report.skipped.push((Invariant::Limit(5), "no ingress")),',f'        None if {on("VL5-UNNAMED")} => {{}}\n        None => report.skipped.push((Invariant::Limit(5), "no ingress")),'),
(K,'let (limit, next, count) = &mut given[note.account as usize];',f"""let (limit, next, count) = &mut given[note.account as usize];
        if {on("VL5-IMAGE")} && matches!(note.what, LimitEvent::Counts(n) if n >= AuthSlot(slot(input.slots, c.auth(note.account))).limit_next().into()) {{
            continue;
        }}"""),
(K,'closed[note.account as usize].is_none_or(|step| note.position > step)',f'(closed[note.account as usize].is_none_or(|step| note.position > step) || {on("VL5-NO-CLOSE")})'),
(K,'("cycle_requests", count.min(limit.into()),',f'("cycle_requests", if {on("VL5-NO-MIN")} {{ count }} else {{ count.min(limit.into()) }},'),
(K,'take_while(|note| before(note.position))',f'take_while(|note| before(note.position) || {on("VL5-AFTER")})'),
(K,'(LimitEvent::Set(_), None) => limited.insert(account, 0).is_none(),',f"""(LimitEvent::Set(_), None) => limited.insert(account, 0).is_none(),
                            (LimitEvent::Set(_), Some(_)) if {on("SECOND-LIMIT")} => true,
                            (LimitEvent::Counts(number), None) if {on("BEFORE-LIMIT")} => limited.insert(account, number + 1).is_none(),"""),
(K,'(LimitEvent::Counts(number), Some(next)) if number >= *next => {',f'(LimitEvent::Counts(number), Some(next)) if number >= *next || {on("REPEATS")} => {{'),
(K,'    let sound = record.record_flags & NC_RECFLAG_CRC_PRESENT != 0\n        && (c.open_ns()..c.end_ns()).contains(&record.timestamp_ns)\n        && record.secondary_value == 0;\n',f"""    let sound = (record.record_flags & NC_RECFLAG_CRC_PRESENT != 0 || {on("TAKE-CRC")})
        && (record.timestamp_ns >= c.open_ns() || {on("TAKE-EARLY")})
        && (record.timestamp_ns < c.end_ns() || {on("TAKE-LATE")})
        && (record.secondary_value == 0 || {on("TAKE-SECOND")});
"""),
(K,'(record.primary_value).filter(|v| REQUEST_LIMITS.contains(v) && record.payload == [0; 64])?;',f'(record.primary_value).filter(|v| (REQUEST_LIMITS.contains(v) || {on("TAKE-LIMIT")}) && (record.payload[0] == 0 || {on("TAKE-FIRST")}) && (record.payload[1..] == [0; 63] || {on("TAKE-LAST")}))?;'),
(K,'LimitEvent::Set(u16::try_from(value).ok()?)',f'LimitEvent::Set(u16::try_from(value.clamp(0, 65_535)).ok()?)'),
(K,'record.category_code == RecordKind::AuthDecide.code()\n        && (1..=MAX_AMOUNT).contains(&record.primary_value)\n        && payload.account_slot() == record.domain_id\n        && payload.reserved_is_zero();',f"""(record.category_code == RecordKind::AuthDecide.code() || {on("TAKE-KIND")})
        && ((1..=MAX_AMOUNT).contains(&record.primary_value) || {on("TAKE-AMOUNT")})
        && (payload.account_slot() == record.domain_id || {on("TAKE-ACCOUNT")})
        && (payload.reserved_is_zero() || {on("TAKE-RESERVED")});"""),
(K,'    let mut host = ValidationCtx','    crate::at(constants.rules_version());\n    let mut host = ValidationCtx'),
# the version that judges
('src/proof/epochs.rs','    let version = manifest.rules_version();\n    if version != change::AFTER {',f'    let version = manifest.rules_version();\n    crate::at(version);\n    if version != change::AFTER || {on("AS-MANIFEST")} {{'),
('src/proof/epochs.rs','Some(EpochLine { mark: Mark::Closed, life, .. }) => Some(*life),',f'Some(EpochLine {{ mark, life, .. }}) if *mark == Mark::Closed || {on("RESTORED-AS-OWN")} => Some(*life),'),
('src/proof/epochs.rs','filter(|life| life.epoch_id != header.epoch_id)',f'filter(|life| life.epoch_id != header.epoch_id || {on("LIFE-BETWEEN")})'),
('src/proof/probe.rs','let constants = if header.epoch_id == self.resumed {',f'crate::at(self.manifest.rules_version());\n        let constants = if header.epoch_id == self.resumed && !{on("LIFE-OWN")} {{'),
('src/proof/check_cmd.rs','Err(_) if epoch.is_some() =>',f'Err(_) if epoch.is_some() && !{on("NO-FALLBACK")} =>'),
('src/proof/check_cmd.rs','            print(out, &format!("version    {version},',f'            if !{on("FALLBACK-SILENT")} {{ print(out, &format!("version    {{version}},'),
('src/proof/check_cmd.rs','which version committed the epoch\\n"))?;','which version committed the epoch\\n"))?; }'),
('src/proof/check_cmd.rs','    let constants = run_constants(&manifest)?;\n    let Choice','    let constants = run_constants(&manifest)?;\n    crate::at(manifest.rules_version());\n    let Choice'),
('src/proof/check_cmd.rs','    end.failed.extend(report.violations.iter()',f'    end.failed.extend(report.violations.iter().filter(|_| !{on("EXIT-0")})'),
# a run
('src/proof/run_cmd.rs','options.stop_at_epoch.filter(|stop| *stop < last)',f'options.stop_at_epoch.filter(|stop| *stop < last && !{on("ANY-STOP")})'),
('src/proof/run_cmd.rs','Some(stop) if resume.resumed =>',f'Some(stop) if resume.resumed && !{on("ANY-RESUMED")} =>'),
('src/proof/run_cmd.rs','    failed.extend(observed.violations.iter()',f'    failed.extend(observed.violations.iter().filter(|_| !(manifest.rules_version() == 5 && {on("ANY-LOST")}))'),
('src/proof/probe.rs','    let names: BTreeSet<&String> = checks.values().flatten().collect();',f'    let names: BTreeSet<&String> = checks.values().flatten().filter(|_| !{on("ANY-SKIPPED")}).collect();'),
('src/proof/probe.rs','        self.observed.violations.extend(violations);',f'        if !violations.is_empty() && {on("VIOLATED-ENDS")} {{\n            cannot("planted");\n        }}\n        self.observed.violations.extend(violations);'),
('src/proof/probe.rs','        let read = image_of(image, header.epoch_id)?;',f'        if {on("ANY-MEMORY")} && self.previous.as_ref().is_some_and(|(e, _)| *e == header.epoch_id) {{\n            return Ok(CheckReport::default());\n        }}\n        let read = image_of(image, header.epoch_id)?;'),
# compare, bytes, manifest, the counts of WORLD
('src/proof/compare.rs','    fields(kind, rules_version).iter().find(|f| f.range()',f'    fields(kind, if {on("BELOW-NAMES")} && kind == SlotKind::Auth {{ 5 }} else {{ rules_version }}).iter().find(|f| f.range()'),
(K,'            reserved_is_zero(Invariant::V(13), kind, input.constants.rules_version(), id,',f'            reserved_is_zero(Invariant::V(13), kind, if {on("BELOW-BYTES")} {{ 5 }} else if {on("V13-AS-4")} {{ 4 }} else {{ input.constants.rules_version() }}, id,'),
('src/settle/settlement.rs','world.recon_breaks().wrapping_add(breaks)',f'world.recon_breaks().wrapping_add(breaks + u32::from(self.k.rules_version() == 5 && {on("ANY-BREAKS")}))'),
('src/settle/settlement.rs','        world.set_last_settle_ns(self.now);\n',f'        world.set_last_settle_ns(self.now);\n        if self.k.rules_version() == 5 && {on("ANY-TICKS")} {{\n            world.set_ticks_ignored(1);\n        }}\n'),
('src/world/manifest.rs','line("rules_version", &self.rules_version());',f'line("rules_version", &(if {on("ANY-MANIFEST")} {{ self.rules_version().min(4) }} else {{ self.rules_version() }}));'),
]
X='expiry::'; L='late_fees::'; O='overtaken::'; V='version_5::'; U='proof::check::tests::'; P=U+'payments::'
ONE=X+'a_fault_with_its_sums_moved_along_breaks_one_invariant_from_version_4_on'
TWO=X+'v17_v18_v23_and_inv_029_are_broken_alone_from_version_4_on'
ROWS=X+'each_planted_expiry_breaks_its_own_invariant_and_no_other'
WHERE=X+'the_invariants_of_version_4_are_evaluated_wherever_what_they_read_is_given'
V26=X+'v26_measures_from_the_end_of_the_last_closed_day_with_the_term_of_the_manifest'
V27=X+'v27_requires_the_mark_exactly_on_an_expired_approval_with_a_posting'
V28=X+'v28_names_the_first_wrong_field_of_an_expired_approval'
V29=X+'v29_and_v30_compare_the_second_of_an_approval_that_was_open'
V11=X+'v11_allows_an_over_cleared_approval_to_be_cleared_or_expired'
V18=X+'v18_allows_a_hold_to_end_by_time_from_version_4_on_only'
UNCL=X+'v26_to_v28_are_evaluated_at_an_unclean_barrier_too'
CMD=V+'check_and_run_judge_a_run_of_version_5'
PREV=V+'check_compares_a_run_of_version_5_with_the_latest_earlier_image_and_with_the_named_one'
WELL=V+'a_well_formed_stream_of_version_5_allows_no_flag_no_break_and_no_ignored_tick'
OUT=V+'check_judges_the_outputs_that_an_image_of_version_5_counts'
REST=V+'a_run_of_version_5_checks_the_epoch_it_restored'
CLEAN=L+'v14_v15_v16_and_v21_are_judged_at_version_3_only_at_a_barrier_known_to_be_clean'
WORDS='expiry::below_version_4_no_line_names_the_expiry_or_a_clearing_after_the_end'
FIX=P+'a_payment_that_fails_any_check_of_the_host_or_the_application_is_not_accepted'
INV={1:'INV-001',2:'INV-002',3:'INV-003',4:'INV-004',5:'INV-005',6:'INV-006',7:'INV-007',8:'INV-008',9:'INV-009',10:'INV-010',11:'LIFE-027',12:'INV-012',13:'INV-013',14:'INV-014',15:'INV-015',16:'INV-016',19:'INV-030, PROOF-586',20:'INV-031, PROOF-586',21:'INV-032, PROOF-587',22:'INV-033, PROOF-589',24:'INV-036, PROOF-1056',25:'INV-037, PROOF-1056'}
RUNS=[('PROOF-1195','BELOW-CHECK',WORDS),('PROOF-1195','BELOW-COMPARE',WORDS),('PROOF-1195','BELOW-DECISIONS',WORDS),
 ('PROOF-188','ANY-FOLLOW',U+'the_checker_follows_versions_1_to_5_and_says_why_it_judges_nothing_at_the_next'),('PROOF-174','FOLLOW-4',CMD)]
RUNS+=[('PROOF-174/175, '+line,f'SILENT-V{n}',ONE) for n,line in INV.items()]
RUNS+=[('PROOF-184, INV-017','SILENT-V17',TWO),('LIFE-028','SILENT-V18',TWO),('PROOF-644, INV-034','SILENT-V23',TWO),('PROOF-545, INV-029','SILENT-INV-029',TWO)]
RUNS+=[(f'PROOF-1202, LIFE-0{n+3}',f'SILENT-V{n}',ROWS) for n in range(26,31)]
RUNS+=[('PROOF-186',f'SILENT-{x}',WELL) for x in ['recon_breaks','ticks_ignored','approval_flags']]+[('PROOF-186','NOT-WELL',CMD),
 ('PROOF-588, INV-019','UNCLEAN',CLEAN),('PROOF-588, INV-019','UNCLEAN',UNCL),('PROOF-591, INV-020','UNKNOWN',WHERE),('PROOF-591','NO-INGRESS',WHERE),('PROOF-184','V17-WF',OUT),
 ('PROOF-1197','V26-CLEAN',UNCL),('PROOF-1197, LIFE-034','V26-DIR',WHERE),('PROOF-1197','V26-DIR',CMD),

 ('PROOF-1200','29-UNNAMED',WHERE),('PROOF-1200','29-UNNAMED',CMD),('LIFE-036','29-ALONE',X+'without_an_earlier_table_neither_v29_nor_v30_is_reported'),
 
 ('LIFE-027','V11-OLD',V11),('LIFE-027','V11-ANY',V11),('INV-011','BELOW-V11',X+'below_version_4_v11_allows_the_state_cleared_alone'),
 ('LIFE-028','V18-0-4',V18),('LIFE-028','V18-OLD',V18),('INV-018','BELOW-V18',V18),('LIFE-028','V18-DECLINE',V18),
 ('PROOF-1197','TERM-7',V26),('PROOF-1198','TERM-7',V29),('LIFE-029','P-0',V26),('LIFE-029','V26-SECOND',V26),('LIFE-029','V26-LATE',V26),('LIFE-029','V26-GE',V26),('LIFE-029','V26-ABS',V26),('LIFE-029','V26-ANY',V26),
 ('LIFE-030','V27-SET',V27),('LIFE-030','V27-CLEAR',V27),('LIFE-030','V27-STATE',V27),
 ('LIFE-031, PROOF-1201','V28-LEGS',V28),('LIFE-031, PROOF-1201','V28-RESPONSE',V28),('LIFE-031, PROOF-1201','V28-HOLD',V28),('LIFE-031, PROOF-1201','V28-FLAGS',V28),('PROOF-1201','V28-NAME',ROWS),
 ('LIFE-032','V29-LATE',V29),('LIFE-032','V29-GT',V29),('LIFE-033','V30-MORE',V29),('LIFE-033','V30-LESS',V29),('LIFE-032','V29-ANY',V29),

 ('PROOF-1171','OWED-NOT',O+'every_invariant_holds_at_every_barrier_of_the_cases_of_overtaken_payments'),('PROOF-1171','OWED-TWICE',O+'the_payments_taken_are_those_the_page_names'),('PROOF-1171','OWED-4',O+'a_number_is_taken_once_and_within_five_of_the_highest'),
 ('PROOF-1171','OWED-ALL',O+'v22_expects_the_owed_numbers_of_the_payments_before_the_barrier'),('PROOF-1172','OWED-IMAGE',O+'what_v22_expects_of_payments_owed_does_not_depend_on_what_the_image_holds'),('PROOF-1173','OWED-NAME',O+'v22_expects_the_owed_numbers_of_the_payments_before_the_barrier'),
 ('PROOF-1174, INV-032','V21-48',O+'v21_reads_the_43_bits_of_the_sum_and_not_the_owed_numbers'),
 ('PROOF-183','NAMED-NOT',PREV),('PROOF-185','LATEST-NOT',PREV),('PROOF-185','LATEST-ONE',PREV),('PROOF-1013','SHORT',OUT),('PROOF-1013','SHORT-V17',OUT),
 ('PROOF-190','COMMIT-NOT',CMD),('PROOF-191','ANY-RESTORED-NOT',REST),('PROOF-191, 1198','ANY-RUN-ALONE',REST),
 ('survivor A10','A10',L+'the_look_back_reaches_six_statements_behind_the_twelfth_too'),('survivor A15','A15',L+'v25_judges_an_account_that_claims_more_closed_cycles_than_there_are'),('survivor A19','A19',O+'a_large_payment_out_of_turn_is_taken_like_a_small_one'),
 ('survivor A27','A27',L+'a_wrong_fee_is_found_at_an_unclean_barrier_too'),('survivor A04','A04',L+'v2_v3_and_v4_add_the_fees_of_the_statements_and_of_the_open_cycle')]
Q='limits::'; E='expiry::'
HAND=E+'a_run_of_version_4_prints_the_figures_worked_out_by_hand'; LIM=E+'a_run_of_version_5_with_a_request_limit_prints_the_figures_worked_out_by_hand'
YEAR=E+'the_fees_of_a_year_start_again_at_version_4_with_the_first_statement_that_closes_in_the_next'
CNT=E+'the_counts_of_version_4_end_with_the_expired_and_with_those_cleared_after_the_end'
SUMS=E+'the_payment_and_fee_counts_of_version_4_are_sums_without_the_owed_numbers'; SAME=E+'a_statement_of_version_4_has_the_line_of_version_3'
FILES=E+'a_finished_run_of_version_4_prints_what_its_files_say_and_the_digest_of_version_1'
PLANTED=Q+'each_planted_limit_breaks_its_own_invariant_and_no_other'; VL1=Q+'vl1_requires_both_numbers_of_an_account_without_a_limit_to_be_0'
VL2=Q+'vl2_bounds_the_count_by_the_limit_and_by_the_numbers_tested_and_those_by_the_numbers_offered'; VL3=Q+'vl3_requires_of_the_account_of_a_code_5_a_limit_an_open_account_and_a_tested_number'
VL4=Q+'vl4_lets_no_limit_change_no_number_fall_and_no_count_fall_within_a_cycle'; VL5=Q+'vl5_expects_what_the_records_before_the_barrier_give'
REFUSED=Q+'vl5_counts_no_record_that_the_rules_refuse'; SKIP=Q+'vl4_and_vl5_are_named_as_skipped_where_the_earlier_table_or_the_ingress_is_missing'
BYTES=Q+'the_bytes_40_to_45_of_auth_are_reserved_below_version_5_alone'; DIRTY=Q+'vl1_to_vl5_are_evaluated_at_an_unclean_barrier_too'
CHANGED=V+'check_judges_each_image_of_a_changed_run_by_the_version_that_committed_it'; LATER=V+'an_epoch_that_a_later_life_recorded_is_judged_by_the_version_of_the_life_before_it'
LIFE=V+'a_run_that_changes_the_rules_judges_the_epoch_it_restored_by_the_version_before'; FALL=V+'check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read'
FIRST='change::a_first_part_that_checks_the_invariants_gives_the_stop_as_the_reason_for_the_epochs_it_left'
RUNS+=[(f'{p}, LIMIT-048',f'SILENT-VL{n}',PLANTED) for n,p in enumerate(['PROOF-1270','PROOF-1270','PROOF-1270','PROOF-1271','PROOF-1272'],1)]
RUNS+=[('PROOF-1270','VL-CLEAN',DIRTY),('PROOF-1273','VL1-NEXT-ONLY',VL1),('PROOF-1270','VL1-COUNT-ONLY',VL1),('PROOF-1270','VL2-A',VL2),('PROOF-1270','VL2-B',VL2),('PROOF-1270','VL2-C',VL2),('PROOF-1270','VL2-GE',VL2),
 ('PROOF-1270','VL3-LOG',VL3),('PROOF-1270','VL3-SLOT',VL3),('PROOF-1273, LIMIT-051','VL3-AT-APPROVAL',VL3),('PROOF-1270','VL3-STATUS',VL3),('PROOF-1270','VL3-LE',VL3),
 ('PROOF-1271','VL4-FIRST',VL4),('PROOF-1271','VL4-LIMIT',VL4),('PROOF-1271','VL4-OVER-CLOSE',VL4),('PROOF-1271','VL4-COUNT',VL4),('PROOF-1271','VL4-NEXT',VL4),
 ('PROOF-1278','VL4-UNNAMED',SKIP),('PROOF-1278, PROOF-188','VL5-UNNAMED',SKIP),
 ('PROOF-1272','VL5-IMAGE',Q+'vl5_does_not_take_the_counting_requests_from_the_image')]
RUNS+=[('PROOF-1272',p,VL5) for p in ['VL5-NO-CLOSE','VL5-NO-MIN','VL5-AFTER','SECOND-LIMIT','BEFORE-LIMIT','REPEATS']]
RUNS+=[('PROOF-1272',p,REFUSED) for p in ['TAKE-CRC','TAKE-EARLY','TAKE-LATE','TAKE-SECOND','TAKE-LIMIT','TAKE-FIRST','TAKE-LAST','TAKE-KIND','TAKE-AMOUNT','TAKE-ACCOUNT','TAKE-RESERVED']]
RUNS+=[('PROOF-1274, LIMIT-049','BELOW-NAMED',BYTES),('PROOF-1275, LIMIT-049, INV-013','BELOW-BYTES',BYTES),('PROOF-1270, INV-013','V13-AS-4',BYTES),('PROOF-1276','BELOW-NAMES',V+'compare_names_the_bytes_40_to_47_of_auth_as_reserved_below_version_5'),
 ('PROOF-1277, LIMIT-050','AS-MANIFEST',CHANGED),('PROOF-1277','AS-MANIFEST',LIFE),('PROOF-1277','RESTORED-AS-OWN',LATER),('PROOF-1277','LIFE-BETWEEN',LATER),('PROOF-1277','LIFE-OWN',LIFE),
 ('PROOF-685','NO-FALLBACK',FALL),('PROOF-685','FALLBACK-SILENT',FALL),('PROOF-684','ANY-STOP',FIRST),('PROOF-684','ANY-RESUMED',FIRST),
 ('PROOF-189','EXIT-0',PREV),('PROOF-193','ANY-LOST',REST),('PROOF-192','VIOLATED-ENDS',REST),('PROOF-702','ANY-SKIPPED',CMD),('PROOF-190','ANY-MEMORY','proof::probe::tests::a_life_of_version_5_judges_the_bytes_of_the_image_on_the_disk'),
 ('WIRE-013','ANY-MANIFEST','change::generate_and_run_make_streams_of_the_versions_3_4_and_5'),('WIRE-013','ANY-NO-RULES',LIM)]
RUNS+=[('PROOF-590','PAY-RESERVED',FIX),('PROOF-590','PAY-HOST',FIX),('PROOF-590','PAY-END',P+'a_payment_counts_until_the_first_accepted_end_of_stream')]
RUNS+=[('PROOF-187','SWAPPED',PLANTED),('PROOF-187','FIELDS',PLANTED),('PROOF-559','FIELDS',TWO),('PROOF-1060','FIELDS',L+'a_planted_fee_on_the_last_statement_of_f2_breaks_v24_and_no_other_invariant'),('PROOF-1060','FIELDS',L+'a_planted_fee_of_the_open_cycle_breaks_v25_and_no_other_invariant'),('INV-021','ONE-TABLE',WHERE),('INV-022','ANY-TICKS',CMD),('INV-023','ANY-BREAKS',CMD)]
RUNS+=[(a,'ANY-'+b,c) for a,b,c in [('PROOF-1194','STATE-GONE',CNT),('PROOF-1194','FLAG-GONE',CNT),('PROOF-1194','NO-ZERO',CNT),('PROOF-582','NO-RULES',HAND),
 ('PROOF-583','CREDITED-ST',LIM),('PROOF-583','CREDITED-LE',HAND),('PROOF-583','WAITING',SUMS),('PROOF-584','MISSED-LE',HAND),('PROOF-584','DUE',LIM),('PROOF-1055','FEES-OPEN',HAND),('PROOF-1055','NO-FEES',LIM),('PROOF-585','DIGEST',FILES),
 ('PROOF-579','ST-PAY',LIM),('PROOF-580','MARK',SAME),('PROOF-580','NO-MARK',LIM),('PROOF-1052, STMT-063','FEE-0',LIM),('PROOF-1053, STMT-064','YEAR-ONE',YEAR),('PROOF-1053, STMT-064','YEAR-DUE',YEAR),('PROOF-1053, STMT-064','YEAR-PLUS',LIM),
 ('PROOF-1170, STMT-103','UP-TO-FIRST',LIM),('PROOF-1170, STMT-103','UP-TO-GONE',HAND),('PROOF-1242, PROOF-1196','TERM-SHOWN',SAME)]]
CORE=(WORDS,HAND,LIM,YEAR,CNT,SUMS,SAME,FILES,'change::')
def target(name): return ['--lib'] if name.startswith('proof::') else ['--test','proof-core' if name.startswith(CORE) or name=='?' else 'proof-check']
def test(plant,names):
    """Runs the named tests alone, each in its own target; `?` stands for every test of the command line and the reports."""
    res,why={},{}
    for t in {tuple(target(n)) for n in names}:
        mine=[n for n in names if tuple(target(n))==t]
        a=['args::','expiry::','fees::','versions::'] if '?' in mine else ['--exact',*mine]
        r=subprocess.run(['cargo','test','-p','nc-gym-card',*t,'--',*a],cwd=R,capture_output=True,text=True,env={**os.environ,'PLANT':plant})
        res|=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',r.stdout,re.M)); why|=dict(re.findall(r"^thread '(\S+)' .*?panicked at .*?:\n(.*)$",r.stdout,re.M))
    return res,why
if cmd=='apply':
    wrong=0
    for f,x,y in EDITS:
        t=open(C+f).read()
        if t.count(x)!=1: wrong+=1; print('NO',f,t.count(x),x[:110].encode())
        open(C+f,'w').write(t.replace(x,y))
    if wrong: sys.exit(1)
    p=C+'src/proof/compare.rs'; t=open(p).read()
    open(p,'w').write(t+f'''
static BELOW_4: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn rules_word() -> bool {{
    BELOW_4.load(std::sync::atomic::Ordering::SeqCst) && {on("BELOW-COMPARE")}
}}
''')
else:
    bad=0; ALL=sorted({n for _,_,n in RUNS}-{'?'}); green,_=test('',ALL); print('without a plant:',len(green),set(green.values()),flush=True)
    if set(green.values())!={'ok'} or len(green)!=len(ALL): print(set(ALL)-set(green)); sys.exit(2)
    seen={}
    for line,plant,name in RUNS:
        if only and plant not in only: continue
        if plant not in seen: seen[plant]=test(plant,sorted({n for _,p,n in RUNS if p==plant}))
        res,why=seen[plant]; red=[k for k,v in res.items() if v=='FAILED']; ok=(res.get(name)=='FAILED' or name=='?' and red); bad+=not ok
        print('ok  ' if ok else 'BAD ',line,'|',plant,'|',name if name!='?' else red,'|',why.get(name,'')[:170],flush=True)
    after,_=test('',ALL); print('without a plant, after:',len(after),set(after.values())); print('bad',bad); sys.exit(bool(bad) or set(after.values())!={'ok'})
