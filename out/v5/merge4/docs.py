#!/usr/bin/env python3
"""docs.py WORKTREE: the conflicts of the prose, BREAKS.md, and what git merged wrongly without a conflict."""
import re, sys
R = sys.argv[1] + '/'; D = 'docs/intent/gym/card-year/'; G = 'gym/card-year/'
H = re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n', re.S)
def hunks(path, *fs):
    s = open(R + path).read(); n = len(H.findall(s)); assert n == len(fs), (path, n, len(fs))
    it = iter(fs); open(R + path, 'w').write(H.sub(lambda m: next(it)(m[1], m[3]), s))
def one(s, a, b):
    assert s.count(a) == 1, (s.count(a), a); return s.replace(a, b)
def edit(path, *pairs):
    s = open(R + path).read()
    for a, b in pairs: s = one(s, a, b)
    open(R + path, 'w').write(s)

hunks(D + 'engine/engine-design.md', lambda o, t: one(one(o, 'its lines `statements_per_account`', 'its lines `statements_per_account`'),
  'equal the values derived from its parameters |', 'equal the values derived from its parameters; and `run_constants` accepts those parameters, so that every run constant can be derived before anything is written or removed |'))
hunks(D + 'proof/proof-specs.md', lambda o, t: one(one(o, 'the 32 of', 'the 52 of'), 'of which 28 run', 'of which 48 run'))
def skipped(o, t):
    a = one(o, 'Skipped invariants do not change its exit code: it was asked for what the image allows.\n',
            'Skipped invariants do not change the exit code of a judgement that evaluated at least one: it was asked for what the image allows.\n')
    para = t.split('\n\n', 1)[1]
    return a + '\n' + one(para, 'A kill run does the same.', 'A kill run does the same. The checker follows the versions 1 to 4. At version 5 it evaluates nothing until it has the forms that version gives V1 to V30, and VL1 to VL5.')
def checked(o, t): return one(o, 'whose run was resumed or already finished, `run`', 'whose run was resumed or already finished or at a rules version the checker does not follow, `run`')
def new(o, t):
    tail = t[t.index(' `rules-design.md` §2.1 says'):]
    return o.rstrip('\n') + tail
def cases(o, t):
    five = t[t.index(' Five streams have version 3:'):t.index(' No fixture has an ignored TICK')]
    a = one(o, '28 cases.', '48 cases.')
    return one(a, '`calendar` (§9.3) version 2.', '`calendar` (§9.3) version 2.' + five)
hunks(D + 'proof/proof-design.md', skipped, checked, new, cases, lambda o, t: one(o, '`hostile-payments`, `limits`', '`hostile-payments`, `fees`, `hostile-fees`, `limits`'))

def bullet(o, t):
    t4 = t.rstrip('\n')
    t4 = one(t4, 'The program follows the rules versions 1 to 4.', 'The program follows the rules versions 1 to 4, and version 5 in part.')
    return t4 + '\n' + '''- **Rules version 5, in part.** It adds a limit on the number of requests an account makes in a cycle. The generator, `check-stream`, `mutate`, the pipeline, the oracle, `run`, `compare`, `report decisions` and `report summary` follow it; [below](#rules-version-5-in-part) is how a stream is made. `check` and `run --check-invariants` do not yet: over a run of version 5 they evaluate no invariant, name each as skipped and exit 2 (`BREAKS.md` B-109). `report statements` prints a statement of version 5 as at version 4, and nobody has held its lines against values worked out by hand. No attack suite uses a stream of this version, and nothing compares the lives of a year that changes its rules, beyond the tests.
'''
def sections(o, t):
    a = one(o, '## Rules versions 3 to 5, in part\n', '## Rules version 5, in part\n')
    a = one(a, '`--world fees`, `--world expiry` and `--world limits` are small worlds of the versions 3, 4 and 5; `--rules-version` makes any other world at a version. What follows these versions and what does not yet is said [above](#what-was-not-attacked).',
      'Version 5 is version 4 with a limit on the number of requests an account makes in a cycle. `--world limits` is a small world made for it; `--rules-version 5` makes any other world at this version. What follows it and what does not yet is said [above](#what-was-not-attacked).')
    return t.rstrip('\n') + '\n' + a
