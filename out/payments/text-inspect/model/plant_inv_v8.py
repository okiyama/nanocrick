"""Weakens one condition of the author's invariants at a time and asks whether the table of planted images (`interest_check.py planted`, proof-design 18.4) notices.
plant_inv_v8.py TREE"""
import subprocess, sys, os
W = sys.argv[1] + '/gym/card-year/third-model/interest'; F = W + '/interest_invariants.py'
PL = [('VI1 of LEDGER', "led.interest_sum >= 0, 'VI1'"), ('VI1 of a statement', "t.interest_sum >= 0 and not (free and t.interest_sum), 'VI1'"),
      ('VI2 of LEDGER: bit 0 is NO_GRACE of the last statement', "led.grace < 4 and (k or not led.grace) and (not k or (led.grace & 1) == st[-1].flags >> 1), 'VI2'"),
      ('VI2 of LEDGER: bit 1 only after a due day', "not led.grace & 2 or over and z.new_balance > 0, 'VI2'"), ('VI2 of LEDGER: bit 1 when payments are short', "led.grace & 2 or not (over and less), 'VI2'"),
      ('VI2 of LEDGER: exact at the step of the due day', "bool(led.grace & 2) == less, 'VI2'"), ('VI2 of a statement: flags below 4, none on S0', "t.flags < 4 and (c or not t.flags & 2), 'VI2'"),
      ('VI2 of a statement: NO_GRACE only after a due day', "not t.flags & 2 or over and z.new_balance > 0, 'VI2'"), ('VI2 of a statement: NO_GRACE when payments are short', "t.flags & 2 or not (over and t.payments < z.new_balance), 'VI2'"),
      ('VI3 of LEDGER', "not led.past_due or led.grace & 2, 'VI3'"), ('VI3 of a statement', "not t.flags & 1 or t.flags & 2, 'VI3'"), ('VI4', "s.rate <= 10_000 and (s.status or not s.rate), 'VI4'"),
      ('V19', "t.minimum_due == minimum8(t.new_balance, t.late_fee, i[c]), 'INV-030'"), ('VI5 of LEDGER', "led.interest_sum == want[-1], 'VI5'"), ('VI5 of a statement', "t.interest_sum == want[c], 'VI5'"),
      ('VI6', "closed != led.cycles_closed or not grace & 2 or led.grace & 2, 'VI6'")]
src = open(F, encoding='utf-8').read(); env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1')
for what, cond in PL:
    assert src.count('need(' + cond) == 1, what
    open(F, 'w', encoding='utf-8').write(src.replace('need(' + cond, 'need(True, ' + cond.rsplit(', ', 1)[1]))
    r = subprocess.run(['nice', '-n', '15', 'python3', 'interest_check.py', 'planted'], cwd=W, env=env, capture_output=True, text=True)
    open(F, 'w', encoding='utf-8').write(src); print(what, '|', 'noticed' if r.returncode else 'NOT NOTICED', flush=True)
