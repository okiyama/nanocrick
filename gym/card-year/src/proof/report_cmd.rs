// lane: proof-core
//! `card-year report` (`proof-design.md` §2).

use super::args::{ImageSource, ReportArgs, ReportKind};
use super::common::print;
use super::digest::{flags_of, StateCounts};
use super::image::{check_belongs, choose, Choice, Image, RunTag, Standing, Wanted, UNTAGGED};
use super::{CommandEnd, ProofError};
use super::rundir::EPOCHS;
use crate::run::{check_inputs, inputs::unread, run_constants, Options};
use crate::wire::{civil, format_date, response, state, statement_flags, ApprovalSlot, RunConstants, StatementSlot, STATEMENT_IS_CUT};
use crate::world::Manifest;
use nanocrick::NcError;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// The manifest of `--manifest FILE`. One that the reader refuses is refused as in a run directory.
// @spec NC-GYM-CARD-PROOF-666, NC-GYM-CARD-WORLD-336
pub(super) fn manifest_file(path: &Path) -> Result<Manifest, ProofError> {
    let text = match std::fs::read(path) {
        Ok(text) => text,
        // The reader has the error of a file that cannot be read.
        Err(_) => return Ok(Manifest::read(path)?),
    };
    Ok(Manifest::parse(&text).map_err(|e| unread(path, &text, &e.message))?)
}

/// The image to render and its manifest. Of a run directory it prints the damaged savepoint files and, when the image
/// may not be the last state committed, which one it is; an image older than the last commit is a failed check
/// (§2, *A damaged savepoint file under `report`*).
// @spec NC-GYM-CARD-PROOF-742, NC-GYM-CARD-PROOF-743, NC-GYM-CARD-PROOF-744, NC-GYM-CARD-PROOF-745, NC-GYM-CARD-PROOF-746, NC-GYM-CARD-PROOF-1011
// @spec NC-GYM-CARD-PROOF-666
fn read(source: &ImageSource, out: &mut dyn Write, end: &mut CommandEnd) -> Result<(Image, Manifest), ProofError> {
    let refuse = |code, path: &Path, why: &str| Err(NcError::new(code, format!("{}: {why}", path.display())).into());
    match source {
        ImageSource::Dir(dir) => {
            let manifest = check_inputs(dir, &Options::default())?;
            let wanted = Wanted { epoch: None, manifest: Some(&manifest), older: true, by_name: "`IMAGE --manifest FILE`" };
            let Choice { damaged, chosen } = choose(dir, &wanted)?;
            for (path, why) in &damaged {
                print(out, &format!("damaged file {}: {why}\n", path.display()))?;
            }
            let (path, image, standing) = chosen?.into_image();
            let epoch = image.header.epoch_id;
            if let Standing::Older(last) = standing {
                end.failed.push(format!("image reported: required epoch {last}, the last that {EPOCHS} records, found epoch {epoch}"));
            }
            if standing != Standing::Last || !damaged.is_empty() {
                print(out, &format!("reported is epoch {epoch}, from {}\n", path.display()))?;
            }
            Ok((image, manifest))
        }
        ImageSource::Image { image: path, manifest } => {
            let manifest = manifest_file(manifest)?;
            // Parameters no run follows, an unknown rules version among them, are refused before the image is read.
            run_constants(&manifest)?;
            match Image::read_for(path, Some(&manifest))? {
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

/// A line for each cut statement of the account. Amounts are cents. From rules version 2 on it has payments, the minimum
/// payment and the past-due mark, from version 3 on also the late fee, the fees of the calendar year of the closing day, and
/// the most that a late payment can cost.
// @spec NC-GYM-CARD-PROOF-578, NC-GYM-CARD-PROOF-579, NC-GYM-CARD-PROOF-580, NC-GYM-CARD-PROOF-1052, NC-GYM-CARD-PROOF-1053
// @spec NC-GYM-CARD-PROOF-1054, NC-GYM-CARD-PROOF-1170, NC-GYM-CARD-PROOF-1196, NC-GYM-CARD-RULES-STMT-063, NC-GYM-CARD-RULES-STMT-064, NC-GYM-CARD-RULES-STMT-103
pub fn statements(image: &Image, constants: &RunConstants, account: u32, text: &mut String) {
    // Late fees by the year of the closing day.
    let mut of_year: BTreeMap<u32, u64> = BTreeMap::new();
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
            if constants.rules_version() >= 2 {
                *text += &format!(", payments {}, minimum due {}", s.payments(), s.minimum_due());
            }
            if let Some(amounts) = constants.late_fees() {
                let this_year = of_year.entry(civil(s.closing_day()).year).or_default();
                // At most 3,660 statements of at most 65,535 cents.
                *this_year += u64::from(s.late_fee());
                *text += &format!(", late fee {}, fees this year {this_year}, late fee up to {}", s.late_fee(), amounts.first.max(amounts.repeat));
            }
            if constants.rules_version() >= 2 && s.flags() & statement_flags::PAST_DUE != 0 {
                *text += " PAST_DUE";
            }
            text.push('\n');
        }
    }
}

/// A line for each request the image records: one whose slot holds a byte other than 0. Amounts are cents.
// @spec NC-GYM-CARD-PROOF-1243
fn decisions(image: &Image, constants: &RunConstants, account: u32, text: &mut String) {
    for number in 0..constants.approvals() {
        let slot = image.slot(constants.approval(account, number));
        if slot.iter().all(|&b| b == 0) {
            continue;
        }
        let a = ApprovalSlot(slot);
        let flags: String = flags_of(constants.rules_version()).iter().filter(|(bit, _)| a.flags() & bit != 0).map(|(_, name)| format!(" {name}")).collect();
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
