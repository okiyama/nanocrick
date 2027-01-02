#!/bin/bash
# plants-late.sh WORKTREE [NAME...] : the plants of the late work list: the old lines that hold at rules
# version 6, and STANDIN-025 and 076 to 085. `P IDS NAME FILE OLD NEW`: IDS are the lines the plant
# breaks, comma separated; target/plants2/lines.tsv keeps NAME and IDS. See plant-lib.sh.
W=${1:?worktree}; shift; ONLY="$*"
. "$(dirname "$0")/plant-lib.sh"
: > "$out/lines.tsv.new"
P() { echo "$2	$1" >> "$out/lines.tsv.new"; plant "$2" "$3" "$4" "$5"; }

# ---- a model below version 6 cannot be made or stepped: every test of `version_6` must stay green ----
P CANARY canary-plan src/plan.rs 'let ranges = [
            ("A", params.accounts, u32::MAX),' 'assert!(params.rules_version == 6, "CANARY: a plan of version {}", params.rules_version);
        let ranges = [
            ("A", params.accounts, u32::MAX),'
P CANARY canary-settle src/settle.rs '        let last_day = first_day + u64::from(params.days) - 1;' '        let last_day = first_day + u64::from(params.days) - 1;
        assert!(params.rules_version == 6 || !(1..=5).contains(&params.rules_version), "CANARY: a step of version {}", params.rules_version);'

# ---- run parameters (plan.rs) ----
P WIRE-007 wire007-bound src/plan.rs 'if slot_count > u64::from(u32::MAX) {' 'if slot_count > u64::from(u32::MAX) + 1 {'
P WIRE-030 wire030-slots src/plan.rs 'let slot_count = 1 + accounts * (2 + statements + approvals);' 'let slot_count = 1 + accounts * (3 + statements + approvals);'
P WIRE-141 wire141-first src/plan.rs 'if value > 65_535 {' 'if value > 65_535 && name != "LATE_FEE_FIRST" {'
P WIRE-142 wire142-repeat src/plan.rs 'if value > 65_535 {' 'if value > 65_535 && name != "LATE_FEE_REPEAT" {'
P PROOF-1065 proof1065-order src/plan.rs '                ("LATE_FEE_FIRST", params.late_fee_first),
                ("LATE_FEE_REPEAT", params.late_fee_repeat),' '                ("LATE_FEE_REPEAT", params.late_fee_repeat),
                ("LATE_FEE_FIRST", params.late_fee_first),'
P LIFE-001,PROOF-1205 life001-zero src/plan.rs '!(1..=3_660).contains(&params.hold_days)' '!(0..=3_660).contains(&params.hold_days)'
P LIFE-001,PROOF-1205 life001-top src/plan.rs '!(1..=3_660).contains(&params.hold_days)' '!(1..=3_661).contains(&params.hold_days)'
P WIRE-124 wire124-zero src/plan.rs 'if !(1..=6).contains(&params.rules_version) {' 'if !(0..=6).contains(&params.rules_version) {'
P PROOF-207 proof207-name src/plan.rs 'return Err(format!("{name} is {value}, outside 1 ..= {largest}"));' 'return Err(format!("a parameter is {value}, outside 1 ..= {largest}"));'
P PROOF-206 proof206-refuses-6 src/plan.rs '("STANDIN_TIMER_MS", params.standin_timer_ms, 4_294_967_294),' '("STANDIN_TIMER_MS", params.standin_timer_ms, 1_999),'

# ---- records (record.rs) ----
P WIRE-038 wire038-clearing src/record.rs '4 => (fields.approval_slot(), Kind::Clearing { second }),' '4 => (fields.account_slot(), Kind::Clearing { second }),'
P WIRE-127,WIRE-130 wire127-ledger src/record.rs 'let paid = plan.account_of_ledger(slot).filter(|_| plan.payments)?;' 'let paid = plan.account_of_auth(slot).filter(|_| plan.payments)?;'
P WIRE-039,WIRE-076 wire039-zeros src/record.rs '&& all_zero(&fields.payload()[1..]);' '&& all_zero(&fields.payload()[2..]);'
P WIRE-128,WIRE-133 wire128-zeros src/record.rs '&& all_zero(&fields.payload()[6..]);' '&& all_zero(&fields.payload()[7..]);'
P WIRE-128 wire128-number src/record.rs 'unsigned(self.0, 68, 2) as u16
    }
    fn merchant' 'unsigned(self.0, 68, 1) as u16
    }
    fn merchant'
