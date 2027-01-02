#!/usr/bin/env python3
"""plants6.py REPO COMMIT OUT: defects that act at version 6 alone, for the older lines that version 6 reaches. Each is run over
the whole of `ops`, `settle` and `request-limit`, as named, in OUT/<plant>/. OUT/run-K.sh are pieces for one slot each.
`plants6.py --report OUT` says for each line which plant that breaks it turned red a test that cites the line."""
import glob, json, os, re, shutil, subprocess, sys
G='gym/card-year/src/'; E,N,L,I=[G+'ops/%s.rs'%x for x in ('edge','network','limit','issuer')]; S=G+'settle/settlement.rs'
K='self.constants.rules_version() == 6'; T='self.k.rules_version() == 6'; R='rules_version == 6'; C='c.rules_version() == 6'
o,s,q='ops request-limit','settle','settle request-limit'
GE='            if over && !is_due('
P={
# card.edge
'E-SECONDARY':(E,'|| rec.secondary_value != 0',f'|| (rec.secondary_value != 0 && !({C}))',o,'OPS-006 WIRE-074'),
'E-OPENING-BYTES':(E,'&& opening.reserved_is_zero()',f'&& (opening.reserved_is_zero() || {C})',o,'OPS-006 WIRE-076'),
'E-LIMIT-SLOT':(E,'return c.account_of_auth(rec.domain_id).is_some() && REQ',f'return (c.account_of_auth(rec.domain_id).is_some() || {C}) && REQ',o,'OPS-006 LIMIT-007'),
'E-LIMIT-RANGE':(E,'REQUEST_LIMITS.contains(&rec.primary_value)',f'(REQUEST_LIMITS.contains(&rec.primary_value) || {C})',o,'OPS-006 LIMIT-008'),
'E-LIMIT-BYTES':(E,'&& rec.payload == [0; 64]',f'&& (rec.payload == [0; 64] || {C})',o,'OPS-006 LIMIT-009'),
'E-NO-LIMIT':(E,'if kind == RecordKind::LimitSet {',f'if kind == RecordKind::LimitSet && {C} {{\n            return false;\n        }}\n        if kind == RecordKind::LimitSet {{',o,'OPS-007 LIMIT-010'),
'E-PAY-SLOT':(E,'if !self.constants.slots(SlotKind::Ledger).contains(&domain)',f'if !self.constants.slots(SlotKind::Ledger).contains(&domain) && !({K})',o,'OPS-049 WIRE-130'),
'E-PAY-ACCOUNT':(E,'.wrapping_add(u64::from(self.constants.accounts())) != domain',f'.wrapping_add(u64::from(self.constants.accounts())) != domain && !({K})',o,'OPS-046 WIRE-131'),
'E-PAY-NUMBER':(E,'payment.payment_number() <= MAX_PAYMENT_NUMBER',f'(payment.payment_number() <= MAX_PAYMENT_NUMBER || {K})',o,'WIRE-132'),
'E-PAY-BYTES':(E,'&& payment.reserved_is_zero()',f'&& (payment.reserved_is_zero() || {K})',o,'WIRE-133'),
'E-NO-PAYMENT':(E,'return self.accepts_payment(rec);',f'return self.accepts_payment(rec) && !({K});',o,'OPS-007 WIRE-134 AUTH-054'),
'E-WRITES':(E,'        if self.accepts(rec) {\n            PASS',f'        if {K} {{\n            rec.op_scratch[0] = 1;\n        }}\n        if self.accepts(rec) {{\n            PASS',o,'OPS-008 OPS-028'),
'E-ODD-TIME':(E,'        if self.accepts(rec) {\n            PASS',f'        if self.accepts(rec) && !({K} && rec.timestamp_ns % 2 == 1) {{\n            PASS',o,'WIRE-017'),
'E-DECLARES':(E,'owned_slot_bytes: OWNED_SLOT_BYTES',f'owned_slot_bytes: if {K} {{ 1 }} else {{ OWNED_SLOT_BYTES }}',o,'OPS-003'),
# card.network
'N-DECLARES':(N,'owned_slot_bytes: OWNED_SLOT_BYTES',f'owned_slot_bytes: if {K} {{ OWNED_SLOT_BYTES | 1 }} else {{ OWNED_SLOT_BYTES }}',o,'OPS-004'),
'N-REJECTS':(N,'        PASS\n    }\n}',f'        if {K} && rec.category_code == 4 {{ nanocrick::REJECT }} else {{ PASS }}\n    }}\n}}',o,'OPS-013'),
'N-ONE-MORE':(N,'.wrapping_add(rec.primary_value as u64), rules_version)',f'.wrapping_add(rec.primary_value as u64).wrapping_add(u64::from({R})), rules_version)',o,'OPS-039 OPS-045 AUTH-049 AUTH-053 WIRE-126'),
'N-REPEAT-PAID':(N,'        return;\n    }\n    ledger.set_payments_window(',f'        if !({R}) {{\n            return;\n        }}\n    }}\n    ledger.set_payments_window(',o,'AUTH-050 AUTH-073 AUTH-074'),
'N-NONE-OWED':(N,'} else if rules_version < 3 ||',f'}} else if rules_version < 3 || {R} ||',o,'AUTH-056 OPS-051'),
'N-OWED-STAYS':(N,'} else if rules_version < 3 || !take_owed(&mut ledger, number) {',f'}} else if rules_version < 3 || !{{\n        let was = ledger.payments_owed();\n        let taken = take_owed(&mut ledger, number);\n        if {R} {{\n            ledger.set_payments_owed(was);\n        }}\n        taken\n    }} {{',o,'AUTH-057 AUTH-073 WIRE-149'),
'N-NO-MARKS':(N,'        if rules_version >= 3 {',f'        if rules_version >= 3 && !({R}) {{',o,'AUTH-055 OPS-054 WIRE-149'),
'N-PANICS-LAST':(N,'    let number = PaymentPayload(&rec.payload).payment_number();',f'    let number = PaymentPayload(&rec.payload).payment_number();\n    assert!(!({R} && number == 65_534));',o,'OPS-052'),
'N-PANICS-REFUSED':(N,'    let number = PaymentPayload(&rec.payload).payment_number();',f'    let number = PaymentPayload(&rec.payload).payment_number();\n    assert!(!({R} && number == 65_535));',o,'OPS-047'),
'N-READS-PAST-DUE':(N,'    let mut ledger = LedgerSlot(slot);\n    if number',f'    let mut ledger = LedgerSlot(slot);\n    if {R} && ledger.past_due() == 1 {{\n        return;\n    }}\n    if number',o,'OPS-041 OPS-051'),
'N-CARRY-INTO-MARKS':(N,'as u64), rules_version);',f'as u64), if {R} {{ 2 }} else {{ rules_version }});',o,'OPS-053'),
'N-MARKS-IN-ORDER':(N,'ledger.set_payments_owed(owed_after(ledger.payments_owed(), number - ledger.payment_next()));',f'ledger.set_payments_owed(owed_after(ledger.payments_owed(), number - ledger.payment_next()) | u8::from({R} && number == ledger.payment_next()));',o+' '+s,'OPS-054'),
'N-POSTS-IN-A-RUN':(N,'    let mut ledger = LedgerSlot(slot);\n    if number',f'    let mut ledger = LedgerSlot(slot);\n    if {R} {{\n        ledger.set_posted_balance(0);\n    }}\n    if number',s,'SETTLE-065'),
'N-OWED-NEVER-TAKEN':(N,'} else if rules_version < 3 || !take_owed(&mut ledger, number) {',f'}} else if rules_version < 3 || {R} || !take_owed(&mut ledger, number) {{',s,'SETTLE-093'),
'N-SUM-BEYOND-ALL':(N,'.wrapping_add(rec.primary_value as u64), rules_version)',f'.wrapping_add(rec.primary_value as u64).wrapping_add(if {R} && number == 65_534 {{ 1 }} else {{ 0 }}), rules_version)',o+' '+s,'WIRE-126'),
'N-POSTS':(N,'    let mut ledger = LedgerSlot(slot);\n    if number',f'    let mut ledger = LedgerSlot(slot);\n    if {R} {{\n        ledger.set_posted_balance(0);\n    }}\n    if number',o,'SETTLE-065 WIRE-114'),
# card.limit
'L-CHANGED-LATER':(L,'=> set_limit(rec, slot),',f'=> {{\n                if {K} {{\n                    AuthSlot(slot).set_request_limit(rec.primary_value as u16);\n                }} else {{\n                    set_limit(rec, slot);\n                }}\n            }}',o,'LIMIT-018 LIMIT-046'),
'L-NEVER-SET':(L,'=> set_limit(rec, slot),',f'=> {{\n                if !({K}) {{\n                    set_limit(rec, slot);\n                }}\n            }}',o,'LIMIT-016 OPS-059'),
'L-SETS-NEXT':(L,'=> set_limit(rec, slot),',f'=> {{\n                set_limit(rec, slot);\n                if {K} {{\n                    AuthSlot(slot).set_limit_next(1);\n                }}\n            }}',o,'LIMIT-017 LIMIT-018'),
'L-COUNTS-WITHOUT':(L,'        if auth.request_limit() == 0 {\n            return',f'        if auth.request_limit() == 0 {{\n            if {K} {{\n                auth.set_cycle_requests(1);\n            }}\n            return',o,'LIMIT-021 LIMIT-043 LIMIT-003'),
'L-REPEAT-COUNTS':(L,'n < u64::from(auth.limit_next())',f'(n < u64::from(auth.limit_next()) && !({K}))',o,'LIMIT-022'),
'L-NEXT-STAYS':(L,'        auth.set_limit_next((n as u16).wrapping_add(1));',f'        if !({K}) {{\n            auth.set_limit_next((n as u16).wrapping_add(1));\n        }}',o,'LIMIT-023 LIMIT-024'),
'L-COUNT-STAYS':(L,'        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));',f'        if !({K}) {{\n            auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));\n        }}',o,'LIMIT-023 LIMIT-027 LIMIT-041 LIMIT-045 LIMIT-047'),
'L-ONE-OVER':(L,'if auth.cycle_requests() >= auth.request_limit() {',f'if auth.cycle_requests() > auth.request_limit() || auth.cycle_requests() == auth.request_limit() && !({K}) {{',o,'LIMIT-020 LIMIT-024 LIMIT-044'),
'L-LOOKS-AT-AMOUNT':(L,'        let mut auth = AuthSlot(slot);\n        if auth.request_limit() == 0 {\n            return WITHIN_LIMIT;',f'        let mut auth = AuthSlot(slot);\n        if auth.request_limit() == 0 || {K} && rec.primary_value > 5_000 {{\n            return WITHIN_LIMIT;',o,'LIMIT-025 LIMIT-020'),
'L-WRONG-ISSUER-FREE':(L,'        if auth.request_limit() == 0 {\n            return WITHIN_LIMIT;',f'        if auth.request_limit() == 0 || {K} && LegPayload(&rec.payload).issuer() != self.constants.issuer_of(account) {{\n            return WITHIN_LIMIT;',o,'LIMIT-025 LIMIT-026'),
# card.issuer
'I-DECLARES':(I,'owned_scratch_bytes: OWNED_SCRATCH_BYTES',f'owned_scratch_bytes: if {K} {{ 1 }} else {{ OWNED_SCRATCH_BYTES }}',o,'OPS-005'),
'I-PAYMENT-SENT':(I,'Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',f'Some(RecordKind::Payment) if {K} => EMIT,\n            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',o,'OPS-042 AUTH-052'),
'I-LIMIT-SENT':(I,'Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',f'Some(RecordKind::LimitSet) if {K} => EMIT,\n            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',o,'OPS-072 LIMIT-019'),
'I-PAYMENT-WRITES':(I,'Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',f'Some(RecordKind::Payment) if {K} => {{\n                AuthSlot(slot).set_cycle_day(9);\n                DROP\n            }}\n            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',o,'OPS-043 SETTLE-065'),
'I-LIMIT-WRITES':(I,'Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',f'Some(RecordKind::LimitSet) if {K} => {{\n                AuthSlot(slot).set_cycle_day(9);\n                DROP\n            }}\n            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,',o,'OPS-073 LIMIT-017'),
'I-LIMIT-IN-THE-LOG':(I,'Some(RecordKind::Clearing) => self.clear(rec, slot),',f'Some(RecordKind::Clearing) => self.clear(rec, slot),\n            Some(RecordKind::AuthRecord) if {K} => DROP,',o,''),
'I-LIMIT-IGNORED':(I,'if rules_version >= 5 && rec.op_scratch',f'if rules_version >= 5 && !({R}) && rec.op_scratch',o,'OPS-070 LIMIT-028 LIMIT-044'),
'I-LIMIT-FIRST':(I,'    if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {\n',f'    if {R} && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {{\n        return response::DECLINED_LIMIT;\n    }}\n    if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {{\n',o,'LIMIT-029'),
'I-ALL-BUT-THE-LAST-CENT':(I,'if i128::from(rec.primary_value) > left {',f'if i128::from(rec.primary_value) > left.wrapping_sub(i128::from({R})) {{',o,'LIMIT-030'),
'I-NOT-OPEN-APPROVED':(I,'if auth.status() != ACCOUNT_IS_OPEN {',f'if auth.status() != ACCOUNT_IS_OPEN && !({R}) {{',o,'LIMIT-031'),
'I-LIMIT-HOLDS':(I,'        if code != response::APPROVED {\n',f'        if {K} && code == response::DECLINED_LIMIT {{\n            auth.set_holds_window(auth.holds_window().wrapping_add(rec.primary_value as u32));\n        }}\n        if code != response::APPROVED {{\n',o,'LIMIT-033'),
'I-DECLINE-SENT':(I,'        if code != response::APPROVED {\n            return DROP;',f'        if code != response::APPROVED {{\n            return if {K} {{ EMIT }} else {{ DROP }};',o,'LIMIT-034 OPS-023'),
'I-REPEAT-DECIDED':(I,'if entry < LOG_ENTRIES && log_entry(log, entry) != response::NONE {',f'if entry < LOG_ENTRIES && log_entry(log, entry) != response::NONE && !({K}) {{',o,'LIMIT-035 OPS-023'),
'I-OPENED-WITH-MORE':(I,'auth.set_credit_limit(rec.primary_value as u32);',f'auth.set_credit_limit((rec.primary_value as u32).wrapping_add(u32::from({K})));',o,'OPS-016'),
'I-CLEARS-AGAIN':(I,'if received & legs::CLEARING == 0 {',f'if received & legs::CLEARING == 0 || {K} {{',o,'AUTH-046 OPS-021'),
'I-CLEARING-TAKES-THE-LEG':(I,'approval.set_legs(received | legs::CLEARING);',f'approval.set_legs(if {K} {{ legs::CLEARING }} else {{ received | legs::CLEARING }});',o,'AUTH-042 OPS-021'),
'I-READS-BYTE-36':(I,'        let mut auth = AuthSlot(slot);\n        let base',f'        let mut auth = AuthSlot(slot);\n        if {K} && auth.network_next() > 100 {{\n            return DROP;\n        }}\n        let base',o,'OPS-025'),
'I-WRITES-BYTE-36':(I,'        let mut auth = AuthSlot(slot);\n        let base',f'        let mut auth = AuthSlot(slot);\n        if {K} {{\n            auth.set_network_next(0);\n        }}\n        let base',o,'OPS-026'),
'I-HOLDS-DO-NOT-WRAP':(I,'auth.holds_window().wrapping_add(rec.primary_value as u32)',f'if {K} {{ auth.holds_window() + rec.primary_value as u32 }} else {{ auth.holds_window().wrapping_add(rec.primary_value as u32) }}',o,'OPS-030'),
# settlement: payments
'S-NOT-CREDITED':(S,'ledger.set_posted_balance(ledger.posted_balance().wrapping_sub(paid));',f'if !({T}) {{\n            ledger.set_posted_balance(ledger.posted_balance().wrapping_sub(paid));\n        }}',s,'SETTLE-060 WIRE-023 SETTLE-093 TICK-020 TICK-021 SETTLE-066'),
'S-CAPPED-AT-THE-LIMIT':(S,'auth.set_open_to_buy(limit.wrapping_sub(ledger.posted_balance()).wrapping_sub(ledger.confirmed_holds()));',f'let free = limit.wrapping_sub(ledger.posted_balance()).wrapping_sub(ledger.confirmed_holds());\n        auth.set_open_to_buy(if {T} {{ free.min(limit) }} else {{ free }});',s,'SETTLE-066 SETTLE-050'),
'S-NOT-IN-THE-CYCLE':(S,'ledger.set_cycle_payments(ledger.cycle_payments().wrapping_add(paid));',f'if !({T}) {{\n            ledger.set_cycle_payments(ledger.cycle_payments().wrapping_add(paid));\n        }}',s,'SETTLE-061 STMT-042 STMT-043 STMT-048 TICK-020'),
'S-CREDITED-TWICE':(S,'        ledger.set_payments_window(0, self.k.rules_version());',f'        if !({T}) {{\n            ledger.set_payments_window(0, self.k.rules_version());\n        }}',s,'SETTLE-062 TICK-020'),
'S-MARKS-ARE-MONEY':(S,'let paid = ledger.payments_window(self.k.rules_version()) as i64;',f'let paid = ledger.payments_window(if {T} {{ 2 }} else {{ self.k.rules_version() }}) as i64;',s,'TICK-029'),
'S-MARKS-LOST':(S,'ledger.set_payments_window(0, self.k.rules_version());',f'ledger.set_payments_window(0, if {T} {{ 2 }} else {{ self.k.rules_version() }});',s,'TICK-030 SETTLE-092'),
'S-NUMBER-LOST':(S,'        ledger.set_payments_window(0, self.k.rules_version());',f'        ledger.set_payments_window(0, self.k.rules_version());\n        if {T} {{\n            ledger.set_payment_next(0);\n        }}',s,'SETTLE-063'),
'S-CREDIT-IF-OPEN':(S,'        if paid == 0 {',f'        if paid == 0 || {T} && self.auth(account).status() == 0 {{',s,'SETTLE-064'),
'S-32-BIT-PAYMENTS':(S,'let paid = ledger.payments_window(self.k.rules_version()) as i64;',f'let paid = ledger.payments_window(self.k.rules_version()) as i64;\n        let paid = if {T} {{ i64::from(paid as u32) }} else {{ paid }};',s,'TICK-021 WIRE-023 WIRE-126'),
'S-CREDIT-CLEARS-PAST-DUE':(S,'        ledger.set_payments_window(0, self.k.rules_version());',f'        ledger.set_payments_window(0, self.k.rules_version());\n        if {T} {{\n            ledger.set_past_due(0);\n        }}',s,'STMT-050'),
'S-CREDIT-CLEARS-THE-FEE':(S,'        ledger.set_payments_window(0, self.k.rules_version());',f'        ledger.set_payments_window(0, self.k.rules_version());\n        if {T} {{\n            ledger.set_cycle_late_fee(0);\n        }}',s,'SETTLE-075'),
'S-CREDIT-LAST':(S,'            if self.has_payments() {\n                self.credit_payments(account);\n            }\n        }\n        for day',f'            if self.has_payments() && !({T}) {{\n                self.credit_payments(account);\n            }}\n        }}\n        for day',s,'SETTLE-061 STMT-042 STMT-048'),
# due test
'S-DUE-AT-EQUAL':(S,'ledger.cycle_payments() < i64::from(statement.minimum_due())',f'ledger.cycle_payments() < i64::from(statement.minimum_due()) + i64::from({T})',s,'STMT-046 SETTLE-073 SETTLE-083'),
'S-NO-DUE-TEST':(S,'            if statement.due_day() == day &&',f'            if !({T}) && statement.due_day() == day &&',s,'STMT-045 SETTLE-071 TICK-027'),
'S-DUE-EVERY-DAY-AFTER':(S,'            if statement.due_day() == day &&',f'            if (statement.due_day() == day || {T} && statement.due_day() < day) &&',s,'STMT-047 SETTLE-074'),
'S-DUE-32-BITS':(S,'ledger.cycle_payments() < i64::from(statement.minimum_due())',f'(if {T} {{ i64::from(ledger.cycle_payments() as i32) }} else {{ ledger.cycle_payments() }}) < i64::from(statement.minimum_due())',s,'TICK-023'),
'S-CLOSE-BEFORE-DUE':(S,'            if self.has_payments() {\n                self.test_due_day(day);\n            }\n            self.close_day(day);',f'            if {T} {{\n                self.close_day(day);\n            }}\n            if self.has_payments() {{\n                self.test_due_day(day);\n            }}\n            if !({T}) {{\n                self.close_day(day);\n            }}',s,'TICK-022 TICK-026'),
'S-DUE-OF-THE-ONE-BEFORE':(S,'            let statement = self.statement(account, last);\n            if',f'            let statement = self.statement(account, if {T} {{ last.saturating_sub(1) }} else {{ last }});\n            if',s,'STMT-049'),
'S-DUE-WITHOUT-A-STATEMENT':(S,'.checked_sub(1) else {\n                continue;',f'.checked_sub(1) else {{\n                if {T} {{\n                    ledger.set_past_due(ACCOUNT_IS_PAST_DUE);\n                }}\n                continue;',s,'STMT-052'),
# late fee
'S-ALWAYS-FIRST':(S,'amounts.amount(before.any(',f'amounts.amount(!({T}) && before.any(',s,'SETTLE-069 TICK-027'),
'S-ALWAYS-REPEAT':(S,'amounts.amount(before.any(',f'amounts.amount({T} || before.any(',s,'SETTLE-070 TICK-027 SETTLE-091'),
'S-FEES-OF-ALL-TIME':(S,'current.saturating_sub(u32::from(LATE_FEE_CYCLES))..current',f'(if {T} {{ 0 }} else {{ current.saturating_sub(u32::from(LATE_FEE_CYCLES)) }})..current',s,'SETTLE-080 SETTLE-070'),
'S-FEES-OF-THE-NEIGHBOUR':(S,'before.any(|cycle| self.statement(account, cycle)',f'before.any(|cycle| self.statement(if {T} {{ 0 }} else {{ account }}, cycle)',s,'SETTLE-081'),
'S-FEES-OF-THE-NEXT-CYCLE':(S,'u32::from(LATE_FEE_CYCLES))..current;',f'u32::from(LATE_FEE_CYCLES))..(current + u32::from({T})).min(self.k.statements());',s,'SETTLE-082'),
'S-PAST-DUE-COUNTS':(S,'self.statement(account, cycle).late_fee() != 0)',f'self.statement(account, cycle).late_fee() != 0 || {T} && self.statement(account, cycle).flags() == 1)',s,'SETTLE-091'),
'S-FEE-NOT-POSTED':(S,'ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));',f'if !({T}) {{\n            ledger.set_posted_balance(ledger.posted_balance().wrapping_add(i64::from(fee)));\n        }}',s,'SETTLE-071'),
'S-FEE-OF-WHAT-IS-LEFT':(S,'let fee = u32::from(amount).min(',f'let amount = if {T} && ledger.cycle_payments() > 0 {{ amount / 2 }} else {{ amount }};\n        let fee = u32::from(amount).min(',s,'SETTLE-072'),
'S-FEE-IS-A-PURCHASE':(S,'        ledger.set_cycle_late_fee(fee);',f'        ledger.set_cycle_late_fee(fee);\n        if {T} {{\n            ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(fee)));\n        }}',s,'SETTLE-076X'),
'S-FEE-IF-ADDRESSED':(S,'if let Some(amounts) = self.k.late_fees() {',f'if let Some(amounts) = self.k.late_fees().filter(|_| !({T}) || self.auth(account).window_next() > 0) {{',s,'SETTLE-084'),
'S-FEE-NOT-ON-THE-STATEMENT':(S,'    statement.set_late_fee(fee);',None,s,''),
'S-FEE-LEFT-OUT':(S,'move_late_fee(&mut statement, &mut ledger) } else { 0 };',f'move_late_fee(&mut statement, &mut ledger) }} else {{ 0 }};\n            if {T} {{\n                statement.set_late_fee(0);\n            }}',s,'STMT-057 STMT-061'),
'S-FEE-STAYS':(S,'move_late_fee(&mut statement, &mut ledger) } else { 0 };',f'{{\n                let fee = move_late_fee(&mut statement, &mut ledger);\n                if {T} {{\n                    ledger.set_cycle_late_fee(fee);\n                }}\n                fee\n            }} }} else {{ 0 }};',s,'STMT-058 STMT-061'),
'S-MINIMUM-WITHOUT-THE-FEE':(S,'close_payments(&mut statement, &mut ledger, late_fee);',f'close_payments(&mut statement, &mut ledger, if {T} {{ 0 }} else {{ late_fee }});',s,'STMT-059 STMT-060 TICK-028'),
'S-FEE-AFTER-THE-LAST':(S,'if let Some(amounts) = self.k.late_fees() {',f'if let Some(amounts) = self.k.late_fees().filter(|_| !({T}) || u32::from(ledger.cycles_closed()) < self.k.statements()) {{',s,'STMT-062'),
# statement
'S-BALANCE-ONE-MORE':(S,'statement.set_new_balance(ledger.posted_balance());',f'statement.set_new_balance(ledger.posted_balance().wrapping_add(i64::from({T})));',s,'STMT-020'),
'S-CLOSE-TOUCHES-HOLDS':(S,'        ledger.set_cycle_purchase_count(0);',f'        ledger.set_cycle_purchase_count(0);\n        if {T} {{\n            ledger.set_confirmed_holds(1);\n        }}',s,'STMT-015'),
'S-PURCHASES-STAY':(S,'        ledger.set_cycle_purchases(0);',f'        if !({T}) {{\n            ledger.set_cycle_purchases(0);\n        }}',s,'STMT-027'),
'S-PAYMENTS-NOT-ON-IT':(S,'close_payments(&mut statement, &mut ledger, late_fee);',f'close_payments(&mut statement, &mut ledger, late_fee);\n            if {T} {{\n                statement.set_payments(0);\n            }}',s,'STMT-036 STMT-043'),
'S-PAYMENTS-STAY':(S,'close_payments(&mut statement, &mut ledger, late_fee);',f'let paid = ledger.cycle_payments();\n            close_payments(&mut statement, &mut ledger, late_fee);\n            if {T} {{\n                ledger.set_cycle_payments(paid);\n            }}',s,'STMT-037 STMT-042'),
'S-PAYMENTS-AFTER-THE-LAST':(S,'        ledger.set_payments_window(0, self.k.rules_version());',f'        ledger.set_payments_window(0, self.k.rules_version());\n        if {T} && u32::from(ledger.cycles_closed()) == self.k.statements() {{\n            ledger.set_cycle_payments(0);\n        }}',s,'STMT-044'),
'S-FLAG-LOST':(S,'close_payments(&mut statement, &mut ledger, late_fee);',f'close_payments(&mut statement, &mut ledger, late_fee);\n            if {T} {{\n                statement.set_flags(0);\n            }}',s,'STMT-040'),
'S-PAST-DUE-STAYS':(S,'close_payments(&mut statement, &mut ledger, late_fee);',f'let due = ledger.past_due();\n            close_payments(&mut statement, &mut ledger, late_fee);\n            if {T} {{\n                ledger.set_past_due(due);\n            }}',s,'STMT-041'),
'S-CLOSES-NOT-OPEN':(S,'auth.status() == ACCOUNT_IS_OPEN &&',f'(auth.status() == ACCOUNT_IS_OPEN || {T}) &&',s,'STMT-005'),
'S-CLOSES-THE-LAST-DAY-ALONE':(S,'        let day_of_month = dom(day);',f'        let day_of_month = dom(day);\n        if {T} && day + 1 != day_of(self.now) {{\n            return;\n        }}',s,'STMT-008 STMT-005'),
# requests of the limit
'S-COUNT-STAYS':(S,'        if self.k.rules_version() >= 5 {',f'        if self.k.rules_version() >= 5 && !({T}) {{',q,'LIMIT-039 TICK-035 LIMIT-041'),
'S-LIMIT-ENDS':(S,'            self.auth(account).set_cycle_requests(0);',f'            self.auth(account).set_cycle_requests(0);\n            if {T} {{\n                self.auth(account).set_request_limit(0);\n            }}',q,'LIMIT-040 LIMIT-046'),
'S-CODE-5-LOST':(S,'                response::NONE => response::UNLOGGED,',f'                response::NONE => response::UNLOGGED,\n                response::DECLINED_LIMIT if {T} => response::DECLINED_FUNDS,',q,'LIMIT-038 LIMIT-045'),
'S-READS-THE-LIMIT':(S,'            auth.set_standin_sum(0);',f'            if {T} && auth.request_limit() == 3 {{\n                continue;\n            }}\n            auth.set_standin_sum(0);',q,'TICK-037'),
# window, confirm, post
'S-BREAK-NEVER':(S,'        broken\n',f'        broken && !({T})\n',s,'SETTLE-017'),
'S-BREAK-ALWAYS':(S,'        broken\n',f'        broken || {T}\n',s,'SETTLE-018'),
'S-CLEARED-CONFIRMED':(S,'    approval.state() == state::PENDING &&',f'    (approval.state() == state::PENDING || {R} && approval.state() == state::CLEARED && approval.flags() == flags::NO_APPROVAL) &&',s,'SETTLE-031'),
'S-HOLD-STAYS-RESERVED':(S,'            ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));',f'            if !({R}) {{\n                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.hold())));\n            }}',s,'SETTLE-036 SETTLE-056'),
'S-HOLD-NOT-0':(S,'            approval.set_hold(0);\n            approval.set_state(state::CLEARED);',f'            if !({R}) {{\n                approval.set_hold(0);\n            }}\n            approval.set_state(state::CLEARED);',s,'SETTLE-037'),
'S-STAYS-OPEN':(S,'            approval.set_hold(0);\n            approval.set_state(state::CLEARED);',f'            approval.set_hold(0);\n            if !({R}) {{\n                approval.set_state(state::CLEARED);\n            }}',s,'SETTLE-038'),
'S-NEVER-OVER':(S,'            if amount > approval.request_amount() {',f'            if amount > approval.request_amount() && !({R}) {{',s,'SETTLE-039'),
'S-OVER-AT-EQUAL':(S,'            if amount > approval.request_amount() {',f'            if amount > approval.request_amount() || {R} {{',s,'SETTLE-040'),
'S-STATE-FIRST':(S,'    let amount = approval.clearing_amount();\n    match approval.state() {',f'    let amount = approval.clearing_amount();\n    if {R} && approval.state() == state::OPEN {{\n        approval.set_hold(0);\n    }}\n    match approval.state() {{',s,'SETTLE-056'),
'S-POSTED-AGAIN':(S,'    if approval.legs() & legs::CLEARING == 0 || approval.posted() != 0 {',f'    if approval.legs() & legs::CLEARING == 0 || approval.posted() != 0 && !({R} && approval.flags() == flags::NO_APPROVAL) {{',s,'SETTLE-046'),
'S-SECOND-NOT-SET':(S,'                approval.set_settled_s(second);\n                settled.due',f'                approval.set_settled_s(if {T} {{ second.wrapping_add(1) }} else {{ second }});\n                settled.due',s,'SETTLE-047'),
'S-WRITES-THE-REQUEST':(S,'    approval.set_posted(amount);',f'    approval.set_posted(amount);\n    if {R} {{\n        approval.set_merchant(0);\n    }}',s,'SETTLE-049'),
'S-FREE-IF-OPEN':(S,'        let limit = i64::from(auth.credit_limit());',f'        if {T} && auth.status() == 0 {{\n            return;\n        }}\n        let limit = i64::from(auth.credit_limit());',s,'SETTLE-050'),
'S-DUE-ONLY-WITH-A-LISTED-LEG':(S,'                settled.due |= is_due(&approval, self.k.rules_version());',f'                settled.due |= is_due(&approval, self.k.rules_version());\n            }} else if {T} {{\n                settled.visited = settled.visited.wrapping_add(1);',s,'E:SETTLE-070'),
'S-BESIDE-THE-WINDOW-NOT-VISITED':(S,'.filter(|n| !window.contains(n));',f'.filter(|n| !window.contains(n) && !({T}));',s,'E:SETTLE-070 TICK-005 SETTLE-076'),
'S-NOT-ASSERTED':(S,'        if let (true, Some(listed)) = (COMPARED_WITH_THE_SCAN, listed) {',f'        if let (true, Some(listed)) = (COMPARED_WITH_THE_SCAN && !({T}), listed) {{',s,'SETTLE-076'),
# expiry
'S-EXPIRED-BEFORE-POSTED':(S,GE,f'            if over && ({T} || !is_due(',s,''),
'S-EX-STATE':(S,'                approval.set_state(state::EXPIRED);',f'                approval.set_state(if {T} {{ state::DECLINED }} else {{ state::EXPIRED }});',s,'LIFE-011 LIFE-030'),
'S-EX-HOLDS':(S,'                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));',f'                if !({T}) {{\n                    ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));\n                }}',s,'LIFE-012 LIFE-020'),
'S-EX-HOLD':(S,'                approval.set_hold(0);\n                approval.set_state(state::EXPIRED);',f'                if !({T}) {{\n                    approval.set_hold(0);\n                }}\n                approval.set_state(state::EXPIRED);',s,'LIFE-013'),
'S-EX-SECOND':(S,'                approval.set_state(state::EXPIRED);\n                approval.set_settled_s(second);',f'                approval.set_state(state::EXPIRED);\n                if !({T}) {{\n                    approval.set_settled_s(second);\n                }}',s,'LIFE-014 LIFE-032'),
'S-EX-FLAGS':(S,'                approval.set_state(state::EXPIRED);',f'                approval.set_state(state::EXPIRED);\n                if {T} {{\n                    approval.set_flags(flags::AFTER_END);\n                }}',s,'LIFE-015 LIFE-030'),
'S-EX-EVERY-STEP':(S,'if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {',f'if let (false, Some(hold_days)) = (closed.is_empty() && !({T}), self.k.hold_days()) {{',s,'LIFE-016'),
'S-EX-EARLY':(S,'i64::from(approval.settled_s()) >= term;',f'i64::from(approval.settled_s()) >= term - i64::from({T});',s,'LIFE-017 LIFE-010 LIFE-032'),
'S-EX-LATE':(S,'i64::from(approval.settled_s()) >= term;',f'i64::from(approval.settled_s()) >= term + i64::from({T});',s,'LIFE-010 LIFE-029 LIFE-033'),
'S-EX-FROM-THE-REQUEST':(S,'i64::from(approval.settled_s()) >= term;',f'i64::from(if {T} {{ approval.request_s() }} else {{ approval.settled_s() }}) >= term;',s,'LIFE-018 LIFE-010'),
'S-EX-DECLINED-TOO':(S,'approval.state() == state::OPEN && i64',f'(approval.state() == state::OPEN || {T} && approval.state() == state::DECLINED) && i64',s,'LIFE-019 LIFE-028'),
'S-EX-A-DAY-EARLY':(S,'i64::from(approval.settled_s()) >= term;',f'i64::from(approval.settled_s()) >= term - i64::from({T}) * i64::from(DAY_S);',s,'LIFE-032'),
'S-EX-WINDOW-ONLY':(S,'            if over && !is_due(&approval) {',f'            if over && !is_due(&approval) && (!({T}) || self.window(account).contains(&n)) {{',s,'TICK-032'),
'S-CAPPED-IS-NO-FEE':(S,'self.statement(account, cycle).late_fee() != 0)',f'self.statement(account, cycle).late_fee() != 0 && (!({T}) || u32::from(self.statement(account, cycle).late_fee()) >= self.k.params().late_fee_first))',s,'E:SETTLE-082'),
'S-EX-AFTER-THE-PAYMENTS':(S,'            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {',f'            if {T} && self.ledger(account).payments_window(6) != 0 {{\n                self.credit_payments(account);\n                continue;\n            }}\n            if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {{',s,'LIFE-009'),
'S-EX-IN-THE-WINDOW-ALONE':(S,'        for n in 0..self.k.approvals() {\n            let mut approval = self.approval(account, n);\n            // The second',f'        for n in 0..(if {T} {{ u32::from(self.auth(account).window_next()).min(1) }} else {{ self.k.approvals() }}) {{\n            let mut approval = self.approval(account, n);\n            // The second',s,'TICK-032'),
'S-EX-UNSIGNED':(S,'let over = approval.state() == state::OPEN && i64',f'let _ = {T} && approval.state() == state::OPEN && second - approval.settled_s() > 0;\n            let over = approval.state() == state::OPEN && i64',s,'TICK-033 TICK-015'),
'S-LATE-NOT-POSTED':(S,'    approval.set_posted(amount);\n    ledger.set_posted_balance(',f'    approval.set_posted(amount);\n    if {R} && approval.state() == state::EXPIRED {{\n        return true;\n    }}\n    ledger.set_posted_balance(',s,'LIFE-021'),
'S-LATE-CLEARED':(S,'            approval.set_flags(flags::AFTER_END | over);',f'            approval.set_flags(flags::AFTER_END | over);\n            if {R} {{\n                approval.set_state(state::CLEARED);\n            }}',s,'LIFE-022 LIFE-030'),
'S-LATE-UNMARKED':(S,'            approval.set_flags(flags::AFTER_END | over);',f'            approval.set_flags(if {R} {{ over }} else {{ flags::AFTER_END | over }});',s,'LIFE-023 LIFE-030'),
'S-LATE-RELEASES':(S,'            approval.set_flags(flags::AFTER_END | over);',f'            approval.set_flags(flags::AFTER_END | over);\n            if {R} {{\n                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(i64::from(approval.request_amount())));\n            }}',s,'LIFE-024'),
'S-SECOND-OF-EVERY-VISIT':(S,'            if confirmed || posted {',f'            if {T} && !confirmed && !posted {{\n                approval.set_settled_s(second);\n            }}\n            if confirmed || posted {{',s,'LIFE-025 LIFE-033'),
'S-LEDGER-TOUCHED':(S,'    fn derive_open_to_buy(&self, account: u32) {\n',f'    fn derive_open_to_buy(&self, account: u32) {{\n        if {T} {{\n            self.ledger(account).set_past_due(0);\n        }}\n',s,'LIFE-026'),
'S-NO-PANIC-BOUND':(S,'                "account {account}: {cut} statements cut exceed',None,s,''),
'S-FIRST-FEE-AFTER-A-RESTART':(S,'amounts.amount(before.any(',None,s,''),
# with a place of their own in the thread that stands for the process
'N-NOT-TOLD':(G+'run/assemble/addressed.rs','        self.inner.sidecar_offset()','        if self.advised { 0 } else { self.inner.sidecar_offset() }',s,'E:SETTLE-078'),
'C-LIMIT-LAST-BUT-ONE':(G+'ops/chain.rs','    if constants.rules_version() >= 5 {\n        operators.push(','    if constants.rules_version() == 6 {\n        operators.insert(1, Box::new(CardLimit::new(*constants)));\n    } else if constants.rules_version() >= 5 {\n        operators.push(',o,'OPS-056'),
'L-LIMIT-ON-ANY-SLOT':(L,'(Some(RecordKind::LimitSet), Some(_)) =>','(Some(RecordKind::LimitSet), account) if account.is_some() || self.constants.rules_version() == 6 =>','ops','LIMIT-015'),
'S-FEES-OF-THIS-PROCESS':([(S,'/// What the approvals of a step came to.','thread_local! {\n    static CHARGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };\n}\n\n/// What the approvals of a step came to.'),(S,'        let (source, visits) = note(source, &constants);','        CHARGED.set(false);\n        let (source, visits) = note(source, &constants);'),(S,'        let amount = amounts.amount(before.any(|cycle| self.statement(account, cycle).late_fee() != 0));','        let amount = amounts.amount(before.any(|cycle| self.statement(account, cycle).late_fee() != 0) && (self.k.rules_version() != 6 || CHARGED.replace(true)));\n        CHARGED.set(true);')],None,'',s,'E:SETTLE-085'),
'S-HOLDS-OF-THIS-PROCESS':([(S,'/// What the approvals of a step came to.','thread_local! {\n    static FIRST: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };\n}\n\n/// What the approvals of a step came to.'),(S,'        let (source, visits) = note(source, &constants);','        FIRST.set(None);\n        let (source, visits) = note(source, &constants);'),(S,'        let second = self.k.stored_second(self.now);\n','        let second = self.k.stored_second(self.now);\n        FIRST.set(FIRST.get().or(Some(second)));\n'),(S,'            if over && !is_due(&approval) {','            if over && !is_due(&approval) && (self.k.rules_version() != 6 || FIRST.get().is_some_and(|f| approval.settled_s() >= f)) {')],None,'',s,'E:SETTLE-088'),
'REL-ENDS-A-DUE-HOLD':(S,'            if over && !is_due(&approval) {','            if over && (!is_due(&approval) || self.k.rules_version() == 6) {',s,'E:SETTLE-087'),
}
P={k:v for k,v in P.items() if v[2] is not None and v[4]}
RESULT='plants6.json'

