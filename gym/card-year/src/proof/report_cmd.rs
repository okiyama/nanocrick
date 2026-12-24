// lane: proof-core
//! `card-year report` (`proof-design.md` §2).

use super::args::{ImageSource, ReportArgs, ReportKind};
use super::common::print;
use super::digest::{StateCounts, FLAGS};
use super::image::{check_belongs, newest, Image, RunTag, UNTAGGED};
use super::{CommandEnd, ProofError};
use crate::run::{check_inputs, files, run_constants, Options};
use crate::wire::{format_date, response, state, ApprovalSlot, RunConstants, StatementSlot, STATEMENT_IS_CUT};
use crate::world::Manifest;
use nanocrick::NcError;
use std::io::Write;
use std::path::Path;

/// The image to render and its manifest.
fn read(source: &ImageSource) -> Result<(Image, Manifest), ProofError> {
    let refuse = |code, path: &Path, why: &str| Err(NcError::new(code, format!("{}: {why}", path.display())).into());
    match source {
        ImageSource::Dir(dir) => {
            let manifest = check_inputs(dir, &Options::default())?;
            match newest(dir)? {
                Some((_, image)) => Ok((image, manifest)),
                None if [files::IMAGE_A, files::IMAGE_B].iter().any(|name| dir.join(name).exists()) => refuse("NC-E-SAVEPOINT-INVALID", dir, "no savepoint image is valid"),
                None => refuse("NC-E-INPUT-MISSING", dir, "no savepoint image"),
            }
        }
        ImageSource::Image { image: path, manifest } => {
            let manifest = Manifest::read(manifest)?;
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
    let (image, manifest) = read(&args.source)?;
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
    Ok(CommandEnd::default())
}

/// A line for each cut statement of the account. Amounts are cents.
fn statements(image: &Image, constants: &RunConstants, account: u32, text: &mut String) {
    for cycle in 0..constants.statements() {
        let s = StatementSlot(image.slot(constants.statement(account, cycle)));
        if s.status() == STATEMENT_IS_CUT {
            *text += &format!(
                "statement account {account} cycle {} closed {} due {} previous {} purchases {} in {} postings, new balance {}\n",
                s.cycle_index(),
                format_date(s.closing_day()),
                format_date(s.due_day()),
                s.previous_balance(),
                s.purchases(),
                s.purchase_count(),
                s.new_balance()
            );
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