hunks(G + 'README.md', bullet, sections)
edit(G + 'README.md', ('- **B-107**: `check` and `run --check-invariants` report violations over a correct run of rules version 3, 4 or 5.',
  '- **B-109**: `check` and `run --check-invariants` judge nothing over a run of rules version 5. They name every invariant as skipped and exit 2.'))

s = open(R + G + 'BREAKS.md').read()
s = one(s, '## B-106 `card-year run` blames the partition', '## B-108 `card-year run` blames the partition')
i = s.index('## B-107 `card-year check` reports violations over a correct run'); j = s.index('## Surviving mutants')
s = s[:i] + '''## B-109 `card-year check` reported violations over a correct run of rules version 5, and now judges none

- Class: harness
- Status: open (`check` and `run --check-invariants` follow rules versions 1 to 4; the README says so)
- Claim: `check` evaluates the invariants of the rules version of a run and names no violation of a table on which all of them
  hold (NC-GYM-CARD-RULES-INV-021, NC-GYM-CARD-RULES-LIFE-034, NC-GYM-CARD-RULES-LIMIT-048, all open)
- Found by: a run of the set `limits` that `compare --epochs all` accepts, followed by `check`
- Reproduce: `card-year run --world limits --dir d`; `card-year compare d --epochs all`; `card-year check d`
- What happened: expected, every invariant evaluated and no violation, since every slot at every barrier is the oracle's.
  Observed at `cad10849`, 286 violations: 253 of V3, 24 of V2, 7 of V4 and 2 of V18. Since the checker gives up at a version
  it does not follow, `check` prints `evaluated  none`, names every invariant as skipped and exits 2, so no correct run is
  blamed and no wrong one is found
- Root cause: at `cad10849` `gym/card-year/src/proof/check.rs` judged a stream of version 3 or higher as one of version 1, whose
  tables hold no payment. It now has the forms of the versions 1 to 4 and none for a request limit
- Fix: none for version 5. The sets `fees` and `expiry`, over which `cad10849` reported 542 and 80 violations, have none since
  the checker follows the versions 3 and 4
- Guard: none at version 5

''' + s[j:]
s = one(s, 'there\n\n## B-108', 'there\n\n## B-108')
open(R + G + 'BREAKS.md', 'w').write(s)

T = G + 'tests/'
edit(T + 'alloc.rs', ('whose streams are of versions 1 and 2.', 'whose streams are of versions 1 to 3.'))
edit(T + 'proof-core/fees.rs',
  ('the_refusal_of_a_rules_version_names_the_four_that_exist', 'the_refusal_of_a_rules_version_names_the_five_that_exist'),
  ('["0", "5", "04", "4.0", "44"]', '["0", "6", "04", "4.0", "44"]'), ('"none of 1, 2, 3 and 4"', '"none of 1, 2, 3, 4 and 5"'), ('[0, 5, u32::MAX]', '[0, 6, u32::MAX]'))
p = R + T + 'proof-core/expiry.rs'; s = open(p).read(); assert s.count('1..=4') == 3; s = s.replace('1..=4', '1..=5')
s = one(one(s, 'Directories of versions 1 to 4 under', 'Directories of versions 1 to 5 under'), 'scratch("four-versions")', 'scratch("five-versions")'); open(p, 'w').write(s)
edit(G + 'src/proof/check/tests.rs', ('/// No manifest of a higher version than 4 is accepted yet, so the refusal is asked for directly.\n', '/// Of the versions above 4 a manifest can name 5 alone, so the refusal is asked for directly.\n'))
