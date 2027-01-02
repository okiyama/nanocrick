#!/bin/bash
# plants.sh WORKTREE [NAME...] : one deliberate defect at a time in the oracle of rules version 6.
# For each plant it changes one place of gym/card-year/oracle/src in the working tree, builds the test
# programs `standin` and `standin_lines` (compiling is free), copies the two programs to
# WORKTREE/target/plants/NAME/ and puts the source back. Nothing is run here: run-built.sh runs the
# programs in a slot and writes logs/plants/NAME.log and logs/plants.txt. No plant is ever committed:
# it keeps a copy of the sources as it found them and puts them back after each plant and at its end.
# A plant names the line (or lines) of stand-in-specs.md or proof-specs.md that it breaks.
W=${1:?worktree}; shift; only=" $* "
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR="$W/target/pb"
src="$W/gym/card-year/oracle/src"
cd "$W" || exit 2
keep="$W/target/plants-keep"; rm -rf "$keep"; cp -a "$src" "$keep"
out="$W/target/plants"; mkdir -p "$out"; rm -f "$out/READY"
restore() { cp -a "$keep/." "$src/"; }
trap restore EXIT

plant() { # NAME FILE OLD NEW
  local name=$1 file=$2
  [ "$only" != "  " ] && [[ "$only" != *" $name "* ]] && return
  OLD="$3" NEW="$4" perl -0pi -e '$n += s/\Q$ENV{OLD}\E/$ENV{NEW}/g; END { $? = ($n == 1 ? 0 : 3) }' "$src/$file"
  if [ $? -ne 0 ]; then echo "$name: the place is not in $file exactly once"; restore; return; fi
  rm -rf "$out/$name"; mkdir -p "$out/$name"
  if cargo test -p nc-gym-card-oracle --no-run --test standin --test standin_lines > "$out/$name/build.log" 2>&1; then
    for t in standin standin_lines; do
      exe=$(grep -o "Executable tests/$t.rs (.*)" "$out/$name/build.log" | sed 's/.*(\(.*\))/\1/')
      cp "$W/$exe" "$out/$name/$t" 2>/dev/null || cp "$exe" "$out/$name/$t"
    done
    diff -r "$keep" "$src" > "$out/$name/plant.diff"
    echo "$name: built"
  else
    echo "$name: does not build (see $out/$name/build.log)"
  fi
  restore
}

# ---- run parameters (plan.rs) ----
plant STANDIN-001 plan.rs '("STANDIN_TIMER_MS", params.standin_timer_ms, 4_294_967_294)' '("STANDIN_TIMER_MS", params.standin_timer_ms, 4_294_967_295)'
plant STANDIN-002 plan.rs '("STANDIN_MAX_AMOUNT", params.standin_max_amount, 99_999_999)' '("STANDIN_MAX_AMOUNT", params.standin_max_amount, 100_000_000)'
plant STANDIN-003 plan.rs '("STANDIN_DAY_SUM", params.standin_day_sum, 99_999_999)' '("STANDIN_DAY_SUM", params.standin_day_sum, 100_000_000)'
plant STANDIN-004 plan.rs '("STANDIN_DAY_COUNT", params.standin_day_count, 255)' '("STANDIN_DAY_COUNT", params.standin_day_count, 256)'
# 005: a set of values within every range is refused (a limit of 0).
plant STANDIN-005 plan.rs 'if value > largest {' 'if value > largest || value == 0 {'
plant STANDIN-008_PROOF-1355 plan.rs 'let standin = if params.rules_version >= 6 {' 'let standin = if params.rules_version >= 5 {'
plant PROOF-1353 plan.rs 'return Err(format!("{name} is {value}, outside 0 ..= {largest}"));' 'return Err(format!("a stand-in parameter is {value}, outside 0 ..= {largest}"));'
plant PROOF-1354 plan.rs '            for (name, value, largest) in ranges {' '            for (name, value, largest) in ranges.into_iter().rev() {'
plant PROOF-597 plan.rs 'if !(1..=6).contains(&params.rules_version) {' 'if !(1..=7).contains(&params.rules_version) {'

