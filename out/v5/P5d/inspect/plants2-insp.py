#!/usr/bin/env python3
"""plants2-insp.py CLONE apply : a second set of the inspector's plants, in the judge and the report alone: each drops one
clause of a line. Behind the variable PLANT, as plants-insp.py."""
import sys
R, cmd = sys.argv[1:3]
C = R + '/gym/card-year/'
on = lambda n: f'crate::plant("{n}")'
S = 'src/proof/change.rs'; J = 'src/proof/change/judge.rs'; T = 'src/proof/change/report.rs'
EDITS = [
 ('src/lib.rs', 'pub mod world;\n', 'pub mod world;\n/// Whether this defect is switched on.\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
 # T0-ONE-LIFE-ONLY (SWITCH-013): the throughout run is any one life that was not killed, whatever its version, its
 # beginning, its end and the number of its records.
 (J, "let whole = |t: &LifeText| t.rules == AFTER &&", "let whole = |t: &LifeText| " + on('T0-ONE-LIFE-ONLY') + " || t.rules == AFTER &&"),
 # NO-LINE-NUMBERS (SWITCH-036, PROOF-1306): an incomplete comparison is reported without the numbers of its lines.
 (S, 'report.unavailable = Some(format!("the comparison is incomplete: {}", lines.join(", ")));',
     'report.unavailable = Some(if ' + on('NO-LINE-NUMBERS') + ' { "the comparison is incomplete".into() } else { format!("the comparison is incomplete: {}", lines.join(", ")) });'),
 (T, '        Outcome::Incomplete => format!("comparison: incomplete: {}", missing.join(", ")),',
     '        Outcome::Incomplete if ' + on('NO-LINE-NUMBERS') + ' => "comparison: incomplete".into(),\n        Outcome::Incomplete => format!("comparison: incomplete: {}", missing.join(", ")),'),
 (T, '    lines.extend(findings.iter().filter(|f| !f.failed).map(|f| format!("not met {}: {}", f.line, f.text)));',
     '    lines.extend(findings.iter().filter(|f| !f.failed && !' + on('NO-LINE-NUMBERS') + ').map(|f| format!("not met {}: {}", f.line, f.text)));'),
 # LONG-NEEDS-NO-FIRST (SWITCH-025): a stream of more than 92 days needs no change at its first and last offered barrier.
 (J, "        [first, last].into_iter().flatten().all(|e| tried.contains(e)) && (!facts.has_july() || in_july(&tried))",
     "        (" + on('LONG-NEEDS-NO-FIRST') + " || [first, last].into_iter().flatten().all(|e| tried.contains(e))) && (!facts.has_july() || in_july(&tried))"),
 # KILL-026-ANYWHERE (SWITCH-026): a kill while reading counts wherever it fell, and one in the commit of E whatever the
 # next restore ended at.
 (J, "t.reached.is_some_and(|reached| reached < checkpoint),", "t.reached.is_some_and(|reached| " + on('KILL-026-ANYWHERE') + " || reached < checkpoint),"),
 (J, "restored(next).is_some_and(|epoch| epoch < e),", "restored(next).is_some_and(|epoch| " + on('KILL-026-ANYWHERE') + " || epoch < e),"),
 # T3-ONCE (SWITCH-027): one change to version 5 is enough for the run back and forth.
 (J, "texts.len() == run.lives.len() && changes >= 2 &&", "texts.len() == run.lives.len() && changes >= if " + on('T3-ONCE') + " { 1 } else { 2 } &&"),
 # STOP-NOT-OFFERED (SWITCH-028): the first part of a changed run may stop at a barrier that is not offered.
 (J, "let Some(e) = stop.stopped.filter(|e| facts.offered.contains(e)) else {", "let Some(e) = stop.stopped.filter(|e| " + on('STOP-NOT-OFFERED') + " || facts.offered.contains(e)) else {"),
 # ARGS-LOOSE (SWITCH-029): lives may differ in --check-invariants, --keep-images and --pause-at.
 (J, "    args.plan.kill = None;\n", "    args.plan.kill = None;\n    if " + on('ARGS-LOOSE') + " {\n        (args.check_invariants, args.keep_images, args.pause_at) = (false, None, None);\n    }\n"),
 # N-NEEDS-NO-TABLES (SWITCH-012): a run that must differ need not have a table at every barrier. (Control: the lane's
 # test removes one and asks for the line.)
 (J, "        if run.outputs.tables.len() != facts.barriers.len() {", "        if run.outputs.tables.len() != facts.barriers.len() && !" + on('N-NEEDS-NO-TABLES') + " {"),
]
if cmd == 'apply':
    bad = 0
    for f, x, y in EDITS:
        t = open(C + f).read()
        if t.count(x) != 1:
            bad = 1
            print('NO', f, t.count(x), x[:90])
        open(C + f, 'w').write(t.replace(x, y))
    sys.exit(bad)