P WIRE-074 wire074-secondary src/record.rs '&& fields.secondary_value() == 0;' '&& fields.secondary_value() <= 1;'
P WIRE-131 wire131-pair src/record.rs 'let good = plan.account_of_auth(fields.account_slot()) == Some(paid)' 'let good = plan.account_of_auth(fields.account_slot()).is_some()'
P WIRE-132 wire132-top src/record.rs '&& number <= MAX_PAYMENT_NUMBER' '&& number <= u16::MAX'
P WIRE-134 wire134-edge src/record.rs '&& number <= MAX_PAYMENT_NUMBER' '&& number < MAX_PAYMENT_NUMBER'
P LIMIT-004,LIMIT-007 limit004-slot src/record.rs 'plan.account_of_auth(slot).filter(|_| plan.request_limits)?;' 'plan.account_of_ledger(slot).filter(|_| plan.request_limits)?;'
P LIMIT-008 limit008-wide src/record.rs 'let requests = u16::try_from(amount).ok()?;' 'let requests = amount as u16;'
P LIMIT-005,LIMIT-009 limit005-zeros src/record.rs 'return all_zero(fields.payload()).then_some(Leg {' 'return all_zero(&fields.payload()[..63]).then_some(Leg {'
P LIMIT-010 limit010-low src/record.rs 'let requests = u16::try_from(amount).ok()?;' 'let requests = u16::try_from(amount).ok().filter(|&r| r > 1)?;'
P LIMIT-010 limit010-high src/record.rs 'let requests = u16::try_from(amount).ok()?;' 'let requests = u16::try_from(amount).ok().filter(|&r| r < u16::MAX)?;'

# ---- legs (legs.rs) ----
P WIRE-017 wire017-second src/legs.rs 'slot.write(12, merchant.to_le_bytes());' 'slot.write(12, (merchant ^ (second & 1)).to_le_bytes());'
P AUTH-042 auth042-bits src/legs.rs 'slot.0[0] |= 0b10;' 'slot.0[0] = 0b10;'
P AUTH-046 auth046-again src/legs.rs 'if slot.0[0] & 0b10 != 0 {
        return;
    }' 'if slot.0[0] & 0b10 != 0 && amount == 0 {
        return;
    }'
P AUTH-049 auth049-amount src/legs.rs 'let sum = window.wrapping_add(u64::from(amount)) & ((1 << sum_bits) - 1);' 'let sum = window.wrapping_add(u64::from(amount / 2)) & ((1 << sum_bits) - 1);'
P AUTH-050,INV-033 auth050-next src/legs.rs 'slot.write(38, number.wrapping_add(1).to_le_bytes());' 'slot.write(38, number.wrapping_add(2).to_le_bytes());'
P AUTH-052 auth052-egress src/legs.rs 'payment(&mut slot, leg.amount, number, plan.owed_numbers);
            false' 'payment(&mut slot, leg.amount, number, plan.owed_numbers);
            true'
P AUTH-053 auth053-equal src/legs.rs 'let owed_after = if number >= next {' 'let owed_after = if number > next || next == 0 {'
P AUTH-054 auth054-statements src/legs.rs 'fn payment(slot: &mut Slot, amount: u32, number: u16, owed_numbers: bool) {
' 'fn payment(slot: &mut Slot, amount: u32, number: u16, owed_numbers: bool) {
    if slot.read::<2>(24) == [0; 2] {
        return;
    }
'
P AUTH-055 auth055-owed src/legs.rs '.filter(|&number| number >= self.next || self.contains(number))' '.filter(|&number| number >= self.next)'
P AUTH-056,SETTLE-093 auth056-amount src/legs.rs 'let sum = window.wrapping_add(u64::from(amount)) & ((1 << sum_bits) - 1);' 'let sum = window.wrapping_add(if number >= next { u64::from(amount) } else { 0 }) & ((1 << sum_bits) - 1);'
P AUTH-057 auth057-bits src/legs.rs '        owed.without(number)' '        0'
P AUTH-073 auth073-repeat src/legs.rs '} else if owed.contains(number) {' '} else if owed.contains(number) || number.wrapping_add(1) == next {'
P AUTH-074 auth074-far src/legs.rs '    } else {
        return;
    };
    // The sum wraps' '    } else if u32::from(next) - u32::from(number) != 7 {
        return;
    } else {
        owed.bits
    };
    // The sum wraps'
P WIRE-148 wire148-shift src/legs.rs 'const OWED_SHIFT: u32 = 43;' 'const OWED_SHIFT: u32 = 42;'
P WIRE-149 wire149-bit src/legs.rs 'let k = u32::from(self.next).checked_sub(2 + u32::from(number))?;' 'let k = u32::from(self.next).checked_sub(1 + u32::from(number))?;'
P WIRE-126 wire126-width src/legs.rs 'let sum = window.wrapping_add(u64::from(amount)) & ((1 << sum_bits) - 1);' 'let sum = window.wrapping_add(u64::from(amount)) & ((1 << (sum_bits - 12)) - 1);'
P WIRE-114 wire114-leg src/legs.rs '    slot.write(20, second.to_le_bytes());
}' '    slot.write(20, second.to_le_bytes());
    slot.0[48] = 2;
}'
P SETTLE-065,WIRE-114 settle065-early src/legs.rs '    let [a, b, c, d, e, f, _, _] = (sum | owed_after << sum_bits).to_le_bytes();' '    let balance = i64::from_le_bytes(slot.read(0)) - i64::from(amount);
    slot.write(0, balance.to_le_bytes());
    let [a, b, c, d, e, f, _, _] = (sum | owed_after << sum_bits).to_le_bytes();'