# ---- records (record.rs) ----
plant STANDIN-011 record.rs 'unsigned(self.0, 80, 4) as u32' 'unsigned(self.0, 80, 2) as u32'
plant STANDIN-012 record.rs 'let zero_from = if answer_time { 20 } else { 16 };' 'let zero_from = if answer_time { 24 } else { 16 };'
plant STANDIN-013 record.rs 'if owner != account || !all_zero(&fields.payload()[zero_from..]) {' 'if owner != account || !all_zero(&fields.payload()[zero_from..]) || (answer_time && fields.answer_ms() == u32::MAX) {'
plant STANDIN-014 record.rs 'let answer_time = plan.standin.is_some() && matches!(category, 2 | 3);' 'let answer_time = plan.standin.is_some() && matches!(category, 2);'
plant STANDIN-015 record.rs '7 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),' '8 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),'
plant STANDIN-016_017-advice record.rs 'let answer_time = plan.standin.is_some() && matches!(category, 2 | 3);' 'let answer_time = plan.standin.is_some() && matches!(category, 2 | 3 | 7);'
plant STANDIN-016_017-clearing record.rs 'let answer_time = plan.standin.is_some() && matches!(category, 2 | 3);' 'let answer_time = plan.standin.is_some() && matches!(category, 2 | 3 | 4);'
plant STANDIN-018 record.rs '7 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),' '7.. if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),'
# 019, 022: the advice goes to its `domain_id` unchecked against `approval_slot`.
plant STANDIN-019_022 record.rs '7 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),' '7 if plan.standin.is_some() => (slot, Kind::Advice),'
# 020, 021: the account of an advice is not compared.
plant STANDIN-020_021 record.rs 'if owner != account || !all_zero(&fields.payload()[zero_from..]) {' 'if (owner != account && category != 7) || !all_zero(&fields.payload()[zero_from..]) {'
# 023: an advice with another issuer than 1 is refused.
plant STANDIN-023 record.rs 'if owner != account || !all_zero(&fields.payload()[zero_from..]) {' 'if owner != account || !all_zero(&fields.payload()[zero_from..]) || (category == 7 && fields.issuer() != 1) {'
# 024: the advice lands on the account slot.
plant STANDIN-024 record.rs '7 if plan.standin.is_some() => (fields.approval_slot(), Kind::Advice),' '7 if plan.standin.is_some() => (fields.approval_slot() ^ 1, Kind::Advice),'

# ---- the request (legs.rs) ----
# 026: the counter of the network at another byte.
plant STANDIN-026 legs.rs 'const STANDIN_COUNT: usize = 38; // u8' 'const STANDIN_COUNT: usize = 39; // u8'
plant STANDIN-027_054 legs.rs 'const ADVICE_RECEIVED: u8 = 0b100;' 'const ADVICE_RECEIVED: u8 = 0b1000;'
plant STANDIN-028 legs.rs 'const STANDIN_DECLINED: u64 = 7;' 'const STANDIN_DECLINED: u64 = 8;'
plant STANDIN-030 legs.rs 'let answer = (routed && late).then(|| {' 'let answer = late.then(|| {'
plant STANDIN-031 legs.rs 'let late = self.answer_ms > limits.timer_ms;' 'let late = self.answer_ms >= limits.timer_ms;'
# 032: an answer in time is counted.
plant STANDIN-032 legs.rs '        let seen = network_next.max((request + 1) as u16);' '        if answer.is_none() && routed { slot.0[STANDIN_COUNT] = slot.0[STANDIN_COUNT].wrapping_add(1); }
        let seen = network_next.max((request + 1) as u16);'
# 033: the issuer decides although the network answered, when the network declines.
plant STANDIN-033 legs.rs 'let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));' 'let code = of_the_network.filter(|&code| code == STANDIN_APPROVED).unwrap_or_else(|| response_code(slot, amount, routed, within));'
# 034: the network looks at the status of the account.
plant STANDIN-034 legs.rs '            let approved = request >= u64::from(network_next)' '            let approved = slot.0[0] == 1 && request >= u64::from(network_next)'
plant STANDIN-035 legs.rs '            let approved = request >= u64::from(network_next)
                && amount' '            let approved = amount'
