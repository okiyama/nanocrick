// lane: proof-core
//! `card-year report` (`proof-design.md` §2).

use super::args::{ImageSource, ReportArgs, ReportKind};
use super::common::print;
use super::digest::{StateCounts, FLAGS};
use super::epochs::Epochs;
use super::image::{check_belongs, damaged, newest, Image, RunTag, UNTAGGED};
use super::{CommandEnd, ProofError};
use super::rundir::EPOCHS;
use crate::run::{check_inputs, error::MANIFEST, run_constants, Options};
use crate::wire::{RULES_VERSIONS, format_date, response, state, statement_flags, ApprovalSlot, RunConstants, StatementSlot, STATEMENT_IS_CUT};
use crate::world::Manifest;
use nanocrick::NcError;
use std::io::Write;
use std::path::Path;

/// The manifest of `--manifest FILE`. One that the reader refuses is `CARD-E-MANIFEST`, as in a run directory, and when
/// its rules version is unknown the message names that, whatever line the reader stopped at.
// @spec NC-GYM-CARD-PROOF-666
pub(super) fn manifest_file(path: &Path) -> Result<Manifest, ProofError> {
    Manifest::read(path).map_err(|e| {
        let e = ProofError::from(e);
        if e.exit != 65 {
            return e;
        }
        let text = std::fs::read(path).unwrap_or_default();
        let text = String::from_utf8_lossy(&text);
        let version = text.lines().find_map(|line| line.strip_prefix("rules_version = "));
        let unknown = version.filter(|v| !v.parse().is_ok_and(|v: u32| RULES_VERSIONS.contains(&v)));
        let message = unknown.map(|v| {
            format!("{}: rules_version is {v}, this program follows {} to {}", path.display(), RULES_VERSIONS.start(), RULES_VERSIONS.end())
        });
        ProofError::refusal(MANIFEST, message.unwrap_or(e.message))
    })
}

/// The image to render and its manifest. Of a run directory it prints the damaged savepoint files and, when the image
/// may not be the last state committed, which one it is; an image older than the last commit is a failed check
/// (§2, *A damaged savepoint file under `report`*).
// @spec NC-GYM-CARD-PROOF-742, NC-GYM-CARD-PROOF-743, NC-GYM-CARD-PROOF-744, NC-GYM-CARD-PROOF-745, NC-GYM-CARD-PROOF-746
// @spec NC-GYM-CARD-PROOF-666
fn read(source: &ImageSource, out: &mut dyn Write, end: &mut CommandEnd) -> Result<(Image, Manifest), ProofError> {
    let refuse = |code, path: &Path, why: &str| Err(NcError::new(code, format!("{}: {why}", path.display())).into());
    match source {
        ImageSource::Dir(dir) => {
            let manifest = check_inputs(dir, &Options::default())?;
            let damaged = damaged(dir)?;
            for (path, why) in &damaged {
                print(out, &format!("damaged file {}: {why}\n", path.display()))?;
            }
            let Some((path, image)) = newest(dir)? else {
                return match damaged.is_empty() {
                    false => refuse("NC-E-SAVEPOINT-INVALID", dir, "no savepoint image is valid"),
                    true => refuse("NC-E-INPUT-MISSING", dir, "no savepoint image"),
                };
            };
            let epoch = image.header.epoch_id;
            let committed = Epochs::read(dir)?.epochs.iter().map(|line| line.epoch_id).max().filter(|&last| last > epoch);
            if let Some(last) = committed {
                end.failed.push(format!("image reported: required epoch {last}, the last that {EPOCHS} records, found epoch {epoch}"));
            }
            if committed.is_some() || !damaged.is_empty() {
                print(out, &format!("reported is epoch {epoch}, from {}\n", path.display()))?;
            }
            Ok((image, manifest))
        }
        ImageSource::Image { image: path, manifest } => {
            let manifest = manifest_file(manifest)?;
            // Parameters no run follows, an unknown rules version among them, are refused before the image is read.
            run_constants(&manifest)?;
            match Image::read(path)? {
                Some(Ok(image)) => Ok((image, manifest)),
                Some(Err(why)) => refuse("NC-E-SAVEPOINT-INVALID", path, &why),
                None => refuse("NC-E-INPUT-MISSING", path, "no such file"),
            }
        }
    }
}

