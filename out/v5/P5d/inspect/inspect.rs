// The inspector's wrong facts for the judge: each changes something in the complete comparison over Z, in memory, and
// prints what the judge answers. Nothing is asserted; the answers are read from the output (`--nocapture`).
use super::judged::{lines, run, world};
use nc_gym_card::proof::change::judge::{judge, outcome, Compared, Comparison};
use nc_gym_card::proof::change::record::LifePhase;
use nc_gym_card::proof::change::runs::{KillPlace, RunId};

fn says(name: &str, change: impl FnOnce(&mut Compared)) {
    let mut comparison = world().whole.clone();
    change(&mut comparison.streams[0]);
    let findings = judge(&comparison);
    let of = |failed: bool| findings.iter().filter(|f| f.failed == failed).map(|f| f.line).collect::<std::collections::BTreeSet<_>>();
    let (failed, missed) = (of(true), of(false));
    println!("FACT | {name} | {} | failed {failed:?} | not met {missed:?}", outcome(&findings).name());
}

fn equal_runs(c: &mut Compared) -> impl Iterator<Item = &mut nc_gym_card::proof::change::runs::Run> {
    c.runs.iter_mut().filter(|run| !matches!(run.id, RunId::N(_)))
}

#[test]
fn what_the_judge_answers_to_wrong_facts() {
    says("F0 nothing changed", |_| {});
    says("F1 the table of epoch 20 is gone from the oracle, T0 and every run that must be equal", |c| {
        c.oracle.as_mut().unwrap().tables.remove(&20);
        equal_runs(c).for_each(|run| drop(run.outputs.tables.remove(&20)));
    });
    says("F1b every table of a barrier is gone from the oracle, T0 and every run that must be equal", |c| {
        c.oracle.as_mut().unwrap().tables.clear();
        equal_runs(c).for_each(|run| run.outputs.tables.clear());
    });
    says("F1c the table of epoch 20 is gone from T1-20 alone", |c| drop(run(c, RunId::T1(20)).outputs.tables.remove(&20)));
    says("F1d the table of epoch 20 is gone from T0 alone", |c| drop(run(c, RunId::T0).outputs.tables.remove(&20)));
    says("F3 in T2-restore a second life of version 5, not the first, is the one killed in the restore of E", |c| {
        let lives = &mut run(c, RunId::T2(KillPlace::Restore)).lives;
        let mut read = lives[2].clone();
        let (epoch, position) = read.text.as_ref().unwrap().restored.unwrap();
        assert_eq!(epoch, 53);
        (read.signal, read.exit, read.killed_in, read.landed) = (Some(9), None, Some(LifePhase::Reading), true);
        let text = read.text.as_mut().unwrap();
        (text.stopped, text.ended, text.records, text.cut, text.reached, text.phase, text.committed) = (None, None, None, true, Some(position + 1), Some(LifePhase::Reading), None);
        lives.insert(1, read);
    });
    says("F8 the life that resumes after the kill behind epoch 54 reads one record and no more", |c| {
        let life = &mut run(c, RunId::T2(KillPlace::After)).lives[2];
        life.text.as_mut().unwrap().records = Some(1);
    });
    says("F9 a life of N2 and one of N3 come from another executable", |c| {
        run(c, RunId::N(2)).lives[1].executable[0] ^= 1;
        run(c, RunId::N(3)).lives[0].executable[0] ^= 1;
    });
    says("F9b a life of N2 has another batch size", |c| run(c, RunId::N(2)).lives[1].arguments.iter_mut().for_each(|a| *a = a.replace("/b1/", "/b2/")));
    says("F10 the throughout run says that it began with a table that is not empty", |c| run(c, RunId::T0).lives[0].text.as_mut().unwrap().table = Some([7; 32]));
    says("F10b the throughout run says that it read one record less than the stream has", |c| *run(c, RunId::T0).lives[0].text.as_mut().unwrap().records.as_mut().unwrap() -= 1);
    says("F10c the throughout run applied version 4", |c| run(c, RunId::T0).lives[0].text.as_mut().unwrap().rules = 4);
    says("F19 the first part of T1-20 says stopped = 20, and its last phase is the commit of 20, never closed", |c| {
        let text = run(c, RunId::T1(20)).lives[0].text.as_mut().unwrap();
        (text.phase, text.committed) = (Some(LifePhase::Commit(20)), Some(19));
    });
    says("F31 after the kill in the commit of E the next restore ends at E", |c| {
        let lives = &mut run(c, RunId::T2(KillPlace::Commit)).lives;
        let at_e = lives[2].text.as_ref().unwrap().restored.unwrap();
        lives[1].text.as_mut().unwrap().restored = Some(at_e);
    });
    says("F32 the kill while reading came after the CHECKPOINT of E was read", |c| {
        let next = c.facts.barrier(53).unwrap().next;
        run(c, RunId::T2(KillPlace::Reading)).lives[0].text.as_mut().unwrap().reached = Some(next);
    });
    says("F33 T1-53 has the lives of N4: its first part stops behind the first LIMIT_SET", |c| {
        let lives = run(c, RunId::N(4)).lives.clone();
        run(c, RunId::T1(53)).lives = lives;
    });
    says("F34 the run called T1-7 has the lives of T1-8", |c| {
        let lives = run(c, RunId::T1(8)).lives.clone();
        run(c, RunId::T1(7)).lives = lives;
    });
    says("F38 N3 answers not open only to a request before its E", |c| {
        let e = c.facts.barrier(53).unwrap().next;
        let before = c.facts.requests.iter().find(|r| r.position < e && r.code == 1).map(|r| r.slot);
        let mut same = run(c, RunId::T0).responses.clone();
        println!("     (a request before E approved by T0: {before:?})");
        if let Some(slot) = before {
            same.insert(slot, 3);
        }
        run(c, RunId::N(3)).responses = same;
    });
    says("F39 N1 has the outputs of T0, byte for byte, and its own responses", |c| {
        let same = run(c, RunId::T0).outputs.clone();
        run(c, RunId::N(1)).outputs = same;
    });
    for (what, from, to) in [("F41a a life of T1-9 has --check-invariants", "--unchecked-change", "--unchecked-change\u{0}--check-invariants"), ("F41b a life of T1-9 verifies ownership", "/v0+", "/v1+"), ("F41c a life of T1-9 has another tail", "+0,0,0x0000000000000000", "+1,0,0x0000000000000000")] {
        says(what, |c| {
            let life = &mut run(c, RunId::T1(9)).lives[1];
            life.arguments = life.arguments.iter().flat_map(|a| a.replace(from, to).split('\u{0}').map(str::to_owned).collect::<Vec<_>>()).collect();
        });
    }
    says("F41d a life of T1-9 keeps no images", |c| {
        let life = &mut run(c, RunId::T1(9)).lives[1];
        let at = life.arguments.iter().position(|a| a == "--keep-images").unwrap();
        life.arguments.drain(at..at + 2);
    });
    says("F42 the oracle was asked, and there is no throughout run", |c| c.runs.retain(|run| run.id != RunId::T0));
    says("F43 a life of T1-9 ended by signal 9 that nobody planned, and its record is that of an orderly life", |c| {
        let life = &mut run(c, RunId::T1(9)).lives[1];
        (life.signal, life.exit) = (Some(9), None);
    });
    says("F44 T3 changes to version 5 once only: its lives are those of T1-53", |c| {
        let lives = run(c, RunId::T1(53)).lives.clone();
        run(c, RunId::T3).lives = lives;
    });
    says("F45 the second part of T1-20 begins at the right table and position and says it read no record", |c| {
        let text = run(c, RunId::T1(20)).lives[1].text.as_mut().unwrap();
        (text.first, text.records) = (None, Some(0));
    });
    let none = Comparison::default();
    let findings = judge(&none);
    println!("FACT | F16 a comparison without a stream | {} | {:?}", outcome(&findings).name(), lines(&findings));
}