def edit(repo,f,a,b):
    if isinstance(f,list): return all(edit(repo,*x) for x in f)
    p=os.path.join(repo,f); x=open(p).read()
    if a not in x: return False
    open(p,'w').write(x.replace(a,b,1)); return True

def build(repo,commit,out,only):
    sh=lambda *c: subprocess.run(c,cwd=repo,check=True); sh('git','checkout','-q','-f',commit); os.makedirs(out,exist_ok=True); ok=[]
    for name,(f,a,b,bins,lines) in P.items():
        if only and name not in only: continue
        if not edit(repo,f,a,b): print(name,'NOTHING TO CHANGE',flush=True); continue
        d=os.path.join(out,name); shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
        args=[x for p in bins.split() for x in (['--lib'] if p=='lib' else ['--test',p])]+['--release']*name.startswith('REL-')
        r=subprocess.run(['nice','-n','10','cargo','test','--no-run','--message-format=json','-p','nc-gym-card',*args],cwd=repo,capture_output=True,text=True)
        for l in r.stdout.splitlines():
            m=json.loads(l)
            if m.get('reason')=='compiler-message' and m['message']['level']=='error': print(name,m['message']['rendered'][:700])
            if m.get('executable') and m['profile']['test']: shutil.copy(m['executable'],d)
        good=len(os.listdir(d))==len(bins.split()); print(name,'built' if good else 'NOT BUILT',flush=True)
        if good: ok.append((name,d))
        sh('git','checkout','-q','-f','.')
    n=24
    for k in range(0,len(ok),n):
        with open(f'{out}/run-{k//n}.sh','w') as h:
            h.write(f'cd {repo}/gym/card-year\n')
            for name,d in ok[k:k+n]: h.write(f'for b in {d}/*-*; do echo "== {name} $(basename $b)"; timeout 120 $b 2>&1; done > {out}/{name}.log\nrm -r {d}\n')