/// Renders statements, decisions or the summary counts of an image (PROOF-010 to PROOF-012).
// @spec NC-GYM-CARD-PROOF-010, NC-GYM-CARD-PROOF-011, NC-GYM-CARD-PROOF-012, NC-GYM-CARD-PROOF-533, NC-GYM-CARD-PROOF-534, NC-GYM-CARD-PROOF-536, NC-GYM-CARD-PROOF-537, NC-GYM-CARD-PROOF-538
pub fn report(args: &ReportArgs, out: &mut dyn Write) -> Result<CommandEnd, ProofError> {
    let mut end = CommandEnd::default();
    let (image, manifest) = read(&args.source, out, &mut end)?;
    let tag = check_belongs(&image, &manifest)?;
    let constants = run_constants(&manifest)?;
    let accounts = match args.account {
        None => 0..constants.accounts(),
        Some(account) if account < constants.accounts() => account..account.wrapping_add(1),
        Some(account) => return Err(ProofError::usage(format!("--account {account}: the stream has {} accounts, counted from 0", constants.accounts()))),
    };
    let mut text = String::new();
    if tag == RunTag::Absent {
        text += &format!("{UNTAGGED}\n");
    }
    match args.kind {
        ReportKind::Statements => accounts.for_each(|account| statements(&image, &constants, account, &mut text)),
        ReportKind::Decisions => accounts.for_each(|account| decisions(&image, &constants, account, &mut text)),
        ReportKind::Summary => text += &StateCounts::of(&image, &constants).render(),
    }
    print(out, &text)?;
    Ok(end)
}

/// A line for each cut statement of the account. Amounts are cents. Only rules version 2 prints payments, the minimum
/// payment and the past-due mark.
// @spec NC-GYM-CARD-PROOF-578, NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580
pub fn statements(image: &Image, constants: &RunConstants, account: u32, text: &mut String) {
    for cycle in 0..constants.statements() {
        let s = StatementSlot(image.slot(constants.statement(account, cycle)));
        if s.status() == STATEMENT_IS_CUT {
            *text += &format!(
                "statement account {account} cycle {} closed {} due {} previous {} purchases {} in {} postings, new balance {}",
                s.cycle_index(),
                format_date(s.closing_day()),
                format_date(s.due_day()),
                s.previous_balance(),
                s.purchases(),
                s.purchase_count(),
                s.new_balance()
            );
            if constants.rules_version() == 2 {
                let mark = if s.flags() & statement_flags::PAST_DUE != 0 { " PAST_DUE" } else { "" };
                *text += &format!(", payments {}, minimum due {}{mark}", s.payments(), s.minimum_due());
            }
            text.push('\n');
        }
    }
}

/// A line for each request the image records: one whose slot holds a byte other than 0. Amounts are cents.
fn decisions(image: &Image, constants: &RunConstants, account: u32, text: &mut String) {
    for number in 0..constants.approvals() {
        let slot = image.slot(constants.approval(account, number));
        if slot.iter().all(|&b| b == 0) {
            continue;
        }
        let a = ApprovalSlot(slot);
        let flags: String = FLAGS.iter().filter(|(bit, _)| a.flags() & bit != 0).map(|(_, name)| format!(" {name}")).collect();
        *text += &format!(
            "request account {account} number {number} {} {} requested {} held {} posted {}{flags}\n",
            response::name(a.response()),
            state::name(a.state()),
            a.request_amount(),
            a.hold(),
            a.posted()
        );
    }
}
