#!/usr/bin/env python3
"""plants-insp.py CLONE apply : the inspector's plants, each behind the variable PLANT of the process (as the author's
plants.py does it, and none of them repeats one of that file). `run-plants.sh` runs the whole test program once for each."""
import sys
R, cmd = sys.argv[1:3]
C = R + '/gym/card-year/'
on = lambda n: f'crate::plant("{n}")'
S = 'src/proof/change.rs'; J = 'src/proof/change/judge.rs'; X = 'src/proof/change/runs.rs'
W = 'src/proof/change/record.rs'; T = 'src/proof/change/report.rs'; P = 'src/proof/probe.rs'; L = 'src/proof/life.rs'
EDITS = [
 ('src/lib.rs', 'pub mod world;\n', 'pub mod world;\n/// Whether this defect is switched on.\npub fn plant(name: &str) -> bool {\n    std::env::var("PLANT").is_ok_and(|v| v == name)\n}\n'),
 # --- how a life is started, and what it applies after a restore
 # THIRD-LIFE-IS-4: the life that resumes after a kill in the second part applies version 4.
 # STARTS-5-SAYS-4: every life applies version 5; one planned with version 4 says 4 in its record.
 # LIE: the same, but only in a first part that stops at an offered barrier (the forgery that the design says passes).
 # STOPS-LATE: a first life with version 4 and no kill stops one epoch after the one planned.
 # IMAGE-GONE: the newest image is removed before life 1, so that it resumes from the barrier before.
 (X, "        let found = image::newest(dir)?;\n        let stood = found.as_ref().map(|(_, image)| stood(image, &stream.constants));\n",
     "        if " + on('IMAGE-GONE') + " && n == 1 {\n            if let Some((path, _)) = image::newest(dir)? {\n                std::fs::remove_file(&path).map_err(|e| io_error(&path, &e))?;\n            }\n        }\n"
     "        let found = image::newest(dir)?;\n        let stood = found.as_ref().map(|(_, image)| stood(image, &stream.constants));\n"
     "        let offered = planned.stop.is_some_and(|stop| {\n            let at = stream.records.iter().position(|r| r.status_flag == nanocrick::abi::status::CHECKPOINT && r.sequence_id == stop).unwrap_or(0);\n            !stream.records[..at].iter().any(|r| r.status_flag == nanocrick::abi::status::NORMAL && r.category_code == RecordKind::LimitSet.code())\n        });\n"
     "        let lies = planned.version == BEFORE && (" + on('STARTS-5-SAYS-4') + " || " + on('LIE') + " && offered);\n"
     "        let version = if lies { AFTER } else if " + on('THIRD-LIFE-IS-4') + " && n == 2 { BEFORE } else { planned.version };\n"
     "        let stop = planned.stop.map(|e| if " + on('STOPS-LATE') + " && n == 0 && planned.kill.is_none() && planned.version == BEFORE { e + 1 } else { e });\n"),
 (X, "plan: Plan { kill: planned.kill, topology: one_stage(planned.version), tail: Tail::default() },", "plan: Plan { kill: planned.kill, topology: one_stage(version), tail: Tail::default() },"),
 (X, "            stop_at_epoch: planned.stop,\n            apply_rules: (planned.version != AFTER).then_some(planned.version),", "            stop_at_epoch: stop,\n            apply_rules: (version != AFTER).then_some(version),"),
 (X, "let (ended, stderr) = run_life(&mut args.command(&self.executable.path), dir, self.quiet)?;", "let (ended, stderr) = run_life(args.command(&self.executable.path).env(\"SAYS\", if lies { \"4\" } else { \"\" }), dir, self.quiet)?;"),
 (W, "constants.rules_version(), LifePhase::Restore(on_disk)", "if std::env::var(\"SAYS\").is_ok_and(|v| v == \"4\") { 4 } else { constants.rules_version() }, LifePhase::Restore(on_disk)"),
 # T0-RESTARTED: the throughout run is two lives.
 (S, "let t0 = PlannedRun { id: RunId::T0, lives: vec![runs::whole(crate::run::change::AFTER, None)] };",
     "let mut t0 = PlannedRun { id: RunId::T0, lives: vec![runs::whole(crate::run::change::AFTER, None)] };\n        if " + on('T0-RESTARTED') + " {\n            t0.lives.insert(0, runs::whole(crate::run::change::AFTER, Some(2)));\n        }"),
 # --- where a kill lands
 # KILL-AFTER-IN-FIRST-PART: the kill "after the commit" is planned in the first part, after the commit of the barrier it stops at.
 # AFTER-KILL-EARLY: the kill after a commit is aimed at the epoch before the first one with a count.
 (X, "            let cut = killed(new(None), KillClass::Commit, counted, KillIndex::After);\n            runs.push(run(RunId::T2(KillPlace::After), vec![part, cut, new(None)]));",
     "            let cut = killed(new(None), KillClass::Commit, if " + on('AFTER-KILL-EARLY') + " { counted - 1 } else { counted }, KillIndex::After);\n"
     "            if " + on('KILL-AFTER-IN-FIRST-PART') + " {\n                runs.push(run(RunId::T2(KillPlace::After), vec![killed(part, KillClass::Commit, last, KillIndex::After), new(None), new(None)]));\n            } else {\n                runs.push(run(RunId::T2(KillPlace::After), vec![part, cut, new(None)]));\n            }"),
 # COMMIT-KILL-LATE: the kill in the commit of E falls at call 9, not at the first storage call.
 (X, "KillIndex::At(FIRST_STORAGE_CALL)), part, new(None)]", "KillIndex::At(if " + on('COMMIT-KILL-LATE') + " { 9 } else { FIRST_STORAGE_CALL })), part, new(None)]"),
 # READING-KILL-AT-E: the kill while reading falls at the pull of the CHECKPOINT of E itself.
 (X, "        let middle = before + (end - before) / 2;", "        let middle = if " + on('READING-KILL-AT-E') + " { end } else { before + (end - before) / 2 };"),
 # --- the life record
 # COMMIT-CLOSED-EARLY: the lines of a closed commit are written when the commit opens (a record before the fact).
 (P, "                self.write_down(|account| account.phase(LifePhase::Commit(epoch_id)));",
     "                self.write_down(|account| account.phase(LifePhase::Commit(epoch_id)));\n                if " + on('COMMIT-CLOSED-EARLY') + " {\n                    let position = self.position;\n                    self.write_down(|account| account.reached(position).and_then(|()| account.phase(LifePhase::Reading)));\n                }"),
 (P, "        self.write_down(|account| account.reached(header.ingress_record_offset).and_then(|()| account.phase(LifePhase::Reading)));",
     "        if !" + on('COMMIT-CLOSED-EARLY') + " {\n            self.write_down(|account| account.reached(header.ingress_record_offset).and_then(|()| account.phase(LifePhase::Reading)));\n        }"),
 # REACHED-ONE-MORE: a life killed after a commit says that it reached one position more than it did.
 (P, "        let reached = if matches!(self.stage, Stage::Restoring(_)) { 0 } else { self.position };",
     "        let reached = if matches!(self.stage, Stage::Restoring(_)) { 0 } else { self.position + u64::from(" + on('REACHED-ONE-MORE') + " && evidence.phase == Phase::After) };"),
 # NEVER-LOOKS-AGAIN: the records are not hashed again before the comparison is judged.
 (X, "    pub fn look_again(&self, stream: &Stream, name: &str, run: &mut Run) {\n", "    pub fn look_again(&self, stream: &Stream, name: &str, run: &mut Run) {\n        if " + on('NEVER-LOOKS-AGAIN') + " {\n            return;\n        }\n"),
 # --- the refusals
 # RAW-RECORD-TOUCHES: `--raw` beside `--life-record` is refused with 64 after the record file was created.
 (L, "    if args.raw && args.life_record.is_some() {\n", "    if args.raw && args.life_record.is_some() {\n        if " + on('RAW-RECORD-TOUCHES') + " {\n            let _ = std::fs::File::create(args.life_record.as_ref().expect(\"given\"));\n        }\n"),
 # --- the comparison with the oracle
 # ORACLE-IS-T0: the suite takes as the oracle's outputs those of its own throughout run.
 (S, "        let compared = compared(&stream, facts, Some(outputs_of_the_oracle(&stream)?), vec![run]);",
     "        let oracle = if " + on('ORACLE-IS-T0') + " { run.outputs.clone() } else { outputs_of_the_oracle(&stream)? };\n        let compared = compared(&stream, facts, Some(oracle), vec![run]);"),
 # MISSING-TABLE-IS-EQUAL: a table that one of two runs lacks is no difference.
 (J, "    if let Some(epoch) = epochs.into_iter().find(|epoch| required.tables.get(epoch) != found.tables.get(epoch)) {",
     "    let lacks = |epoch: &&u64| " + on('MISSING-TABLE-IS-EQUAL') + " && (required.tables.get(epoch).is_none() || found.tables.get(epoch).is_none());\n    if let Some(epoch) = epochs.into_iter().find(|epoch| !lacks(epoch) && required.tables.get(epoch) != found.tables.get(epoch)) {"),
 # INVARIANTS-T1-ONLY: the invariants are looked for in T1 alone, not in the killed changes nor in T3.
 (X, "        let compared = matches!(id, RunId::T1(_) | RunId::T2(_) | RunId::T3);", "        let compared = matches!(id, RunId::T1(_)) || !" + on('INVARIANTS-T1-ONLY') + " && matches!(id, RunId::T2(_) | RunId::T3);"),
 # --- N3
 # N3-KEEPS-WORLD: the emptied table keeps the whole WORLD slot, not the 8 bytes of the run tag.
 (X, "    table[8..].fill(0);", "    table[if " + on('N3-KEEPS-WORLD') + " { 64 } else { 8 }..].fill(0);"),
 # --- the report
 # REPORT-SWAPS-SINKS: the report gives the digest of the dead letters as that of egress and the reverse.
 (T, "hex(&found.egress), found.records.0, hex(&found.dlq), found.records.1));",
     "hex(if " + on('REPORT-SWAPS-SINKS') + " { &found.dlq } else { &found.egress }), found.records.0, hex(if " + on('REPORT-SWAPS-SINKS') + " { &found.egress } else { &found.dlq }), found.records.1));"),
 # REPORT-NO-RULES: the report leaves out of each life its version, where its restore ended and its table.
 (T, "    if let Some(text) = &life.text {\n        parts.push(format!(\"rules {}\", text.rules));\n        parts.push(text.restored.map_or(\"its restore did not end\".into(), |(epoch, position)| format!(\"restored epoch {epoch} position {position}\")));\n        parts.extend(text.table.map(|table| format!(\"table {}\", hex(&table))));\n",
     "    if let Some(text) = &life.text {\n        if !" + on('REPORT-NO-RULES') + " {\n            parts.push(format!(\"rules {}\", text.rules));\n            parts.push(text.restored.map_or(\"its restore did not end\".into(), |(epoch, position)| format!(\"restored epoch {epoch} position {position}\")));\n            parts.extend(text.table.map(|table| format!(\"table {}\", hex(&table))));\n        }\n"),
 # --- added later
 # LIMIT-DEAD-ALWAYS: the first part of N4 counts as having dead-lettered the first LIMIT_SET, whatever it did.
 (X, '    let Some(first) = Facts::first_limit(&stream.notes).and_then(|at| stream.records.get(at as usize)) else { return Ok(false) };\n',
     '    if crate::plant("LIMIT-DEAD-ALWAYS") {\n        return Ok(true);\n    }\n    let Some(first) = Facts::first_limit(&stream.notes).and_then(|at| stream.records.get(at as usize)) else { return Ok(false) };\n'),
 # ALWAYS-FRESH: a run counts as made over an empty directory, whatever the directory held.
 (X, '        let fresh = std::fs::read_dir(&dir).map_err(|e| io_error(&dir, &e))?.count() == 2;',
     '        let fresh = std::fs::read_dir(&dir).map_err(|e| io_error(&dir, &e))?.count() == 2 || crate::plant("ALWAYS-FRESH");'),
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