plant STANDIN-036 legs.rs '&& amount <= limits.max_amount' '&& amount <= limits.max_amount + 1'
plant STANDIN-037 legs.rs '&& sum + amount <= limits.day_sum' '&& sum + amount <= limits.day_sum + 1'
plant STANDIN-037-exact legs.rs '&& sum + amount <= limits.day_sum' '&& u64::from((sum as u32).wrapping_add(amount as u32)) <= limits.day_sum'
plant STANDIN-038 legs.rs '&& count + 1 <= limits.day_count;' '&& count <= limits.day_count;'
plant STANDIN-038-exact legs.rs '&& count + 1 <= limits.day_count;' '&& u64::from((count as u8).wrapping_add(1)) <= limits.day_count;'
plant STANDIN-039 legs.rs '&& amount <= limits.max_amount' '&& amount < limits.max_amount'
plant STANDIN-039-sum legs.rs '&& sum + amount <= limits.day_sum' '&& sum + amount < limits.day_sum'
plant STANDIN-040 legs.rs 'slot.write(STANDIN_SUM, ((sum + amount) as u32).to_le_bytes());' 'slot.write(STANDIN_SUM, ((sum + 1) as u32).to_le_bytes());'
plant STANDIN-040-count legs.rs 'slot.0[STANDIN_COUNT] = (count + 1) as u8;' 'slot.0[STANDIN_COUNT] = 1;'
# 041: a decline of the network is counted.
plant STANDIN-041 legs.rs '            if !approved {
                return STANDIN_DECLINED;' '            if !approved {
                slot.0[STANDIN_COUNT] = (count as u8).saturating_add(1);
                return STANDIN_DECLINED;'
plant STANDIN-042 legs.rs 'let seen = network_next.max((request + 1) as u16);' 'let seen = if answer.is_some() { network_next.max((request + 1) as u16) } else { network_next };'
plant STANDIN-042-max legs.rs 'let seen = network_next.max((request + 1) as u16);' 'let seen = (request + 1) as u16;'
# 043, 045: a request that the network answers is not counted by the request limit.
plant STANDIN-043_045 legs.rs 'let within = !plan.request_limits || count_request(&mut slot, request);' 'let within = !plan.request_limits || (answer_ms > 2_000 && routed) || count_request(&mut slot, request);'
# 044: the limit test overrules the network.
plant STANDIN-044 legs.rs 'let code = of_the_network.unwrap_or_else(|| response_code(slot, amount, routed, within));' 'let code = of_the_network.filter(|_| within).unwrap_or_else(|| response_code(slot, amount, routed, within));'
# 046: the answer of the network is not logged.
plant STANDIN-046 legs.rs 'slot.write(16, (log | code << (4 * entry)).to_le_bytes());' 'if of_the_network != Some(STANDIN_DECLINED) { slot.write(16, (log | code << (4 * entry)).to_le_bytes()); }'
plant STANDIN-047_053 legs.rs 'STANDIN_APPROVED => true,' 'STANDIN_APPROVED => false,'
plant STANDIN-048 legs.rs '        STANDIN_APPROVED => true,
        _ => false,' '        STANDIN_APPROVED => true,
        _ => code == STANDIN_DECLINED,'
# 049: an approval of the network is held in the window.
plant STANDIN-049 legs.rs '        APPROVED => {
            let holds_window' '        APPROVED | STANDIN_APPROVED => {
            let holds_window'
# 050: `window_next` does not move for an answer of the network.
plant STANDIN-050 legs.rs 'let window_next = u16::from_le_bytes(slot.read(4)).max((request + 1) as u16);' 'let window_next = if of_the_network.is_some() { u16::from_le_bytes(slot.read(4)) } else { u16::from_le_bytes(slot.read(4)).max((request + 1) as u16) };'
# 051: the network's part before the look at the log.
plant STANDIN-051 legs.rs '    let log = u64::from_le_bytes(slot.read(16));
    let decidable = entry < LOG_ENTRIES;' '    let early = network.and_then(|network| network.answer(slot, amount, request, routed));
    let network = if early.is_some() { None } else { network };
    let log = u64::from_le_bytes(slot.read(16));
    let decidable = entry < LOG_ENTRIES;'
# 052: beyond the log the network is not asked.
plant STANDIN-052 legs.rs 'let of_the_network = network.and_then(|network| network.answer(slot, amount, request, routed));' 'let of_the_network = network.filter(|_| decidable).and_then(|network| network.answer(slot, amount, request, routed));'
plant STANDIN-055_056 legs.rs '        Kind::Advice => {
            advice(&mut slot);
            false' '        Kind::Advice => {
            advice(&mut slot);
            leg.amount == 99_999_999'
plant STANDIN-055_057 legs.rs 'slot.0[0] |= ADVICE_RECEIVED;' 'slot.0[0] |= ADVICE_RECEIVED; slot.0[1] = slot.0[1].wrapping_add(1);'

# ---- settlement (settle.rs) ----
plant STANDIN-058 settle.rs 'if response == APPROVED || of_the_network {' 'if response == APPROVED {'
# 059, 060: the hold of an advised approval is not the requested amount.
plant STANDIN-059 settle.rs '            t.set_u32(slot, approval::HOLD, request_amount);' '            t.set_u32(slot, approval::HOLD, if of_the_network { 1 } else { request_amount });'
plant STANDIN-060 settle.rs '            t.add_i64(ledger, ledger::CONFIRMED_HOLDS, i64::from(request_amount));' '            if !of_the_network { t.add_i64(ledger, ledger::CONFIRMED_HOLDS, i64::from(request_amount)); }'
# 061: the term of an advised hold begins with the request.
plant STANDIN-061 settle.rs '        } else {
            t.set_u8(slot, approval::STATE, DECLINED);
        }
        t.set_u32(slot, approval::SETTLED_S, settled_s);' '        } else {
            t.set_u8(slot, approval::STATE, DECLINED);
        }
        let settled_s = if of_the_network { t.u32(slot, 8) } else { settled_s };
        t.set_u32(slot, approval::SETTLED_S, settled_s);'
# 062: an approval of the network is confirmed without its advice.
plant STANDIN-062 settle.rs 'let waits = of_the_network && !advised;' 'let waits = false && of_the_network && !advised;'
# 063: a decline of the network waits for an advice.
plant STANDIN-063 settle.rs 'let of_the_network = standin && response == STANDIN_APPROVED;' 'let of_the_network = standin && (response == STANDIN_APPROVED || response == 7);'
# 065: a clearing on a waiting approval of the network is posted as approved.
plant STANDIN-065 settle.rs '            _ => (CLEARED, NO_APPROVAL),' '            _ => (CLEARED, if standin && response == STANDIN_APPROVED { 0 } else { NO_APPROVAL }),'
# 066: an advice re-opens a declined approval.
plant STANDIN-066 settle.rs '    if t.u8(slot, approval::STATE) == PENDING
        && legs & AUTH_RECORD_RECEIVED != 0
        && response != 0
        && !waits' '    if (t.u8(slot, approval::STATE) == PENDING || (advised && t.u8(slot, approval::STATE) == DECLINED))
        && legs & AUTH_RECORD_RECEIVED != 0
        && response != 0
        && !waits'
# 067: an advised hold of the network never ends.
plant STANDIN-067 settle.rs 'if t.u8(slot, approval::STATE) != OPEN || i64::from(now) - i64::from(confirmed_s) < term_s {' 'if t.u8(slot, approval::STATE) != OPEN || t.u8(slot, approval::RESPONSE) == STANDIN_APPROVED || i64::from(now) - i64::from(confirmed_s) < term_s {'
plant STANDIN-068 settle.rs '    t.set_u32(auth, auth::STANDIN_SUM, 0);
    t.set_u8' '    t.set_u32(auth, auth::STANDIN_SUM, 0);
    if t.u8(auth, 0) == 1 { return; }
    t.set_u8'
plant STANDIN-068-sum settle.rs '    t.set_u32(auth, auth::STANDIN_SUM, 0);' '    let _ = auth::STANDIN_SUM;'
plant STANDIN-069 settle.rs 'if plan.standin && closes_a_day {' 'if plan.standin {'
plant STANDIN-070 settle.rs '    t.set_u8(auth, auth::STANDIN_COUNT, 0);' '    t.set_u8(auth, auth::STANDIN_COUNT, 0);
    t.set_u8(auth, 36, 0);'
plant STANDIN-072 settle.rs '    t.set_u8(auth, auth::STANDIN_COUNT, 0);' '    t.set_u8(auth, auth::STANDIN_COUNT, 0);
    t.set_u8(auth, 39, 1);'

# ---- more lines ----
# 009: the reset of version 6 also ends the count of the request limit.
plant STANDIN-009 settle.rs '    t.set_u8(auth, auth::STANDIN_COUNT, 0);' '    t.set_u8(auth, auth::STANDIN_COUNT, 0);
    t.set_u16(auth, auth::CYCLE_REQUESTS, 0);'
# 010: with a count limit of 0 the network answers requests that are in time.
plant STANDIN-010 legs.rs 'let answer = (routed && late).then(|| {' 'let answer = (routed && (late || limits.day_count == 0)).then(|| {'
# 029: an advice writes a byte in the second half of its slot.
plant STANDIN-029 legs.rs 'slot.0[0] |= ADVICE_RECEIVED;' 'slot.0[0] |= ADVICE_RECEIVED; slot.0[63] ^= 1;'
# 064: a decline of the network is given a hold.
plant STANDIN-064 settle.rs '            t.set_u8(slot, approval::STATE, DECLINED);' '            t.set_u8(slot, approval::STATE, DECLINED);
            if standin && response == 7 { t.set_u32(slot, approval::HOLD, request_amount); }'
# 071: the comparison of the window counts an approval of the network.
plant STANDIN-071 settle.rs 'if entry(i) == APPROVED && n < plan.approvals {' 'if (entry(i) == APPROVED || entry(i) == STANDIN_APPROVED) && n < plan.approvals {'

# ---- a model from a table (lib.rs) ----
plant PROOF-1377 lib.rs '        model.last_checkpoint = epoch;' '        let _ = epoch;'
plant PROOF-1377-table lib.rs '        model.table.copy_from_slice(slots);' '        model.table.copy_from_slice(slots);
        model.table[64 + 38] = 0;'

touch "$out/READY"
echo "ready: $(ls "$out" | grep -vc READY) plants under $out"
