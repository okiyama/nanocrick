#!/bin/bash
# The inspector's plants for O6 (oracle lane of rules version 6), head eddd4645.
# Each plant: an id of the inspector's own, the MARKS.txt ids of the lines it breaks, the file, and
# one replacement that must match exactly once. Sourced by plants-build.sh, which defines `mk`.
L=gym/card-year/oracle/src/legs.rs
S=gym/card-year/oracle/src/settle.rs
P=gym/card-year/oracle/src/plan.rs
R=gym/card-year/oracle/src/record.rs
B=gym/card-year/oracle/src/lib.rs

# ---------------- the stand-in lines ----------------
mk I01 "STANDIN-033 STANDIN-031" $L <<'EOF'
let late = self.answer_ms > limits.timer_ms;
====
let late = self.answer_ms > limits.timer_ms.saturating_add(1);
EOF
mk I02 "STANDIN-035" $L <<'EOF'
let approved = request >= u64::from(network_next)
====
let approved = request + 1 >= u64::from(network_next)
EOF
mk I03 "STANDIN-036" $L <<'EOF'
&& amount <= limits.max_amount
====
&& amount <= limits.max_amount.max(limits.day_sum)
EOF
mk I04 "STANDIN-037 RULES-STANDIN-076" $L <<'EOF'
&& sum + amount <= limits.day_sum
====
&& sum < limits.day_sum
EOF
mk I05 "STANDIN-038" $L <<'EOF'
&& count + 1 <= limits.day_count;
====
&& count + 1 <= limits.day_count.max(1);
EOF
mk I06 "STANDIN-039" $L <<'EOF'
&& count + 1 <= limits.day_count;
====
&& count + 1 < limits.day_count;
EOF
mk I07 "STANDIN-040 STANDIN-074" $L <<'EOF'
slot.0[STANDIN_COUNT] = (count + 1) as u8;
====
slot.0[STANDIN_COUNT] = (count + 1 + u64::from(count == 2)) as u8;
EOF
mk I08 "STANDIN-041" $L <<'EOF'
            if !approved {
                return STANDIN_DECLINED;
====
            if !approved {
                slot.write(STANDIN_SUM, ((sum + 1) as u32).to_le_bytes());
                return STANDIN_DECLINED;
EOF
mk I09 "STANDIN-042 STANDIN-073" $L <<'EOF'
let seen = network_next.max((request + 1) as u16);
====
let seen = if routed { network_next.max((request + 1) as u16) } else { network_next };
EOF
mk I10 "STANDIN-030" $L <<'EOF'
let late = self.answer_ms > limits.timer_ms;
====
let late = self.answer_ms > limits.timer_ms;
        if !routed && late { slot.0[STANDIN_COUNT] = slot.0[STANDIN_COUNT].wrapping_add(1); }
EOF
mk I11 "STANDIN-044" $L <<'EOF'
let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));
====
let code = match of_the_network { Some(STANDIN_DECLINED) if !within => DECLINED_LIMIT, Some(code) => code, None => response_code(slot, amount, routed, within) };
EOF
mk I12 "STANDIN-043 STANDIN-045" $L <<'EOF'
let within = !plan.request_limits || count_request(&mut slot, request);
====
let within = !plan.request_limits || (!routed && plan.standin.is_some_and(|s| answer_ms > s.timer_ms)) || count_request(&mut slot, request);
EOF
mk I13 "STANDIN-049" $L <<'EOF'
        STANDIN_APPROVED => true,
        _ => false,
====
        STANDIN_APPROVED => true,
        STANDIN_DECLINED => { let h = u32::from_le_bytes(slot.read(28)); slot.write(28, h.wrapping_add(amount).to_le_bytes()); false }
        _ => false,
EOF
mk I14 "STANDIN-052" $L <<'EOF'
    if !decidable {
        return false;
    }
====
    if !decidable {
        return of_the_network == Some(STANDIN_APPROVED);
    }
EOF
mk I15 "STANDIN-051" $L <<'EOF'
    let Some(entry) = request.checked_sub(window_base) else {
        return false;
    };
====
    let Some(entry) = request.checked_sub(window_base) else {
        if network.is_some() { slot.0[STANDIN_COUNT] = slot.0[STANDIN_COUNT].wrapping_add(1); }
        return false;
    };
EOF
mk I16 "STANDIN-054 STANDIN-055" $L <<'EOF'
    slot.0[0] |= ADVICE_RECEIVED;
====
    if slot.0[48] == 0 { slot.0[0] |= ADVICE_RECEIVED; }
