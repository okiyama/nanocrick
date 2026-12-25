#!/usr/bin/env python3
"""mutants.py ORACLE_DIR WORKSPACE HARNESS_DIR: writes a cargo workspace with one copy of the oracle per wrong
version 3 (m00 is the unchanged one), its late-fee tests, and the scoring harness.
mutants.py --run WORKSPACE: runs the built test binaries; prints which tests fail for each."""
import os, re, shutil, subprocess, sys, glob
S, P = 'src/settle.rs', 'src/plan.rs'
CHARGE = """            charge_late_fee(t, plan, a, u64::from(cycles_closed), amounts);"""
M = [
 ('unchanged', S, '', ''),
 ('look back over five cycles', S, 'REPEAT_CYCLES: u64 = 6', 'REPEAT_CYCLES: u64 = 5'),
 ('look back over seven cycles', S, 'REPEAT_CYCLES: u64 = 6', 'REPEAT_CYCLES: u64 = 7'),
 ('look back without the bound at 0', S, '(current.saturating_sub(REPEAT_CYCLES)..current)\n        .any(|c| t.u16(plan.statement(a, c), statement::LATE_FEE) != 0)',
  '(1..=REPEAT_CYCLES)\n        .any(|k| (plan.statement(a, current) - k > 2 * plan.accounts) && t.u16(plan.statement(a, current) - k, statement::LATE_FEE) != 0)'),
 ('look back over marks', S, 't.u16(plan.statement(a, c), statement::LATE_FEE) != 0', 't.u8(plan.statement(a, c), statement::FLAGS) != 0'),
 ('only the low byte of an earlier fee is read', S, 't.u16(plan.statement(a, c), statement::LATE_FEE) != 0', 't.u8(plan.statement(a, c), statement::LATE_FEE) != 0'),
 ('only a fee of the first amount counts', S, 't.u16(plan.statement(a, c), statement::LATE_FEE) != 0', 'u32::from(t.u16(plan.statement(a, c), statement::LATE_FEE)) == amounts.first'),
 ('the two amounts are swapped', S, 'first: params.late_fee_first,\n                repeat: params.late_fee_repeat', 'first: params.late_fee_repeat,\n                repeat: params.late_fee_first'),
 ('no cap', S, 'amount.min(missed) as u16', '{ let _ = missed; amount as u16 }'),
 ('cap is the unpaid part', S, 'amount.min(missed) as u16', 'amount.min(missed - t.i64(plan.ledger(a), ledger::CYCLE_PAYMENTS) as u32) as u16'),
 ('cap is cut to 16 bits', S, 'amount.min(missed) as u16', '(amount as u16).min(missed as u16)'),
 ('the fee is not added to the balance', S, '    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));\n', ''),
 ('the fee is a purchase too', S, '    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));\n', '    t.add_i64(ledger, ledger::POSTED_BALANCE, i64::from(late_fee));\n    t.add_i64(ledger, ledger::CYCLE_PURCHASES, i64::from(late_fee));\n'),
 ('exactly the minimum misses', S, 't.i64(ledger, ledger::CYCLE_PAYMENTS) < minimum_due', 't.i64(ledger, ledger::CYCLE_PAYMENTS) <= minimum_due'),
 ('no mark with a fee of 0', S, CHARGE, CHARGE + '\n            if t.u16(ledger, ledger::CYCLE_LATE_FEE) == 0 { t.set_u8(ledger, ledger::PAST_DUE, 0); }'),
 ('the fee is not cleared at the close', S, '        t.set_u16(ledger, ledger::CYCLE_LATE_FEE, 0);\n', ''),
 ('the statement does not show the fee', S, '        t.set_u16(slot, statement::LATE_FEE, late_fee);\n', ''),
 ('the fee is not in the minimum', S, 'balance / 100 + i64::from(late_fee)', 'balance / 100 + 0 * i64::from(late_fee)'),
 ('the fee is added before the division', S, 'balance / 100 + i64::from(late_fee)', '(balance.saturating_add(i64::from(late_fee))) / 100'),
 ('the fee is added after the floor', S, '(balance / 100 + i64::from(late_fee)).max(MINIMUM_FLOOR)', '(balance / 100).max(MINIMUM_FLOOR) + i64::from(late_fee)'),
 ('a payment waives the fee', S, '    t.clear_u48(ledger, ledger::PAYMENTS_WINDOW);\n', '    if t.u48(ledger, ledger::PAYMENTS_WINDOW) > 2_500 { let fee = t.u16(ledger, ledger::CYCLE_LATE_FEE); t.add_i64(ledger, ledger::POSTED_BALANCE, -i64::from(fee)); t.set_u16(ledger, ledger::CYCLE_LATE_FEE, 0); }\n    t.clear_u48(ledger, ledger::PAYMENTS_WINDOW);\n'),
 ('the amounts are read at version 2', S, '(params.rules_version >= 3).then_some', '(params.rules_version >= 2).then_some'),
 ('the amounts are range-checked at version 2', P, 'if params.rules_version >= 3 {', 'if params.rules_version >= 2 {'),
 ('the amounts are not range-checked', P, 'if value > 65_535 {', 'if value > 65_535 && name.is_empty() {'),
 ('version 3 takes no payment', P, 'payments: params.rules_version >= 2', 'payments: params.rules_version == 2'),
 ('the look back reads the current cycle too', S, '(current.saturating_sub(REPEAT_CYCLES)..current)', '(current.saturating_sub(REPEAT_CYCLES)..(current + 1).min(plan.cycles).max(current))'),
]
def build(src, ws, harness):
    shutil.rmtree(ws, ignore_errors=True); os.makedirs(ws)
    for i, (name, f, a, b) in enumerate(M):
        d = f'{ws}/m{i:02}'
        shutil.copytree(src + '/src', d + '/src'); os.makedirs(d + '/tests')
        shutil.copytree(src + '/tests/support', d + '/tests/support'); shutil.copy(src + '/tests/late_fee.rs', d + '/tests')
        if a:
            t = open(f'{d}/{f}').read(); assert t.count(a) == 1, (name, t.count(a)); open(f'{d}/{f}', 'w').write(t.replace(a, b))
        open(d + '/Cargo.toml', 'w').write(f'[package]\nname = "m{i:02}"\nversion = "0.0.0"\nedition = "2021"\n[lib]\nname = "nc_gym_card_oracle"\ndoctest = false\n')
    shutil.copytree(harness, ws + '/harness')
    h = open(ws + '/harness/Cargo.toml').read().replace('[workspace]\n', ''); open(ws + '/harness/Cargo.toml', 'w').write(h)
    open(ws + '/Cargo.toml', 'w').write('[workspace]\nresolver = "2"\nmembers = ["m*", "harness"]\n[profile.dev]\ndebug = 0\nopt-level = 1\nincremental = false\n')