P LIMIT-016 limit016-open src/legs.rs 'if slot.read(REQUEST_LIMIT) == [0; 2] {' 'if slot.read(REQUEST_LIMIT) == [0; 2] && slot.0[0] == 1 {'
P LIMIT-017,LIMIT-003 limit017-byte src/legs.rs '        slot.write(REQUEST_LIMIT, requests.to_le_bytes());' '        slot.write(REQUEST_LIMIT, requests.to_le_bytes());
        slot.0[46] = 1;'
P LIMIT-018,LIMIT-046 limit018-again src/legs.rs 'if slot.read(REQUEST_LIMIT) == [0; 2] {' 'if slot.read(REQUEST_LIMIT) != [0xFF; 2] {'
P LIMIT-019 limit019-egress src/legs.rs 'limit_set(&mut slot, requests);
            false' 'limit_set(&mut slot, requests);
            true'
P LIMIT-020 limit020-below src/legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let within = !plan.request_limits || u64::from(u16::from_le_bytes(slot.read(2))) > request || count_request(&mut slot, request);'
P LIMIT-020,LIMIT-027 limit027-taken src/legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let base = u64::from(u16::from_le_bytes(slot.read(2)));
            let taken = request >= base && request - base < 16 && u64::from_le_bytes(slot.read(16)) >> (4 * (request - base)) & 0xF != 0;
            let within = !plan.request_limits || taken || count_request(&mut slot, request);'
P LIMIT-020 limit020-beyond src/legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let within = !plan.request_limits || request >= u64::from(u16::from_le_bytes(slot.read(2))) + 16 || count_request(&mut slot, request);'
P LIMIT-021,LIMIT-043 limit021-unlimited src/legs.rs '    if request_limit == 0 {
        return true;
    }' '    if request_limit == 0 {
        slot.write(LIMIT_NEXT, ((request + 1) as u16).to_le_bytes());
        return true;
    }'
P LIMIT-022 limit022-overtaken src/legs.rs '    if request < u64::from(limit_next) {
        return false;
    }' '    if request < u64::from(limit_next) {
        return cycle_requests < request_limit;
    }'
P LIMIT-023,LIMIT-047 limit023-two src/legs.rs 'slot.write(CYCLE_REQUESTS, (cycle_requests + 1).to_le_bytes());' 'slot.write(CYCLE_REQUESTS, (cycle_requests + 2).to_le_bytes());'
P LIMIT-023 limit023-next src/legs.rs 'slot.write(LIMIT_NEXT, ((request + 1) as u16).to_le_bytes());
    if cycle_requests >= request_limit {' 'slot.write(LIMIT_NEXT, (request as u16).to_le_bytes());
    if cycle_requests >= request_limit {'
P LIMIT-024,LIMIT-044 limit024-full src/legs.rs '    if cycle_requests >= request_limit {
        return false;
    }' '    if cycle_requests > request_limit {
        return false;
    }'
P LIMIT-025 limit025-route src/legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let within = !plan.request_limits || !routed || count_request(&mut slot, request);'
P LIMIT-025 limit025-amount src/legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let within = !plan.request_limits || leg.amount == 1 || count_request(&mut slot, request);'
P LIMIT-026 limit026-back src/legs.rs 'let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));' 'let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));
    if code == DECLINED_NOT_OPEN || code == DECLINED_FUNDS {
        let counted = u16::from_le_bytes(slot.read(CYCLE_REQUESTS));
        slot.write(CYCLE_REQUESTS, counted.saturating_sub(1).to_le_bytes());
    }'
P LIMIT-028 limit028-funds-first src/legs.rs '    } else if !within {
        DECLINED_LIMIT
    } else if i128::from(amount) > open_to_buy - holds_window {
        DECLINED_FUNDS' '    } else if i128::from(amount) > open_to_buy - holds_window {
        DECLINED_FUNDS
    } else if !within {
        DECLINED_LIMIT'
P LIMIT-029,LIMIT-045 limit029-limit-first src/legs.rs '    } else if slot.0[0] != 1 {
        DECLINED_NOT_OPEN
    } else if !within {
        DECLINED_LIMIT' '    } else if !within {
        DECLINED_LIMIT
    } else if slot.0[0] != 1 {
        DECLINED_NOT_OPEN'
P LIMIT-029 limit029-route src/legs.rs '    if !routed {
        DECLINED_NO_ROUTE
    } else if slot.0[0] != 1 {' '    if !routed && within {
        DECLINED_NO_ROUTE
    } else if slot.0[0] != 1 {'
P LIMIT-030 limit030-holds src/legs.rs '} else if i128::from(amount) > open_to_buy - holds_window {' '} else if i128::from(amount) > open_to_buy {'
P LIMIT-031 limit031-equal src/legs.rs '} else if i128::from(amount) > open_to_buy - holds_window {' '} else if i128::from(amount) >= open_to_buy - holds_window {'
P LIMIT-033 limit033-holds src/legs.rs '        APPROVED => {
            let holds_window = u32::from_le_bytes(slot.read(28));
            slot.write(28, holds_window.wrapping_add(amount).to_le_bytes());
            true
        }' '        APPROVED | DECLINED_LIMIT => {
            let holds_window = u32::from_le_bytes(slot.read(28));
            slot.write(28, holds_window.wrapping_add(amount).to_le_bytes());
            code == APPROVED
        }'
P LIMIT-034 limit034-egress src/legs.rs 'STANDIN_APPROVED => true,' 'STANDIN_APPROVED | DECLINED_LIMIT => true,'
P LIMIT-035 limit035-drop src/legs.rs '    if decidable && log >> (4 * entry) & 0xF != 0 {
        return false;
    }' '    if decidable && log >> (4 * entry) & 0xF != 0 {
        slot.write(28, amount.to_le_bytes());
        return false;
    }'
