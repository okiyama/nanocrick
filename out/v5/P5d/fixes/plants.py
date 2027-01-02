#!/usr/bin/env python3
"""plants.py CLONE : applies the inspector's plants (inspect/plants-insp.py, plants2-insp.py) and those below to a scratch
clone, each behind the variable PLANT, a list with commas. Never in the worktree. An edit of the inspector's that no longer
finds its place is given anew here (REPLACED)."""
import re, sys
R = sys.argv[1]; assert 'cy-scratch' in R
C = R + '/gym/card-year/'; D = '/home/julian/projects/nanocrick-notes/out/v5/P5d/inspect/'
def edits(name):
    text = open(D + name).read().split("if cmd == 'apply':")[0].replace('R, cmd = sys.argv[1:3]', f'R = {R!r}')
    found = {}; exec(text, found); return found['EDITS']
LIB = ('src/lib.rs', 'pub mod world;\n', 'pub mod world;\n/// Whether this defect is switched on.\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v.split(\',\').any(|p| p == name))\n}\n')
on = lambda n: f'crate::plant("{n}")'
S = 'src/proof/change.rs'; J = 'src/proof/change/judge.rs'; W = 'src/proof/change/record.rs'
OWN = [
 LIB,
 # ORACLE-IS-T0, in the function that the suite and the tests share.
 (S, '    Ok(compared(stream, facts, Some(outputs_of_the_oracle(stream)?), vec![run]))', '    let oracle = if ' + on('ORACLE-IS-T0') + ' { run.outputs.clone() } else { outputs_of_the_oracle(stream)? };\n    Ok(compared(stream, facts, Some(oracle), vec![run]))'),
 # T0-RESTARTED likewise.
 (S, '    let run = maker.make(stream, &t0)?;', '    let mut t0 = t0;\n    if ' + on('T0-RESTARTED') + ' {\n        t0.lives.insert(0, runs::whole(crate::run::change::AFTER, Some(2)));\n    }\n    let run = maker.make(stream, &t0)?;'),
 # N-NEEDS-NO-TABLES, now for every run and the oracle: the check of finding 3 switched off.
 (J, '        if !outputs.tables.keys().eq(', '        if !' + on('NO-TABLES-NEEDED') + ' && !outputs.tables.keys().eq('),
 # RULES-FROM-REQUEST (SWITCH-018): a life writes the version that its command line asks for, 5 when it asks for none.
 (W, 'else { constants.rules_version() }', 'else if ' + on('RULES-FROM-REQUEST') + ' { std::env::args().skip_while(|a| a != "--apply-rules").nth(1).map_or(5, |v| v.parse().unwrap_or(5)) } else { constants.rules_version() }'),
 # JULY-NOT-NEEDED (SWITCH-025): a long stream needs no change in July.
 (J, '(!facts.has_july() || in_july(&tried))', '(' + on('JULY-NOT-NEEDED') + ' || !facts.has_july() || in_july(&tried))'),
 # LATE-STAGES (finding 1): the engine starts each stage 60 ms after the one before. In the clone alone.
 ('../../crates/nanocrick-core/src/pipeline/exec.rs', '                s.spawn(move || {\n                    let r = run_stage', '                if std::env::var("PLANT").is_ok_and(|v| v.contains("LATE-STAGES")) {\n                    std::thread::sleep(std::time::Duration::from_millis(60));\n                }\n                s.spawn(move || {\n                    let r = run_stage'),
 # COUNT-AT-ONCE (finding 1): the test counts the tasks at once, as it did at 78a4db83.
 ('tests/proof-change.rs', '    while since.elapsed() < Duration::from_millis(300) {', '    while since.elapsed() < Duration::from_millis(300) && !nc_gym_card::plant("COUNT-AT-ONCE") {'),
]
skip = ('ORACLE-IS-T0', 'T0-RESTARTED', 'N-NEEDS-NO-TABLES')
bad = 0
for f, x, y in [e for e in edits('plants-insp.py') + edits('plants2-insp.py') if e[0] != 'src/lib.rs' and not any(s in e[2] for s in skip)] + OWN:
    t = open(C + f).read()
    if t.count(x) != 1:
        bad = 1; print('NO', f, t.count(x), x[:90])
    open(C + f, 'w').write(t.replace(x, y))
sys.exit(bad)