/// SWITCH-032: what the independent oracle leaves at epoch 61 of Y1 when it begins with a table of zero bytes at the record
/// after the CHECKPOINT of epoch 38, with the run tag of the page put in as the lane's own test does it.
#[test]
fn n3_from_a_table_of_zero_bytes_by_the_oracle() {
    use nc_gym_card::proof::compare::payments::{limits::RUN_TAG, outputs_of};
    let d = super::scratch("insp-n3");
    let stream = super::comparison::made(&d, "Y1", &super::example("Y1"));
    let after = stream.records.iter().position(|r| r.status_flag == nanocrick::abi::status::CHECKPOINT && r.sequence_id == 38).unwrap() + 1;
    let tables = outputs_of(&mut nc_gym_card::proof::predict::model(&stream.manifest).unwrap(), &stream.records[after..]).tables;
    let mut last = tables[&61].clone();
    println!("FACT | N3 by the oracle from zero bytes: tag bytes of the table at epoch 61 before the page's tag is put in: {:02x?}", &last[..8]);
    last[..8].copy_from_slice(&RUN_TAG.to_le_bytes());
    println!("FACT | N3 by the oracle from zero bytes, epoch 61: {}", super::hex(&last));
    let mut first = tables[&39].clone();
    first[..8].copy_from_slice(&RUN_TAG.to_le_bytes());
    println!("FACT | N3 by the oracle from zero bytes, epoch 39: {}", super::hex(&first));
}