EOF
mk I17 "STANDIN-062 STANDIN-058" $S <<'EOF'
        && legs & AUTH_RECORD_RECEIVED != 0
        && response != 0
====
        && (legs & AUTH_RECORD_RECEIVED != 0 || of_the_network && advised)
        && response != 0
EOF
mk I18 "STANDIN-059 STANDIN-060" $S <<'EOF'
t.set_u32(slot, approval::HOLD, request_amount);
====
t.set_u32(slot, approval::HOLD, if of_the_network && legs & CLEARING_RECEIVED != 0 { t.u32(slot, approval::CLEARING_AMOUNT) } else { request_amount });
EOF
mk I19 "STANDIN-061" $S <<'EOF'
            t.set_u8(slot, approval::STATE, DECLINED);
        }
        t.set_u32(slot, approval::SETTLED_S, settled_s);
====
            t.set_u8(slot, approval::STATE, DECLINED);
        }
        if !of_the_network { t.set_u32(slot, approval::SETTLED_S, settled_s); }
EOF
mk I20 "STANDIN-063" $S <<'EOF'
let waits = of_the_network && !advised;
====
let waits = (of_the_network && !advised) || (standin && response == 7 && advised);
EOF
mk I21 "STANDIN-065 RULES-STANDIN-085" $S <<'EOF'
_ => (CLEARED, NO_APPROVAL),
====
_ => (CLEARED, NO_APPROVAL | if of_the_network { over_cleared } else { 0 }),
EOF
mk I22 "STANDIN-066" $S <<'EOF'
    // Post. State and hold are read as the confirm rule left them.
====
    if of_the_network && advised && t.u8(slot, approval::STATE) == CLEARED { let f = t.u8(slot, approval::FLAGS); t.set_u8(slot, approval::FLAGS, f & !NO_APPROVAL); }