P LIMIT-035 limit035-below src/legs.rs '    let Some(entry) = request.checked_sub(window_base) else {
        return false;
    };' '    let Some(entry) = request.checked_sub(window_base) else {
        slot.0[39] = 1;
        return false;
    };'

# ---- settlement (settle.rs) ----
P LIMIT-038 limit038-response src/settle.rs 'let response = if logged != 0 { logged } else { UNLOGGED };' 'let response = if logged != 0 && logged != 5 { logged } else { UNLOGGED };'
P LIMIT-039 limit039-first src/settle.rs '    if plan.request_limits {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);' '    if plan.request_limits && c > 0 {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);'
P LIMIT-039 limit039-limited src/settle.rs '    if plan.request_limits {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);' '    if plan.request_limits && t.u16(plan.auth(a), 40) == 0 {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);'
P LIMIT-040 limit040-next src/settle.rs '        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);' '        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);
        t.set_u16(plan.auth(a), 44, 0);'
P LIMIT-041 limit041-window src/settle.rs '    t.set_u16(auth, auth::WINDOW_BASE, next);' '    t.set_u16(auth, auth::WINDOW_BASE, next);
    if plan.request_limits {
        t.set_u16(auth, auth::CYCLE_REQUESTS, 0);
    }'
P LIMIT-015 limit015-statement src/settle.rs '    if plan.request_limits {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);' '    if plan.request_limits {
        t.set_u16(slot, 56, t.u16(plan.auth(a), auth::CYCLE_REQUESTS));
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);'
P SETTLE-017 settle017-less src/settle.rs 'if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) {' 'if recorded > u64::from(t.u32(auth, auth::HOLDS_WINDOW)) {'
P SETTLE-018 settle018-equal src/settle.rs 'if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) {' 'if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) || recorded > 0 {'
P SETTLE-017,SETTLE-018 settle017-next src/settle.rs 'if entry(i) == APPROVED && n < plan.approvals {' 'if entry(i) == APPROVED && n < plan.approvals.min(u64::from(next)) {'
P SETTLE-031,LIFE-028 settle031-again src/settle.rs 'if t.u8(slot, approval::STATE) == PENDING
        && legs & AUTH_RECORD_RECEIVED != 0' 'if matches!(t.u8(slot, approval::STATE), PENDING | CLEARED)
        && legs & AUTH_RECORD_RECEIVED != 0'
P SETTLE-036 settle036-part src/settle.rs '                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));
                t.set_u32(slot, approval::HOLD, 0);' '                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold.min(clearing_amount)));
                t.set_u32(slot, approval::HOLD, 0);'
P SETTLE-037 settle037-hold src/settle.rs '                t.set_u32(slot, approval::HOLD, 0);
                (CLEARED, over_cleared)' '                (CLEARED, over_cleared)'
P SETTLE-038 settle038-state src/settle.rs '                (CLEARED, over_cleared)' '                (OPEN, over_cleared)'
P SETTLE-039 settle039-one src/settle.rs 'let over_cleared = if clearing_amount > request_amount {' 'let over_cleared = if clearing_amount > request_amount.saturating_add(1) {'
P SETTLE-040 settle040-equal src/settle.rs 'let over_cleared = if clearing_amount > request_amount {' 'let over_cleared = if clearing_amount >= request_amount {'
P SETTLE-056 settle056-order src/settle.rs '                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));
                t.set_u32(slot, approval::HOLD, 0);' '                t.set_u32(slot, approval::HOLD, 0);
                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(t.u32(slot, approval::HOLD)));'
