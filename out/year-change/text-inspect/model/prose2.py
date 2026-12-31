"""Ten errors in the new and changed sentences of the fix round, all at once; which the author's checks notice (each then alone, for facts)."""
import os, subprocess, sys, shutil
S = os.path.dirname(os.path.abspath(__file__)); R0 = S + '/tree'
Q = [
 ('proof/proof-specs.md', 'shall take as requested the entries of the barrier list from `change_epoch` on', 'shall take as requested the entries of the barrier list after `change_epoch`'),
 ('proof/proof-specs.md', 'and exit 0 when it finds no difference, `epochs.tsv` has', 'and exit 2 when it finds no difference, `epochs.tsv` has'),
 ('proof/proof-specs.md', '`card-year run` shall select the entries of the barrier list from `change_epoch` on and no other, and exit 2', '`card-year run` shall select the entries of the barrier list from `change_epoch` on and no other, and exit 1'),
 ('proof/proof-specs.md', 'the locks of `FIRST` (75); what `check_inputs` refuses in `FIRST`;', 'what `check_inputs` refuses in `FIRST`; the locks of `FIRST` (75);'),
 ('rules/mid-year-rule-specs.md', 'then it shall refuse, although the bytes of that run', 'then it shall go on, because the bytes of that run'),
 ('world/world-specs.md', 'holds a successor manifest that the reader accepts, whatever its kind, parameters and versions, then that function shall fail with exit code 64', 'holds a successor manifest that the reader accepts, whatever its kind, parameters and versions, then that function shall fail with exit code 65'),
 ('engine/engine-specs.md', 'the egress and dead-letter offsets `change_egress_records` and `change_dlq_records`, the first tag', 'the egress offset `change_egress_records`, the first tag'),
 ('rules/year-change-design.md', 'After one at a closed barrier the account drops it, whatever the network says.', 'After one at a closed barrier it reaches the merchant as well.'),
 ('decisions/year-change.md', '| Accounts opened during the year | no |', '| Accounts opened during the year | possible, not offered |'),
 ('rules/year-change-design.md', 'Two of the nine do not get that far in a program.', 'Three of the nine do not get that far in a program.'),
]
def copy(d):
    shutil.rmtree(d, ignore_errors=True)
    for x in ('docs/intent', 'gym/card-year/third-model'): shutil.copytree(f'{R0}/{x}', f'{d}/{x}')
def run(d, *c):
    r = subprocess.run(['nice', '-n', '15', sys.executable, *c], cwd=d + '/gym/card-year/third-model/year-change', capture_output=True, text=True); return r.returncode, (r.stdout + r.stderr)[-1800:]
d = S + '/pp'; copy(d); base = d + '/docs/intent/gym/card-year/'
for f, a, b in Q:
    t = open(base + f, encoding='utf-8').read(); assert t.count(a) == 1, (t.count(a), a); open(base + f, 'w', encoding='utf-8').write(t.replace(a, b))
for c in (('change_docs.py', 'lines'), ('change_docs.py', 'facts'), ('change_check.py', 'examples')): print(c, *run(d, *c), flush=True)
shutil.rmtree(d)
