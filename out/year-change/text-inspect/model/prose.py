"""Own errors in sentences, all at once in a second copy; which the author's document checks notice."""
import os, subprocess, sys, shutil
H = os.path.dirname(os.path.abspath(__file__)); shutil.rmtree(H + '/u', ignore_errors=True); os.makedirs(H + '/u/docs'); os.makedirs(H + '/u/gym/card-year'); shutil.copytree(H + '/../tree/docs/intent', H + '/u/docs/intent'); shutil.copytree(H + '/../tree/gym/card-year/third-model', H + '/u/gym/card-year/third-model'); R = H + '/u/docs/intent/gym/card-year/'
Q = [
 ('rules/year-change-design.md', 'whether the TICK is effective or ignored, and whether the account is open or not', 'when the TICK is effective, and only where the account is open'),
 ('rules/year-change-design.md', 'to `window_next` on every account,**', 'to `window_base` on every account,**'),
 ('rules/year-change-design.md', '`network_next` rises in the stretch with every accepted `AUTH_DECIDE`', '`network_next` rises in the stretch with every late `AUTH_DECIDE`'),
 ('rules/year-change-design.md', '**closed** in every year with a request before `E`', '**closed** in every year'),
 ('rules/mid-year-rule-specs.md', 'shall set `AUTH.network_next` (`u16` at byte 36) of every account, open or not, to its `AUTH.window_next` (`u16` at byte 4)', 'shall set `AUTH.network_next` (`u16` at byte 36) of every open account to its `AUTH.window_next` (`u16` at byte 4)'),
 ('rules/mid-year-rule-specs.md', 'shall refuse the year.\n- [ ] **NC-GYM-CARD-RULES-SWITCH-079**', 'shall accept the year.\n- [ ] **NC-GYM-CARD-RULES-SWITCH-079**'),
 ('engine/engine-specs.md', 'and passes the checks 1 to 3 of `engine-design.md` §5.4, step 7, `check_images` shall accept it', 'and passes the checks 1 to 2 of `engine-design.md` §5.4, step 7, `check_images` shall accept it'),
 ('engine/engine-specs.md', 'then `start` shall refuse with `CARD-E-PREDECESSOR` (exit code 65), create no sink and cut none', 'then `start` shall refuse with `CARD-E-PREDECESSOR` (exit code 64), create no sink and cut none'),
 ('engine/engine-specs.md', 'the `ingress_record_offset` `change_records`, the first tag in its WORLD slot', 'the `ingress_record_offset` `change_records`'),
 ('world/world-specs.md', 'and `request_limit_first_day` is below the epoch less 1', 'and `request_limit_first_day` is below the epoch'),
 ('world/world-specs.md', 'the `answer_ms` 0 on every authorization leg that stands before the CHECKPOINT', 'the `answer_ms` 0 on every authorization leg that stands after the CHECKPOINT'),
 ('world/world-design.md', '`change_epoch` and `change_records` from 1,', '`change_epoch` and `change_records` from 0,'),
 ('proof/proof-specs.md', 'then `card-year succeed` shall exit 64 and change no file.', 'then `card-year succeed` shall exit 65 and change no file.'),
 ('proof/proof-design.md', '`FIRST` before `SECOND`', '`SECOND` before `FIRST`'),
 ('decisions/year-change.md', '| Reversal, and clearing in parts | no |', '| Reversal, and clearing in parts | possible, not offered |'),
]
for f, a, b in Q:
    t = open(R + f, encoding='utf-8').read(); n = t.count(a); print(n, f, '|', a[:80]); 
    if n: open(R + f, 'w', encoding='utf-8').write(t.replace(a, b, 1))
Y = H + '/u/gym/card-year/third-model/year-change'
for c in ('lines', 'facts'): r = subprocess.run(['nice', '-n', '15', sys.executable, 'change_docs.py', c], cwd=Y, capture_output=True, text=True); print('==', c, r.returncode, (r.stdout + r.stderr)[-2500:], flush=True)
r = subprocess.run(['nice', '-n', '15', sys.executable, 'change_check.py', 'examples'], cwd=Y, capture_output=True, text=True); print('== examples', r.returncode)