P SETTLE-046 settle046-twice src/settle.rs 'if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 {' 'if legs & CLEARING_RECEIVED != 0 {'
P SETTLE-047 settle047-second src/settle.rs 'let settled_s = ((timestamp_ns - open_ns) / NS_PER_SECOND) as u32;' 'let settled_s = ((timestamp_ns - start_ns) / NS_PER_SECOND) as u32;'
P SETTLE-049 settle049-legs src/settle.rs '        t.set_u32(slot, approval::POSTED, clearing_amount);' '        t.set_u32(slot, approval::POSTED, clearing_amount);
        t.set_u8(slot, approval::LEGS, legs | 8);'
P SETTLE-060,SETTLE-066 settle060-credit src/settle.rs 't.add_i64(ledger, ledger::POSTED_BALANCE, -credit);' 't.add_i64(ledger, ledger::POSTED_BALANCE, -credit.min(t.i64(ledger, ledger::POSTED_BALANCE).max(0)));'
P SETTLE-061,STMT-048,STMT-042 settle061-order src/settle.rs '        if plan.version_2 {
            credit_payments(&mut t, &plan, a);
        }
        close_days(&mut t, &plan, a, &closed_days, today);' '        close_days(&mut t, &plan, a, &closed_days, today);
        if plan.version_2 {
            credit_payments(&mut t, &plan, a);
        }'
P SETTLE-062,INV-032 settle062-stays src/settle.rs 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);' 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, stored);'
P SETTLE-063 settle063-next src/settle.rs 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);' 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);
    t.set_u16(ledger, 38, 0);'
P SETTLE-064 settle064-open src/settle.rs '        if plan.version_2 {
            credit_payments(&mut t, &plan, a);' '        if plan.version_2 && t.u8(plan.auth(a), auth::STATUS) == 1 {
            credit_payments(&mut t, &plan, a);'
P SETTLE-092 settle092-owed src/settle.rs 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);' 't.set_u48(ledger, ledger::PAYMENTS_WINDOW, 0);'
P SETTLE-069 settle069-never src/settle.rs '.any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0);' '.any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) > 60_000);'
P SETTLE-070 settle070-ever src/settle.rs 'let repeated = (current.saturating_sub(REPEAT_CYCLES)..current)' 'let repeated = (0..current)'
P SETTLE-071,INV-002 settle071-balance src/settle.rs 't.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));' 't.add_i64(ledger, ledger::POSTED_BALANCE, 0);'
P SETTLE-072 settle072-unpaid src/settle.rs 'let late_fee = amount.min(missed) as u16;' 'let late_fee = amount.min(missed.saturating_sub(t.i64(plan.ledger(a), ledger::CYCLE_PAYMENTS).max(0) as u32)) as u16;'
P SETTLE-073,STMT-046 settle073-equal src/settle.rs '&& t.i64(ledger, ledger::CYCLE_PAYMENTS) < minimum_due' '&& t.i64(ledger, ledger::CYCLE_PAYMENTS) <= minimum_due'
P SETTLE-074,STMT-047 settle074-later src/settle.rs 'if u64::from(t.u32(last, statement::DUE_DAY)) == day' 'if u64::from(t.u32(last, statement::DUE_DAY)) <= day'
P SETTLE-075,INV-037 settle075-paid src/settle.rs '    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);' '    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);
    if credit > 0 {
        t.set_u16(ledger, ledger::CYCLE_LATE_FEE, 0);
    }'
P SETTLE-076 settle076-purchase src/settle.rs 't.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));' 't.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));
    t.add_i64(ledger, ledger::CYCLE_PURCHASES, i64::from(late_fee));'