EOF
mk I23 "STANDIN-067" $S <<'EOF'
i64::from(now) - i64::from(confirmed_s) < term_s {
====
i64::from(now) - i64::from(confirmed_s) < term_s * (if t.u8(slot, approval::RESPONSE) == STANDIN_APPROVED { 2 } else { 1 }) {
EOF
mk I24 "STANDIN-068" $S <<'EOF'
if plan.standin && closes_a_day {
====
if plan.standin && closed_days.len() == 1 {
EOF
mk I25 "STANDIN-069" $S <<'EOF'
        t.add_u32(WORLD, world::TICKS_IGNORED, 1);
====
        t.add_u32(WORLD, world::TICKS_IGNORED, 1);
        if plan.standin { for a in 0..plan.accounts { reset_the_network(&mut t, &plan, a); } }
EOF
mk I26 "STANDIN-070" $S <<'EOF'
    t.set_u32(auth, auth::STANDIN_SUM, 0);
====
    t.set_u32(auth, auth::STANDIN_SUM, 0);
    if t.u8(auth, auth::STATUS) == 0 { t.set_u16(auth, 36, 0); }
EOF
mk I27 "STANDIN-012 STANDIN-017" $R <<'EOF'
if owner != account || !all_zero(&fields.payload()[zero_from..]) {
====
if owner != account || !all_zero(&fields.payload()[zero_from..63 + usize::from(plan.standin.is_none())]) {
EOF
mk I28 "STANDIN-023" $R <<'EOF'
7 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),
====
7 if plan.standin.is_some() && fields.mcc() != 0 => (fields.approval_slot(), Kind::Advice),
EOF
mk I29 "STANDIN-013 STANDIN-014" $R <<'EOF'
if owner != account || !all_zero(&fields.payload()[zero_from..]) {
====
if owner != account || !all_zero(&fields.payload()[zero_from..]) || (category == 3 && answer_time && fields.answer_ms() == u32::MAX) {
EOF
mk I30 "STANDIN-008 PROOF-1355" $P <<'EOF'
        let standin = if params.rules_version >= 6 {
====
        if params.rules_version == 4 && params.standin_day_count > 255 {
            return Err("STANDIN_DAY_COUNT is outside 0 ..= 255".to_string());
        }
        let standin = if params.rules_version >= 6 {
EOF
mk I31 "STANDIN-005" $P <<'EOF'
            Some(StandIn {
====
            if params.standin_max_amount > params.standin_day_sum {
                return Err("STANDIN_MAX_AMOUNT is above STANDIN_DAY_SUM".to_string());
            }
            Some(StandIn {
EOF
mk I32 "STANDIN-071 RULES-SETTLE-017 RULES-SETTLE-018" $S <<'EOF'
    if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) {
====
    if recorded != u64::from(t.u32(auth, auth::HOLDS_WINDOW)) && !(0..LOG_ENTRIES).any(|i| entry(i) == STANDIN_APPROVED) {
EOF
mk I33 "STANDIN-047 STANDIN-053 RULES-STANDIN-078 RULES-STANDIN-083" $L <<'EOF'
        STANDIN_APPROVED => true,
====
        STANDIN_APPROVED => amount % 7 != 0,
EOF
mk I34 "RULES-STANDIN-077 STANDIN-031" $L <<'EOF'
let late = self.answer_ms > limits.timer_ms;
====
let late = self.answer_ms > limits.timer_ms || (limits.day_count > 0 && u64::from(slot.0[STANDIN_COUNT]) >= limits.day_count);
EOF
mk I35 "RULES-STANDIN-080 STANDIN-058" $S <<'EOF'
if response == APPROVED || of_the_network {
====
if response == APPROVED || (of_the_network && request_amount < 20_000) {
EOF
mk I36 "RULES-STANDIN-084 STANDIN-067" $S <<'EOF'
    t.set_u32(slot, approval::HOLD, 0);
    t.set_u8(slot, approval::STATE, EXPIRED);
====
    if t.u8(slot, approval::RESPONSE) != STANDIN_APPROVED { t.set_u32(slot, approval::HOLD, 0); }
    t.set_u8(slot, approval::STATE, EXPIRED);
EOF
mk I37 "RULES-STANDIN-082 STANDIN-063" $S <<'EOF'
let waits = of_the_network && !advised;
====
let waits = (of_the_network && !advised) || (standin && response == 5);
EOF
mk I38 "RULES-STANDIN-083" $L <<'EOF'
            slot.write(28, holds_window.wrapping_add(amount).to_le_bytes());
            true
====
            slot.write(28, holds_window.wrapping_add(amount).to_le_bytes());
            network.is_none() || slot.read::<2>(REQUEST_LIMIT) == [0; 2]
EOF
mk I39 "RULES-STANDIN-079 STANDIN-064" $S <<'EOF'
            t.set_u8(slot, approval::STATE, DECLINED);
====
            t.set_u8(slot, approval::STATE, DECLINED); if standin { t.set_u32(slot, approval::HOLD, 1); }
EOF

# ---------------- the proof lines ----------------
mk I41 "PROOF-1354 STANDIN-003" $P <<'EOF'
("STANDIN_DAY_SUM", params.standin_day_sum, 99_999_999),
====
("STANDIN_MAX_AMOUNT", params.standin_day_sum, 99_999_999),
EOF
mk I42 "PROOF-597 RULES-WIRE-124" $P <<'EOF'
if !(1..=6).contains(&params.rules_version) {
====
if !(1..=6).contains(&params.rules_version) && params.rules_version != 20 {
EOF
mk I43 "PROOF-1377" $B <<'EOF'
model.table.copy_from_slice(slots);
====
model.table[64..].copy_from_slice(&slots[64..]);
EOF
mk I44 "PROOF-1377" $B <<'EOF'
model.last_checkpoint = epoch;
====
model.last_checkpoint = epoch.saturating_sub(1);
EOF
mk I45 "PROOF-1353 STANDIN-031" $P <<'EOF'
timer_ms: params.standin_timer_ms,
====
timer_ms: 2_000,
EOF
mk I46 "PROOF-1065" $P <<'EOF'
            let amounts = [
                ("LATE_FEE_FIRST", params.late_fee_first),
                ("LATE_FEE_REPEAT", params.late_fee_repeat),
            ];
====
            let amounts = if params.rules_version >= 6 {
                [("LATE_FEE_REPEAT", params.late_fee_repeat), ("LATE_FEE_FIRST", params.late_fee_first)]
            } else {
                [("LATE_FEE_FIRST", params.late_fee_first), ("LATE_FEE_REPEAT", params.late_fee_repeat)]
            };
EOF
mk I47 "PROOF-1205 RULES-LIFE-001" $P <<'EOF'
if params.rules_version >= 4 && !(1..=3_660).contains(&params.hold_days) {
====
if params.rules_version >= 4 && !(1..=3_660 + u32::from(params.rules_version >= 6)).contains(&params.hold_days) {
EOF
mk I48 "PROOF-1067" $S <<'EOF'
            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE))
====
            u32::from_le_bytes(read(table, slot, statement::MINIMUM_DUE)).saturating_sub(if plan.standin { u32::from(u16::from_le_bytes(read(table, slot, statement::LATE_FEE))) } else { 0 })
EOF
mk I49 "PROOF-206" $P <<'EOF'
            if value < 1 || value > largest {
====
            if value < 1 || value > largest || (params.rules_version >= 6 && name == "N" && value == largest) {
EOF
mk I50 "PROOF-207" $P <<'EOF'
                return Err(format!("{name} is {value}, outside 1 ..= {largest}"));
====
                let name = if params.rules_version >= 6 && name == "START_DAY" { "DAYS" } else { name };
                return Err(format!("{name} is {value}, outside 1 ..= {largest}"));
EOF

# ---------------- lines of versions 1 to 5, broken at version 6 alone ----------------
mk I51 "RULES-WIRE-141" $P <<'EOF'
                if value > 65_535 {
====
                if value > 65_535 && !(params.rules_version >= 6 && name == "LATE_FEE_FIRST") {
EOF
mk I52 "RULES-SETTLE-070" $S <<'EOF'
let repeated = (current.saturating_sub(REPEAT_CYCLES)..current)
====
let repeated = (current.saturating_sub(if plan.standin { 5 } else { REPEAT_CYCLES })..current)
EOF
mk I53 "RULES-STMT-059 RULES-INV-030" $S <<'EOF'
            minimum_due(new_balance, late_fee),
====
            minimum_due(new_balance, if plan.standin { 0 } else { late_fee }),
EOF
mk I54 "RULES-LIFE-017 RULES-LIFE-011" $S <<'EOF'
let term_s = plan.hold_term_s.filter(|_| closes_a_day);
====
let term_s = plan.hold_term_s.filter(|_| closes_a_day).map(|t| t - i64::from(plan.standin));
EOF
mk I55 "RULES-LIFE-016" $S <<'EOF'
let term_s = plan.hold_term_s.filter(|_| closes_a_day);
====
let term_s = plan.hold_term_s.filter(|_| closes_a_day || plan.standin);
EOF
mk I56 "RULES-LIMIT-039" $S <<'EOF'
    if plan.request_limits {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);
====
    if plan.request_limits && !plan.standin {
        t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);
EOF
mk I57 "RULES-LIMIT-029 RULES-LIMIT-028" $L <<'EOF'
let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));
====
let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));
    let code = if network.is_some() && code == DECLINED_NOT_OPEN && !within { DECLINED_LIMIT } else { code };
EOF
mk I58 "RULES-SETTLE-050" $S <<'EOF'
        .wrapping_sub(t.i64(ledger, ledger::CONFIRMED_HOLDS));
====
        .wrapping_sub(if plan.standin { 0 } else { t.i64(ledger, ledger::CONFIRMED_HOLDS) });
EOF
mk I59 "RULES-SETTLE-040 RULES-STANDIN-081" $S <<'EOF'
let over_cleared = if clearing_amount > request_amount {
====
let over_cleared = if u64::from(clearing_amount) + u64::from(standin) > u64::from(request_amount) {
EOF
mk I60 "RULES-SETTLE-061" $S <<'EOF'
    t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit);
====
    if !plan.standin { t.add_i64(ledger, ledger::CYCLE_PAYMENTS, credit); }
EOF
mk I61 "RULES-WIRE-131 RULES-WIRE-130" $R <<'EOF'
            && number <= MAX_PAYMENT_NUMBER
====
            && (number <= MAX_PAYMENT_NUMBER || plan.standin.is_some())
EOF
mk I62 "RULES-AUTH-046" $L <<'EOF'
        Kind::Clearing { second } => {
            clearing(&mut slot, leg.amount, second);
====
        Kind::Clearing { second } => {
            if plan.standin.is_some() { slot.0[0] &= !0b10; }
            clearing(&mut slot, leg.amount, second);
EOF
mk I63 "RULES-STMT-045 RULES-STMT-046" $S <<'EOF'
        && t.i64(ledger, ledger::CYCLE_PAYMENTS) < minimum_due
====
        && t.i64(ledger, ledger::CYCLE_PAYMENTS) < minimum_due + i64::from(plan.standin)
EOF
mk I64 "RULES-LIFE-009 RULES-SETTLE-061" $S <<'EOF'
        if plan.version_2 {
            credit_payments(&mut t, &plan, a);
        }
        close_days(&mut t, &plan, a, &closed_days, today);
====
        if plan.standin { close_days(&mut t, &plan, a, &closed_days, today); }
        if plan.version_2 {
            credit_payments(&mut t, &plan, a);
        }
        if !plan.standin { close_days(&mut t, &plan, a, &closed_days, today); }
EOF
