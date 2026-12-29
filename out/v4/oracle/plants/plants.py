#!/usr/bin/env python3
"""Wrong versions of the oracle's version 4 code; each must turn a test red.

  plants.py build WORKTREE WORKDIR   copies the crate per plant into WORKDIR and builds its tests
  plants.py run   WORKTREE WORKDIR   runs them (under the machine lock), writes WORKDIR/plants.log

The worktree itself is never changed. Plant 'control' is the crate as it is."""
import os, re, shutil, subprocess, sys

S, P = 'src/settle.rs', 'src/plan.rs'
TEST = 'i64::from(now) - i64::from(confirmed_s) < term_s'
CALL = 'expire(&mut t, slot, ledger, settled_s, term_s);'
LOOP = '''        for n in 0..plan.approvals {
            let (slot, ledger) = (plan.approval(a, n), plan.ledger(a));'''
SET = 't.set_u32(slot, approval::SETTLED_S, now);'
LATE = 'EXPIRED => (EXPIRED, AFTER_END | over_cleared),'
POSTED_S = '''        t.add_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 1);
        t.set_u32(slot, approval::SETTLED_S, settled_s);'''
RELEASE = '''    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));
    t.set_u32(slot, approval::HOLD, 0);
    t.set_u8(slot, approval::STATE, EXPIRED);'''
EXPIRE_CALL = '''            settle_approval(&mut t, slot, ledger, settled_s);
            if let Some(term_s) = term_s {
                expire(&mut t, slot, ledger, settled_s, term_s);
            }'''