P SETTLE-091 settle091-flags src/settle.rs '.any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0);' '.any(|c| t.u8(plan.statement(a, c), statement::FLAGS) != 0);'
P SETTLE-050 settle050-holds src/settle.rs '        .wrapping_sub(t.i64(ledger, ledger::CONFIRMED_HOLDS));' '        .wrapping_sub(0);'
P SETTLE-050 settle050-closed src/settle.rs 'fn derive_open_to_buy(t: &mut Table, plan: &Plan, a: u64) {
    let (auth, ledger) = (plan.auth(a), plan.ledger(a));' 'fn derive_open_to_buy(t: &mut Table, plan: &Plan, a: u64) {
    let (auth, ledger) = (plan.auth(a), plan.ledger(a));
    if t.u8(auth, auth::STATUS) != 1 {
        return;
    }'
P SETTLE-066 settle066-bound src/settle.rs '        .wrapping_sub(t.i64(ledger, ledger::POSTED_BALANCE))' '        .wrapping_sub(t.i64(ledger, ledger::POSTED_BALANCE).max(0))'
P STMT-005 stmt005-last src/settle.rs 'if open && closed.day_of_month == cycle_day && cycles_closed < plan.cycles {' 'if open && closed.day_of_month == cycle_day && cycles_closed + 1 < plan.cycles {'
P STMT-005 stmt005-closed src/settle.rs 'if open && closed.day_of_month == cycle_day && cycles_closed < plan.cycles {' 'if closed.day_of_month == cycle_day && cycles_closed < plan.cycles {'
P STMT-008 stmt008-one-day src/settle.rs '    for closed in closed_days {
        if plan.version_2 {' '    for closed in closed_days.iter().rev().take(1) {
        if plan.version_2 {'
P STMT-015 stmt015-holds src/settle.rs '    t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0);
    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);' '    t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0);
    t.set_i64(ledger, ledger::CONFIRMED_HOLDS, 0);
    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);'
P STMT-020 stmt020-balance src/settle.rs 't.set_i64(slot, statement::NEW_BALANCE, new_balance);' 't.set_i64(slot, statement::NEW_BALANCE, new_balance.max(0));'
P STMT-027,INV-004 stmt027-purchases src/settle.rs '    t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0);
    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);' '    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);'
P STMT-036,STMT-043 stmt036-payments src/settle.rs 't.set_i64(slot, statement::PAYMENTS, payments);' 't.set_i64(slot, statement::PAYMENTS, payments / 2);'
P STMT-037 stmt037-zero src/settle.rs '        t.set_i64(ledger, ledger::CYCLE_PAYMENTS, 0);' '        t.add_i64(ledger, ledger::CYCLE_PAYMENTS, 0);'
P STMT-040,INV-031 stmt040-flags src/settle.rs 't.set_u8(slot, statement::FLAGS, if past_due { PAST_DUE } else { 0 });' 't.set_u8(slot, statement::FLAGS, 0);'
P WIRE-139 wire139-bit src/settle.rs '// Value of a statement'"'"'s `flags`.
const PAST_DUE: u8 = 1;' '// Value of a statement'"'"'s `flags`.
const PAST_DUE: u8 = 2;'
P STMT-041 stmt041-stays src/settle.rs '        t.set_u8(ledger, ledger::PAST_DUE, 0);' '        t.set_u8(ledger, ledger::PAST_DUE, u8::from(past_due));'
P STMT-044 stmt044-after src/settle.rs '        if plan.version_2 {
            credit_payments(&mut t, &plan, a);' '        if plan.version_2 && u64::from(t.u16(plan.ledger(a), ledger::CYCLES_CLOSED)) < plan.cycles {
            credit_payments(&mut t, &plan, a);'
P STMT-057,INV-036 stmt057-fee src/settle.rs 't.set_u16(slot, statement::LATE_FEE, late_fee);' 't.set_u16(slot, statement::LATE_FEE, late_fee / 2);'
P STMT-058,STMT-061 stmt058-stays src/settle.rs '        t.set_u16(ledger, ledger::CYCLE_LATE_FEE, 0);
    }
    if plan.version_2 {' '        t.set_u16(ledger, ledger::CYCLE_LATE_FEE, late_fee);
    }
    if plan.version_2 {'
P STMT-059,STMT-060,INV-030 stmt059-floor src/settle.rs 'let asked = (balance / 100 + i64::from(late_fee)).max(MINIMUM_FLOOR);' 'let asked = (balance / 100).max(MINIMUM_FLOOR) + i64::from(late_fee);'
P STMT-061 stmt061-order src/settle.rs '        if plan.version_2 {
            test_due_day(t, plan, a, closed.day);
        }
        let cycles_closed = u64::from(t.u16(plan.ledger(a), ledger::CYCLES_CLOSED));
        if open && closed.day_of_month == cycle_day && cycles_closed < plan.cycles {
            close_cycle(t, plan, a, cycle_day, closed.day, cut_day);
        }' '        let cycles_closed = u64::from(t.u16(plan.ledger(a), ledger::CYCLES_CLOSED));
        if open && closed.day_of_month == cycle_day && cycles_closed < plan.cycles {
            close_cycle(t, plan, a, cycle_day, closed.day, cut_day);
        }
        if plan.version_2 {
            test_due_day(t, plan, a, closed.day);
        }'
P STMT-049 stmt049-earlier src/settle.rs '    let Some(last) = plan.last_statement(a, cycles_closed) else {
        return;
    };
    let minimum_due' '    let Some(last) = plan.last_statement(a, cycles_closed.saturating_sub(1).max(1).min(cycles_closed)) else {
        return;
    };
    let minimum_due'
