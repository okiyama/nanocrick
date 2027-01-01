#!/usr/bin/env python3
"""settle.py WORKTREE: the conflicts of the code, hunk by hunk. o = version 5's side, t = version 4's, or a text."""
import re, sys
R = sys.argv[1] + '/gym/card-year/'
def settle(path, picks):
    s = open(R + path).read()
    H = re.compile(r'<<<<<<< HEAD\n(.*?)\|\|\|\|\|\|\| 7c39fd22\n(.*?)=======\n(.*?)>>>>>>> a58113c7\n', re.S)
    found = H.findall(s); assert len(found) == len(picks), (path, len(found), len(picks))
    it = iter(picks)
    def f(m):
        p = next(it)
        return m[1] if p == 'o' else m[3] if p == 't' else p(m[1], m[3])
    open(R + path, 'w').write(H.sub(f, s))
def rep(*pairs):
    def f(o, t):
        for a, b in pairs:
            assert o.count(a) == 1, a; o = o.replace(a, b)
        return o
    return f
settle('src/proof/cli.rs', [
    rep(('use crate::run::Topology;', 'use crate::run::{Options, Topology};')), 'o',
    rep(('which need version 3,\n', 'which need version 3\n'), ('the term of a hold and the share of purchases never cleared, which need version 4, and', 'or higher, the term of a hold and the share of purchases never cleared, which need version 4 or higher, and')),
    'o', 'o', 'o', rep(('NC-GYM-CARD-PROOF-1050, ', 'NC-GYM-CARD-PROOF-1050, NC-GYM-CARD-PROOF-1051, ')), 'o'])
settle('src/proof/digest.rs', ['o', 'o'])
settle('src/proof/report_cmd.rs', ['t'])
settle('src/proof/run_cmd.rs', [lambda o, t: 'use super::args::{EpochSelection, KillChoice, RunArgs, WorldChoice};\nuse super::check::{io_error, not_followed};\n'])
settle('tests/proof-core.rs', [lambda o, t: '''//! directory whose run has lost its stream. `versions` holds what rules version 2 adds, `fees` what version 3 adds,
//! `expiry` what version 4 adds, `change` what version 5 and a year that changes its rules add, and `order` which of
//! several refusals `export`, `check` and `report` make.
'''])
settle('tests/proof-core/versions.rs', ['o'] * 5)
settle('tests/proof-matrix.rs', [lambda o, t: t + o, rep(('of_payments_and_of_limits', 'of_payments_of_fees_and_of_limits'))])
