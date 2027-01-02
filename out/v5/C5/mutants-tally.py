#!/usr/bin/env python3
"""mutants-tally.py parts LIST SIZE : prints `test|id,id,…` lines, the list cut by the four part tests and then by SIZE.
mutants-tally.py tally LIST LOGDIR : reads LOGDIR/part-*.log and says for every mutant of the list what became of it."""
import sys, re, glob
def entries(path):
    out, cur = [], None
    for line in open(path):
        m = re.match(r'mutant (\S+)$', line)
        if m: cur = [m.group(1), '']; out.append(cur)
        m = re.match(r'covers (\S+)$', line)
        if m and cur: cur[1] = m.group(1)
    return out
ADDED = {'run-memory-and-threads', 'run-files-changed', 'run-export-is-the-last-commit'}
def part(i, covers):
    if i.startswith('M-LIMIT-'): return 'the_mutants_of_rules_version_5_are_killed'
    if i.startswith('M-HOLD-'): return 'the_mutants_of_rules_version_4_are_killed'
    if i.startswith('M-FEE-') or i.startswith('M-OWED-') or covers in ADDED: return 'the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed'
    return 'the_mutants_that_stood_before_rules_version_3_are_killed'
mode, lst = sys.argv[1], entries(sys.argv[2])
ids = [i for i, _ in lst]
assert len(set(ids)) == len(ids)
if mode == 'parts':
    size = int(sys.argv[3]); by = {}
    for i, c in lst: by.setdefault(part(i, c), []).append(i)
    for test in sorted(by):
        for k in range(0, len(by[test]), size): print(test + '|' + ','.join(by[test][k:k + size]))
else:
    fate = {}
    for f in sorted(glob.glob(sys.argv[3] + '/part-*.log')):
        for line in open(f, errors='replace'):
            m = re.match(r'(M-[A-Z0-9-]+) (killed elsewhere|killed by a hang|killed|survived|broken)', line)
            if m: fate.setdefault(m.group(1), set()).add(m.group(2))
    count = {}
    for i in ids:
        f = ' and '.join(sorted(fate.get(i, {'NOT RUN'})))
        count[f] = count.get(f, 0) + 1
        if f != 'killed': print(i, f)
    extra = sorted(set(fate) - set(ids))
    print('list', len(ids), '|', ', '.join(f'{k} {v}' for k, v in sorted(count.items())), '| not of the list:', extra or 'none')
