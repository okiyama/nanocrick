#!/usr/bin/env python3
"""Plants, behind NC_PLANT=<name>, the defects of what landing fix-export added. Run after plants6.py of the lane, which defines
`planted` in export_cmd.rs. Usage: plants-land.py <scratch tree>."""
import sys
R = sys.argv[1] + '/gym/card-year/src/proof/'
def sub(f, a, b):
    t = open(R + f).read(); assert t.count(a) == 1, (f, a, t.count(a)); open(R + f, 'w').write(t.replace(a, b))
P = 'super::export_cmd::planted'
sub('export_cmd.rs', 'fn planted(name: &str)', 'pub(crate) fn planted(name: &str)')
# without-<file>: the file is left out of the names of a run directory.
sub('export_cmd.rs', '.filter(|name| *name != rundir::EXPORT)', '.filter(|name| *name != rundir::EXPORT && !planted(&format!("without-{name}")))')
sub('epochs.rs', 'Some(Line::Changed) => return', f'Some(Line::Changed) if {P}("changed-ignored") => {{}}\n                Some(Line::Changed) => return')
sub('epochs.rs', '["changed"] => Some(Line::Changed)', f'["changed"] if !{P}("changed-malformed") => Some(Line::Changed)')
sub('image.rs', '    let Pair { mut valid, damaged, foreign } = pair;', f'    let evidence = match evidence {{\n        Some(Err(e)) if {P}("evidence-first") => return Err(e),\n        other => other,\n    }};\n    let Pair {{ mut valid, damaged, foreign }} = pair;')