AMOUNTS = '        // At versions 1 and 2 the two amounts are no parameters of the run.\n'
VERSION = '        if !(1..=4).contains(&params.rules_version) {'
TERM = 'if params.rules_version >= VERSION && !(1..=3_660).contains(&params.hold_days) { return Err("HOLD_DAYS is out of range".to_string()); }\n'
PLANTS = [
 ('control', []),
 # the four points the hand-over names
 ('01 term compared with the end of the closed day', [(S, TEST, 'i64::from(now / 86_400 * 86_400) - i64::from(confirmed_s) < term_s')]),
 ('02 one expiry per account and step', [(S, LOOP, '        let mut one = false;\n' + LOOP), (S, 'if let Some(term_s) = term_s {', 'if let Some(term_s) = term_s.filter(|_| !one) {'), (S, CALL, 'let was = t.u8(slot, approval::STATE);\n' + CALL + '\none = was == OPEN && t.u8(slot, approval::STATE) == EXPIRED;')]),
 ('03 settled_s of an expiry is the end of the term', [(S, SET, 't.set_u32(slot, approval::SETTLED_S, confirmed_s + term_s as u32);')]),
 ('04 settled_s of an expiry is the midnight before', [(S, SET, 't.set_u32(slot, approval::SETTLED_S, now / 86_400 * 86_400);')]),
 ('05 settled_s of an expiry stays', [(S, SET, '')]),
 ('06 a late clearing leaves settled_s', [(S, POSTED_S, POSTED_S.replace('        t.set_u32', '        if state != EXPIRED {t.set_u32') + '}')]),
 ('07 a late clearing is not counted', [(S, '        t.add_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 1);', '        if state != EXPIRED { t.add_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 1); }')]),
 ('08 a late clearing is posted up to the approved amount', [(S, '        let clearing_amount = t.u32(slot, approval::CLEARING_AMOUNT);', '        let clearing_amount = t.u32(slot, approval::CLEARING_AMOUNT).min(if state == EXPIRED { request_amount } else { u32::MAX });')]),
 # when
 ('09 expiry before the post', [(S, EXPIRE_CALL, '''            if let Some(term_s) = term_s {
                expire(&mut t, slot, ledger, settled_s, term_s);
            }
            settle_approval(&mut t, slot, ledger, settled_s);''')]),
 ('10 expiry at a step that closes no day', [(S, 'plan.hold_term_s.filter(|_| closes_a_day)', 'plan.hold_term_s.filter(|_| closes_a_day || true)')]),
 ('11 expiry only at a step that stands at midnight', [(S, 'plan.hold_term_s.filter(|_| closes_a_day)', 'plan.hold_term_s.filter(|_| closes_a_day && settled_s % 86_400 == 0)')]),
 ('12 equality does not expire', [(S, TEST, TEST.replace('<', '<='))]),
 ('13 the term is counted from the request', [(S, 'let confirmed_s = t.u32(slot, approval::SETTLED_S);', 'let confirmed_s = t.u32(slot, 8);')]),
 ('14 the difference wraps', [(S, TEST, 'i64::from(now.wrapping_sub(confirmed_s)) < term_s')]),
 ('15 a step stops at the first hold that is not over', [(S, LOOP, '        let mut stop = false;\n' + LOOP), (S, 'if let Some(term_s) = term_s {', 'if let Some(term_s) = term_s.filter(|_| !stop) {'), (S, CALL, CALL + '\nstop = t.u8(slot, approval::STATE) == OPEN;')]),
 ('16 the term is renewed at each day that closes', [(S, '''< term_s {
        return;''', '''< term_s {
        if t.u8(slot, approval::STATE) == OPEN { t.set_u32(slot, approval::SETTLED_S, now); }
        return;''')]),
 # what
 ('17 the expiry leaves confirmed_holds', [(S, RELEASE, RELEASE.split('\n', 1)[1])]),
 ('18 the expiry leaves hold', [(S, RELEASE, RELEASE.replace('    t.set_u32(slot, approval::HOLD, 0);\n', ''))]),
 ('19 the expiry ends in CLEARED', [(S, RELEASE, RELEASE.replace('EXPIRED', 'CLEARED'))]),
 ('20 the expiry is counted as a purchase', [(S, RELEASE, RELEASE + '\n    t.add_u16(ledger, ledger::CYCLE_PURCHASE_COUNT, 1);')]),
 ('21 the expiry sets AFTER_END', [(S, RELEASE, RELEASE + '\n    t.set_u8(slot, approval::FLAGS, AFTER_END);')]),
 ('22 the released credit comes a step late', [(S, '        derive_open_to_buy(&mut t, &plan, a);', '''        derive_open_to_buy(&mut t, &plan, a);
        let released: i64 = (0..plan.approvals).map(|n| plan.approval(a, n)).filter(|&s| t.u8(s, approval::STATE) == EXPIRED && t.u32(s, approval::POSTED) == 0 && t.u32(s, approval::SETTLED_S) == settled_s).map(|s| i64::from(t.u32(s, approval::REQUEST_AMOUNT))).sum();
        t.add_i64(plan.auth(a), auth::OPEN_TO_BUY, -released);''')]),
 ('23 an approval that waits expires', [(S, 't.u8(slot, approval::STATE) != OPEN ||', '![OPEN, PENDING].contains(&t.u8(slot, approval::STATE)) ||')]),
 # the clearing after it
 ('24 a late clearing ends in CLEARED', [(S, LATE, LATE.replace('(EXPIRED,', '(CLEARED,'))]),
 ('25 a late clearing has no AFTER_END', [(S, LATE, 'EXPIRED => (EXPIRED, over_cleared),')]),
 ('26 a late clearing above the approval has no OVER_CLEARED', [(S, LATE, 'EXPIRED => (EXPIRED, AFTER_END),')]),
 ('27 a late clearing has NO_APPROVAL', [(S, LATE, 'EXPIRED => (EXPIRED, NO_APPROVAL),')]),
 ('28 a late clearing releases the hold again', [(S, LATE, '''EXPIRED => {
                t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(request_amount));
                (EXPIRED, AFTER_END | over_cleared)
            }''')]),
 # which run
 ('29 version 3 expires', [(S, 'hold_term_s: (params.rules_version >= 4)', 'hold_term_s: (params.rules_version >= 3)')]),
 ('30 a term of 0 is accepted', [(P, '!(1..=3_660).contains(&params.hold_days)', '!(0..=3_660).contains(&params.hold_days)')]),
 ('31 a term of 3,661 is accepted', [(P, '!(1..=3_660).contains(&params.hold_days)', '!(1..=3_661).contains(&params.hold_days)')]),
 ('32 the term is judged at version 3', [(P, 'params.rules_version >= 4 && !(1', 'params.rules_version >= 3 && !(1')]),
 ('33 version 5 is accepted', [(P, '!(1..=4).contains(&params.rules_version)', '!(1..=5).contains(&params.rules_version)')]),
 # a state that no term touches
 ('34 a declined request expires', [(S, 't.u8(slot, approval::STATE) != OPEN ||', '![OPEN, DECLINED].contains(&t.u8(slot, approval::STATE)) ||')]),
 # the hold and not the request amount; only a hand-built table tells
 ('35 the expiry releases the request amount', [(S, """        return;
    }
    let hold = t.u32(slot, approval::HOLD);""", """        return;
    }
    let hold = t.u32(slot, approval::REQUEST_AMOUNT);""")]),
 # which of several wrong parameters is named
 ('36 a bad term is named before a bad amount', [(P, AMOUNTS, TERM.replace('VERSION', '4') + AMOUNTS)]),
 ('37 a bad term is named before an unknown version', [(P, VERSION, TERM.replace('VERSION', '5') + VERSION)]),
 ('38 a bad amount is named before an unknown version', [(P, VERSION, 'if params.rules_version >= 5 && params.late_fee_first > 65_535 { return Err("LATE_FEE_FIRST is out of range".to_string()); }\n' + VERSION)]),
]

