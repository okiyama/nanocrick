// lane: proof-change
//! The report of a comparison (`SWITCH-042`, `SWITCH-049`, `SWITCH-050`).

use super::judge::{outcome, shows_a_year, Comparison, Compared, Finding, Outcome};
use super::runs::{stamp, Life, Outputs, Run, RunId};
use crate::proof::common::hex;

/// The sentences of `SWITCH-049`.
pub const LIMITS_OF_IT: [&str; 3] = [
    "the change was tried only at barriers before the first record of kind 6",
    "the version of a first part is attested by the program that applied it, in the record of its life, and no byte of the table at the change shows it",
    "forged evidence, and a program made to deceive, are outside what this comparison shows",
];

/// The lines of the report.
// @spec NC-GYM-CARD-PROOF-1307, NC-GYM-CARD-RULES-SWITCH-042, NC-GYM-CARD-RULES-SWITCH-049, NC-GYM-CARD-RULES-SWITCH-050
pub fn report(comparison: &Comparison, findings: &[Finding]) -> Vec<String> {
    let result = outcome(findings);
    let mut lines = vec![];
    for stream in &comparison.streams {
        of_stream(stream, &mut lines);
    }
    lines.extend(LIMITS_OF_IT.map(|sentence| format!("note: {sentence}")));
    lines.push(if shows_a_year(comparison, result) {
        "the claim is shown for a year".into()
    } else {
        "the claim is not shown for a year".into()
    });
    let mut missing: Vec<&str> = findings.iter().filter(|f| !f.failed).map(|f| f.line).collect();
    missing.sort_unstable();
    missing.dedup();
    lines.extend(findings.iter().filter(|f| !f.failed).map(|f| format!("not met {}: {}", f.line, f.text)));
    lines.push(match result {
        Outcome::Incomplete => format!("comparison: incomplete: {}", missing.join(", ")),
        other => format!("comparison: {}", other.name()),
    });
    lines
}

fn of_stream(stream: &Compared, lines: &mut Vec<String>) {
    let name = &stream.name;
    lines.push(format!("stream {name}: SHA-256 {}, {} days, {} records, {} barriers", hex(&stream.sha256), stream.facts.days, stream.facts.records, stream.facts.barriers.len()));
    lines.extend(stream.parameters.lines().map(|line| format!("stream {name}: {line}")));
    let tried: Vec<String> = stream.changed().filter_map(|(run, e)| matches!(run.id, RunId::T1(_)).then(|| stream.facts.barrier(e).map(|b| format!("{e} ({})", stamp(b)))).flatten()).collect();
    lines.push(format!("stream {name}: changed at each of the epochs {}", tried.join(", ")));
    let reference = stream.run(RunId::T0).map(|run| &run.outputs);
    for run in &stream.runs {
        of_run(name, run, reference.filter(|_| run.id != RunId::T0), lines);
    }
}

fn of_run(stream: &str, run: &Run, reference: Option<&Outputs>, lines: &mut Vec<String>) {
    let what = format!("run {stream}-{}", run.id);
    lines.extend(run.lives.iter().enumerate().map(|(n, life)| format!("{what} life {n}: {}", of_life(life))));
    let found = &run.outputs;
    // What is not listed is what the throughout run has.
    let differing = found.tables.iter().filter(|(epoch, table)| reference.is_none_or(|r| r.tables.get(epoch) != Some(table)));
    let before = lines.len();
    lines.extend(differing.map(|(epoch, table)| format!("{what} table {epoch}: {}", hex(table))));
    let differ = lines.len() - before;
    if reference.is_some() {
        lines.push(format!("{what} tables: {} as in T0, {differ} listed", found.tables.len() - differ));
    }
    let last = found.last.map_or("none".into(), |table| hex(&table));
    lines.push(format!("{what} last table {last}, egress {} of {} records, dead letters {} of {} records", hex(&found.egress), found.records.0, hex(&found.dlq), found.records.1));
}

/// The record of a life in one line.
// @spec NC-GYM-CARD-RULES-SWITCH-018, NC-GYM-CARD-RULES-SWITCH-045
fn of_life(life: &Life) -> String {
    let mut parts = vec![format!("executable {}", hex(&life.executable)), format!("arguments `{}`", life.arguments.join(" "))];
    if let Some(text) = &life.text {
        parts.push(format!("rules {}", text.rules));
        parts.push(text.restored.map_or("its restore did not end".into(), |(epoch, position)| format!("restored epoch {epoch} position {position}")));
        parts.extend(text.table.map(|table| format!("table {}", hex(&table))));
        parts.extend(text.first.map(|first| format!("first record {first}")));
        parts.extend(text.records.map(|records| format!("{records} records")));
        parts.extend(text.stopped.map(|epoch| format!("stopped at epoch {epoch}")));
        parts.extend(text.ended.map(|position| format!("read the stream to its end at {position}")));
        if let (Some(signal), Some(phase), Some(reached)) = (life.signal, text.phase, text.reached) {
            parts.push(format!("killed by signal {signal} in the phase {phase} at position {reached}"));
        }
    } else {
        parts.push("no record".into());
    }
    parts.extend(life.exit.map(|code| format!("exit {code}")));
    parts.push(format!("record {}", hex(&life.record_sha256)));
    parts.join(", ")
}