def run(ws):
    left = 0
    for i, (name, *_) in enumerate(M):
        failed, passed = [], 0
        paths = BIN[i]
        for p in paths:
            args = [p, '--test-threads=2'] + (['late_fee'] if '-late' not in p and 'nc_gym' in p else [])
            r = subprocess.run(args, capture_output=True, text=True, cwd=f'{ws}/m{i:02}')
            failed += re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M); passed += len(re.findall(r'^test \S+ \.\.\. ok', r.stdout, re.M))
        left += bool(i and not failed)
        print(f'm{i:02} {name}: {len(failed)} fail, {passed} pass', *('  ' + f.split('::')[-1] for f in sorted(failed)), sep='\n')
    print(f'{left} wrong versions survive')
if __name__ == '__main__':
    if sys.argv[1] == '--run':
        import json
        BIN = {i: [] for i in range(len(M))}
        for line in open(sys.argv[2] + '/build.json'):
            m = json.loads(line) if line.startswith('{') else {}
            k = re.search(r'/m(\d\d)/', m.get('manifest_path', ''))
            if m.get('executable') and k: BIN[int(k[1])].append(m['executable'])
        for i, b in BIN.items(): assert len(b) == 2, (i, b)
        run(sys.argv[2])
    else: build(*sys.argv[1:4])
