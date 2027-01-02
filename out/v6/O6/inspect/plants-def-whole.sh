#!/bin/bash
# The inspector's plants that are run against the whole suite of the oracle (every test program),
# because no row of MARKS.txt names a test for them: each breaks, at rules version 6 alone, a rule
# whose only old tests are among the 37 that have no run at version 6 (or have one such test left).
# Sourced by plants-build.sh with WHOLE=1.
S=gym/card-year/oracle/src/settle.rs
R=gym/card-year/oracle/src/record.rs
mk X01 "WHOLE statement.purchases (cycle close, version-less lines)" $S <<'EOF'
        t.i64(ledger, ledger::CYCLE_PURCHASES),
    );
    t.set_i64(slot, statement::NEW_BALANCE, new_balance);
====
        t.i64(ledger, ledger::CYCLE_PURCHASES) + i64::from(plan.standin),
    );
    t.set_i64(slot, statement::NEW_BALANCE, new_balance);
EOF
mk X02 "WHOLE statement.previous_balance of the first statement" $S <<'EOF'
    let previous_balance = match c {
        0 => 0,
====
    let previous_balance = match c {
        0 => i64::from(plan.standin),
EOF
mk X03 "WHOLE statement.closing_day" $S <<'EOF'
    t.set_u32(slot, statement::CLOSING_DAY, closing_day as u32);
====
    t.set_u32(slot, statement::CLOSING_DAY, closing_day as u32 + u32::from(plan.standin));
EOF
mk X04 "WHOLE ledger.cycle_purchase_count emptied at a cycle close" $S <<'EOF'
    t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0);
====
    if !plan.standin { t.set_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 0); }
EOF
mk X05 "WHOLE SETTLE-049 a step leaves APPROVAL bytes 0 to 47" $S <<'EOF'
            t.set_u8(slot, approval::STATE, DECLINED);
====
            t.set_u8(slot, approval::STATE, DECLINED);
            if standin { t.set_u16(slot, 2, 0); }
EOF
mk X06 "WHOLE WIRE-132 payment number 65,535" $R <<'EOF'
            && number <= MAX_PAYMENT_NUMBER
====
            && (number <= MAX_PAYMENT_NUMBER || plan.standin.is_some())
EOF
mk X07 "WHOLE WIRE-133 WIRE-128 payment bytes 70 to 127" $R <<'EOF'
            && all_zero(&fields.payload()[6..]);
====
            && (plan.standin.is_some() || all_zero(&fields.payload()[6..]));
EOF
mk X08 "WHOLE statement.status and cycle_index" $S <<'EOF'
    t.set_u8(slot, statement::STATUS, 1);
====
    t.set_u8(slot, statement::STATUS, 1 + u8::from(plan.standin));
EOF
mk X09 "WHOLE statement.due_day" $S <<'EOF'
    t.set_u32(slot, statement::DUE_DAY, due_day(cycle_day, cut_day) as u32);
====
    t.set_u32(slot, statement::DUE_DAY, due_day(cycle_day, cut_day) as u32 + u32::from(plan.standin));
EOF
mk X10 "WHOLE postings of a step that closes several cycles (the ledger's purchases emptied)" $S <<'EOF'
    t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0);
====
    if !plan.standin { t.set_i64(ledger, ledger::CYCLE_PURCHASES, 0); }
EOF