def tag(name): return re.sub(r'\W+', '-', name)[:40]
def main():
    what, worktree, work = sys.argv[1:4]
    crate = os.path.join(worktree, 'gym/card-year/oracle')
    root = os.path.join(work, 'plants')
    if what == 'build':
        for name, edits in PLANTS:
            d = os.path.join(root, 'crate')
            shutil.rmtree(d, ignore_errors=True)
            shutil.copytree(crate, d)
            c = open(f'{d}/Cargo.toml').read()
            c = re.sub('edition.workspace = true', 'edition = "2021"', c)
            c = re.sub('version.workspace = true', 'version = "0.0.0"', c)
            c = re.sub('license.workspace = true\n', '', c)
            open(f'{d}/Cargo.toml', 'w').write(c + '\n[profile.test]\nopt-level = 1\n[workspace]\n')
            for path, old, new in edits:
                s = open(f'{d}/{path}').read()
                assert s.count(old) == 1, (name, s.count(old), old)
                open(f'{d}/{path}', 'w').write(s.replace(old, new))
            # The copy keeps the old file times, by which cargo would take the last plant's build for this one.
            for at, _, files in os.walk(d):
                for f in files: os.utime(os.path.join(at, f))
            r = subprocess.run(['cargo', 'test', '--no-run', '--manifest-path', f'{d}/Cargo.toml', '--target-dir', f'{root}/target'], capture_output=True, text=True)
            if r.returncode: sys.exit(f'{name}: does not build\n{r.stderr[-3000:]}')
            out = os.path.join(root, 'bin', tag(name))
            shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
            for b in re.findall(r'Executable.*\((.*)\)', r.stderr):
                shutil.copy(b, os.path.join(out, re.sub(r'-[0-9a-f]{16}$', '', os.path.basename(b))))
            print('built', name, len(os.listdir(out)), flush=True)
    else:
        log = open(os.path.join(work, 'plants.log'), 'w')
        for name, _ in PLANTS:
            out = os.path.join(root, 'bin', tag(name)); red = []; passed = 0
            for b in sorted(os.listdir(out)):
                r = subprocess.run([os.path.join(out, b)], capture_output=True, text=True, cwd=crate)
                red += [f'{b}::{t}' for t in re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)]
                passed += int(re.search(r'(\d+) passed', r.stdout)[1])
            line = f'{name}: {"GREEN" if not red else "red"}, {len(red)} failed, {passed} passed'
            print(line, flush=True); print(line, *('    ' + t for t in red), sep='\n', file=log, flush=True)
main()