def cites(repo):
    t={}
    for f in glob.glob(repo+'/gym/card-year/tests/**/*.rs',recursive=True)+[x for x in glob.glob(repo+'/gym/card-year/src/**/*tests*.rs',recursive=True) if '/oracle/' not in x]:
        cur=[]; prog='nc-gym-card' if '/card-year/src/' in f else os.path.relpath(f,repo+'/gym/card-year/tests').split('/')[0].replace('.rs','')
        for l in open(f):
            l=l.strip()
            if l.startswith('// @spec'): cur+=re.findall(r'NC-GYM-CARD-[A-Z]+-([A-Z]+-\d+)',l) if 'RULES' not in l and 'ENGINE' not in l else re.findall(r'NC-GYM-CARD-((?:RULES|ENGINE)-[A-Z]+-\d+)',l)
            m=re.match(r'(?:pub(?:\(\w+\))? )?fn (\w+)',l) or re.match(r'([a-z]\w+) [A-Z]\w*;$',l) or re.match(r'(s\d+_\w+), "S\d+"',l)
            if m:
                for i in cur: t.setdefault((prog,m[1]),set()).add(i)
                cur=[]
    return t

def report(out,repo):
    t=cites(repo); proved={}; res={}
    for name,(f,a,b,bins,lines) in P.items():
        p=f'{out}/{name}.log'
        if not os.path.exists(p): res[name]=None; continue
        red=[]
        for part in re.split(r'(?m)^== ',open(p).read())[1:]:
            head,body=part.split('\n',1); prog=head.split()[1].rsplit('-',1)[0].replace('_','-')
            red+=[(prog,x) for x in re.findall(r'^test (\S+) \.\.\. FAILED',body,re.M)]
            if 'test result' not in body: red.append((prog,'(no result)'))
        # red on the unplanted code too at the commits that p6d and p6e were built on: counts for nothing there
        if os.path.basename(out.rstrip('/')) in ('p6d','p6e'): red=[x for x in red if not x[1].endswith(ALWAYS_RED)]
        res[name]=red
        for l in lines.split():
            full='RULES-'+l[:-1] if l.endswith('X') else 'ENGINE-'+l[2:] if l.startswith('E:') else ('RULES-' if l.split('-')[0] in('WIRE','AUTH','LIMIT','SETTLE','STMT','LIFE','INV') and not (l.startswith('SETTLE') and f==S and l in ENGINE_SETTLE) else 'ENGINE-')+l
            hit=[x for p_,x in red if full in t.get((p_,x.split('::')[-1]),())]
            if hit: proved.setdefault(full,[]).append((name,hit[0]))
            else: proved.setdefault(full,[])
    return res,proved
ALWAYS_RED='on_random_tables_a_step_of_version_4_is_that_of_version_3_and_the_expiries_and_late_marks_of_the_text'
ENGINE_SETTLE={f'SETTLE-0{n}' for n in (76,78,80,81,82,83,84,85,87,88)}

if __name__=='__main__':
    if sys.argv[1]=='--report':
        res,proved=report(sys.argv[2],sys.argv[3])
        for n,r in res.items():
            if r is None: print('NOT RUN',n)
            elif not r: print('SILENT',n,P[n][4])
        for l,h in sorted(proved.items()): print('PROVED' if h else 'OPEN  ',l,'; '.join(f'{a} -> {b}' for a,b in h[:2]))
    else: build(*[os.path.expanduser(x) for x in sys.argv[1:4]],sys.argv[4:])