P STMT-062 stmt062-first src/settle.rs '    t.set_u16(ledger, ledger::CYCLE_LATE_FEE, late_fee);
    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));' '    t.set_u16(ledger, ledger::CYCLE_LATE_FEE, late_fee);
    if current == plan.cycles {
        t.set_u16(plan.statement(a, 0), statement::LATE_FEE, late_fee);
    }
    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));'
P STMT-045 stmt045-mark src/settle.rs '        t.set_u8(ledger, ledger::PAST_DUE, 1);' '        t.set_u8(ledger, ledger::PAST_DUE, 0);'
P STMT-050,INV-034 stmt050-paid src/settle.rs '    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);' '    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);
    if credit > 0 {
        t.set_u8(ledger, ledger::PAST_DUE, 0);
    }'
P STMT-052 stmt052-none src/settle.rs '    let Some(last) = plan.last_statement(a, cycles_closed) else {
        return;
    };
    let minimum_due' '    let Some(last) = plan.last_statement(a, cycles_closed) else {
        t.set_u8(ledger, ledger::PAST_DUE, 1);
        return;
    };
    let minimum_due'
P INV-003 inv003-previous src/settle.rs '        0 => 0,
        _ => t.i64(plan.statement(a, u64::from(c) - 1), statement::NEW_BALANCE),' '        _ => 0,'
P LIFE-007 life007-code src/settle.rs 'const EXPIRED: u8 = 4;' 'const EXPIRED: u8 = 5;'
P LIFE-008 life008-bit src/settle.rs 'const AFTER_END: u8 = 4;' 'const AFTER_END: u8 = 8;'
P LIFE-009,LIFE-010 life009-order src/settle.rs '            settle_approval(&mut t, slot, ledger, settled_s, plan.standin);
            if let Some(term_s) = term_s {
                expire(&mut t, slot, ledger, settled_s, term_s);
            }' '            if let Some(term_s) = term_s {
                expire(&mut t, slot, ledger, settled_s, term_s);
            }
            settle_approval(&mut t, slot, ledger, settled_s, plan.standin);'
P LIFE-011 life011-state src/settle.rs 't.set_u8(slot, approval::STATE, EXPIRED);' 't.set_u8(slot, approval::STATE, DECLINED);'
P LIFE-012,LIFE-020 life012-holds src/settle.rs '    let hold = t.u32(slot, approval::HOLD);
    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));' '    let hold = t.u32(slot, approval::HOLD);
    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold / 2));'
P LIFE-013 life013-hold src/settle.rs '    t.set_u32(slot, approval::HOLD, 0);
    t.set_u8(slot, approval::STATE, EXPIRED);' '    t.set_u8(slot, approval::STATE, EXPIRED);'
P LIFE-014,LIFE-032 life014-second src/settle.rs '    t.set_u32(slot, approval::SETTLED_S, now);' '    t.set_u32(slot, approval::SETTLED_S, confirmed_s);'
P LIFE-015 life015-flags src/settle.rs '    t.set_u8(slot, approval::STATE, EXPIRED);' '    t.set_u8(slot, approval::STATE, EXPIRED);
    t.set_u8(slot, approval::FLAGS, AFTER_END);'
P LIFE-016 life016-any-step src/settle.rs 'let term_s = plan.hold_term_s.filter(|_| closes_a_day);' 'let term_s = plan.hold_term_s;'
P LIFE-017 life017-early src/settle.rs '|| i64::from(now) - i64::from(confirmed_s) < term_s {' '|| i64::from(now) - i64::from(confirmed_s) < term_s - 86_400 {'
P LIFE-029 life029-late src/settle.rs '|| i64::from(now) - i64::from(confirmed_s) < term_s {' '|| i64::from(now) - i64::from(confirmed_s) <= term_s {'
P LIFE-018 life018-request src/settle.rs '    let confirmed_s = t.u32(slot, approval::SETTLED_S);' '    let confirmed_s = t.u32(slot, 8);'
P LIFE-019 life019-pending src/settle.rs '    if t.u8(slot, approval::STATE) != OPEN || ' '    if matches!(t.u8(slot, approval::STATE), CLEARED | DECLINED | EXPIRED) || '
P LIFE-021 life021-skip src/settle.rs 'if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 {' 'if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 && t.u8(slot, approval::STATE) != EXPIRED {'
P LIFE-022 life022-state src/settle.rs 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),' 'EXPIRED => (CLEARED, AFTER_END | over_cleared),'
P LIFE-023 life023-both src/settle.rs 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),' 'EXPIRED => (EXPIRED, AFTER_END),'
P LIFE-030 life030-mark src/settle.rs 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),' 'EXPIRED => (EXPIRED, over_cleared),'
P LIFE-024 life024-holds src/settle.rs 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),' 'EXPIRED => {
                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(request_amount));
                (EXPIRED, AFTER_END | over_cleared)
            }'
