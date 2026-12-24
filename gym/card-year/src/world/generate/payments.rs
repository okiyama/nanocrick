// lane: world-gen
//! What a cardholder does with a statement: how much is paid, when, and in how many parts
//! (`world-design.md` §2.4, §4.5, §4.6).

use crate::wire::date::dom;
use crate::wire::MAX_AMOUNT;
use crate::world::draw::{Concern, Draws};
use crate::world::purchases::{midnight_ms, DAY_MS};
use crate::world::{Behaviour, PaymentParams, StatementAsked, WorldError, WorldParams};

/// How an account pays, for the whole range (§2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Payer {
    behaviour: Behaviour,
    /// The number of statements the account pays when it is one that stops.
    pays: u64,
}

/// The two draws of `PAYER`; the second is made for every behaviour.
// @spec NC-GYM-CARD-WORLD-251, NC-GYM-CARD-WORLD-252
pub(super) fn payer(seed: u64, settings: &PaymentParams, account: u32) -> Payer {
    let mut draws = Draws::new(seed, Concern::Payer, &[u64::from(account)]);
    let class = draws.weighted(settings.payer_classes.iter().map(|c| c.weight));
    Payer { behaviour: settings.payer_classes[class].behaviour, pays: draws.below(u64::from(settings.payment_stop_max).wrapping_add(1)) }
}

/// The statement, or the refusal of one that the calendar or the rules exclude (§4.5). 70.
// @spec NC-GYM-CARD-WORLD-254
pub(super) fn believable(statement: Option<StatementAsked>, account: u32, closing_day: u32) -> Result<StatementAsked, WorldError> {
    let refuse = |what: String| {
        let message = format!("model and generator disagree about the statement of account {account} for closing day {closing_day}: {what}");
        Err(WorldError::new(70, message))
    };
    let Some(statement) = statement else { return refuse("the model has no statement".into()) };
    if statement.closing_day != closing_day {
        return refuse(format!("the last statement closed on day {}", statement.closing_day));
    }
    if !statement.due_day.checked_sub(closing_day).is_some_and(|days| (22..=31).contains(&days)) {
        return refuse(format!("the statement is due on day {}", statement.due_day));
    }
    if statement.new_balance > 0 && statement.minimum_due == 0 {
        return refuse(format!("the statement asks for no minimum payment on a balance of {}", statement.new_balance));
    }
    Ok(statement)
}

/// The answer to one statement: one payment, or two at one instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Payment {
    pub at_ms: u64,
    pub first: i64,
    pub second: Option<i64>,
}

/// What the account pays for a statement that [`believable`] let pass, also when the time lies beyond the
/// range; `preceding` statements of the account came before it. The draws of `PAYMENT` stand in the order of §4.6.
// @spec NC-GYM-CARD-WORLD-256, NC-GYM-CARD-WORLD-257, NC-GYM-CARD-WORLD-258, NC-GYM-CARD-WORLD-259, NC-GYM-CARD-WORLD-260
// @spec NC-GYM-CARD-WORLD-261, NC-GYM-CARD-WORLD-262, NC-GYM-CARD-WORLD-263, NC-GYM-CARD-WORLD-264, NC-GYM-CARD-WORLD-265
// @spec NC-GYM-CARD-WORLD-266, NC-GYM-CARD-WORLD-267, NC-GYM-CARD-WORLD-268
pub(super) fn answer(
    params: &WorldParams,
    settings: &PaymentParams,
    payer: Payer,
    account: u32,
    preceding: u32,
    statement: &StatementAsked,
) -> Option<Payment> {
    let balance = statement.new_balance;
    if balance <= 0 {
        return None;
    }
    let mut draws = Draws::new(params.seed, Concern::Payment, &[u64::from(account), u64::from(statement.closing_day)]);
    let amount = match payer.behaviour {
        Behaviour::Full | Behaviour::Late => balance,
        Behaviour::Minimum => i64::from(statement.minimum_due),
        // `below` is less than the balance, so the sum is at most the balance.
        Behaviour::Part => (draws.below(balance as u64) as i64).wrapping_add(1),
        Behaviour::Short => i64::from(statement.minimum_due).wrapping_sub(1),
        Behaviour::Stop if u64::from(preceding) < payer.pays => balance,
        Behaviour::Stop => 0,
        // Where the sum saturates it is far above `MAX_AMOUNT`, which it then becomes.
        Behaviour::Over => balance.saturating_add((draws.below(settings.payment_over_max as u64) as i64).wrapping_add(1)),
    }
    .min(MAX_AMOUNT);
    if amount <= 0 {
        return None;
    }
    let day = match payer.behaviour {
        Behaviour::Late => {
            let late = draws.below(u64::from(settings.payment_late_max_days)).wrapping_add(1);
            statement.due_day.wrapping_add(late as u32)
        }
        _ => statement.due_day.wrapping_sub(draws.weighted(settings.payment_lead_weights.iter().copied()) as u32),
    };
    let at_ms = if draws.chance(settings.payment_edge_permille) {
        let after_due = midnight_ms(statement.due_day.wrapping_add(1));
        let after_next = midnight_ms(next_closing_day(statement.closing_day).wrapping_add(1));
        match draws.below(4) {
            0 => after_due.wrapping_sub(1),
            1 => after_due,
            2 => after_next.wrapping_sub(1),
            _ => after_next,
        }
    } else {
        let hour = draws.weighted(params.hour_weights.iter().copied()) as u64;
        let in_day = hour.wrapping_mul(DAY_MS / 24).wrapping_add(draws.below(DAY_MS / 24));
        midnight_ms(day).wrapping_add(in_day)
    };
    if draws.chance(settings.payment_split_permille) && amount >= 2 {
        let first = amount / 2;
        return Some(Payment { at_ms, first, second: Some(amount.wrapping_sub(first)) });
    }
    Some(Payment { at_ms, first: amount, second: None })
}

/// The next day with the same day of the month. A cycle day is at most 28, so every month has one.
fn next_closing_day(closing_day: u32) -> u32 {
    let day_of_month = dom(closing_day);
    (28..=31).map(|days| closing_day.wrapping_add(days)).find(|day| dom(*day) == day_of_month).expect("a month has 28 to 31 days")
}