P LIFE-025,LIFE-033 life025-second src/settle.rs '    // Post. State and hold are read as the confirm rule left them.' '    t.set_u32(slot, approval::SETTLED_S, settled_s);
    // Post. State and hold are read as the confirm rule left them.'
P LIFE-026 life026-idle src/settle.rs '    t.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);' '    t.set_u48(ledger, ledger::PAYMENTS_WINDOW, owed);
    t.set_u8(ledger, 57, 1);'
P WIRE-106 wire106-clearing src/legs.rs '    slot.write(20, second.to_le_bytes());
}' '    slot.write(24, second.to_le_bytes());
}'
P STMT-020 stmt020-plus src/settle.rs 't.set_i64(slot, statement::NEW_BALANCE, new_balance);' 't.set_i64(slot, statement::NEW_BALANCE, new_balance + 1);'
P WIRE-102 wire102-world src/settle.rs 'pub const RECON_BREAKS: usize = 28; // u32' 'pub const RECON_BREAKS: usize = 32; // u32'
P WIRE-104 wire104-ledger src/settle.rs 'pub const PAST_DUE: usize = 56; // u8, version 2' 'pub const PAST_DUE: usize = 57; // u8, version 2'
P WIRE-105 wire105-statement src/settle.rs 'pub const CUT_DAY: usize = 28; // u32' 'pub const CUT_DAY: usize = 56; // u32'
P WIRE-106 wire106-approval src/settle.rs 'pub const POSTED: usize = 56; // u32' 'pub const POSTED: usize = 44; // u32'
P WIRE-023 wire023-narrow src/settle.rs '            t.add_i64(ledger, ledger::CONFIRMED_HOLDS, i64::from(request_amount));' '            let held = t.i64(ledger, ledger::CONFIRMED_HOLDS) + i64::from(request_amount);
            t.set_i64(ledger, ledger::CONFIRMED_HOLDS, i64::from(held as i32));'
P WIRE-023 wire023-balance src/settle.rs '        t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(clearing_amount));' '        let balance = t.i64(ledger, ledger::POSTED_BALANCE) + i64::from(clearing_amount);
        t.set_i64(ledger, ledger::POSTED_BALANCE, i64::from(balance as i32));'
P PROOF-1067 proof1067-minimum src/settle.rs 'u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))' 'u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE)) - u32::from(u16::from_le_bytes(read(table, slot, statement::LATE_FEE)))'

# ---- STANDIN-025 and the relations at a barrier ----
P STANDIN-025 standin025-crc src/lib.rs 'covered[40..44].fill(0);' 'covered[40..43].fill(0);'
P STANDIN-025 standin025-encoder tests/standin_cases/mod.rs '    put(&mut record, 78, &issuer.to_le_bytes());
    sealed(record)' '    let issuer = if kind == ADVICE { 0 } else { issuer };
    put(&mut record, 78, &issuer.to_le_bytes());
    sealed(record)'
P STANDIN-076 standin076-every-step src/settle.rs 'if plan.standin && closes_a_day {' 'if plan.standin {'
P STANDIN-076 standin076-sum src/legs.rs '&& sum + amount <= limits.day_sum' '&& sum <= limits.day_sum'
P STANDIN-076 standin076-amount src/legs.rs '&& amount <= limits.max_amount' '&& amount <= limits.max_amount + 1'
P STANDIN-077 standin077-equal src/legs.rs 'let late = self.answer_ms > limits.timer_ms;' 'let late = self.answer_ms >= limits.timer_ms;'
P STANDIN-078 standin078-sum src/legs.rs 'slot.write(STANDIN_SUM, ((sum + amount) as u32).to_le_bytes());' 'slot.write(STANDIN_SUM, ((sum + amount - 1) as u32).to_le_bytes());'
P STANDIN-079 standin079-unadvised src/settle.rs 'let waits = of_the_network && !advised;' 'let waits = false;'
P STANDIN-080 standin080-declined src/settle.rs 'if response == APPROVED || of_the_network {' 'if response == APPROVED {'
P STANDIN-081 standin081-both src/settle.rs '_ => (CLEARED, NO_APPROVAL),' '_ => (CLEARED, NO_APPROVAL | over_cleared),'
P STANDIN-082 standin082-waits src/settle.rs 'let waits = of_the_network && !advised;' 'let waits = of_the_network;'
P STANDIN-083 standin083-egress src/legs.rs 'STANDIN_APPROVED => true,' 'STANDIN_APPROVED => false,'
P STANDIN-084 standin084-flag src/settle.rs 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),' 'EXPIRED => (EXPIRED, AFTER_END | over_cleared | NO_APPROVAL),'
P STANDIN-085 standin085-flag src/settle.rs '                (CLEARED, over_cleared)' '                (CLEARED, over_cleared | NO_APPROVAL)'
mv "$out/lines.tsv.new" "$out/lines.tsv"
