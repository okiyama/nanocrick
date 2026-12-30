// lane: v5-oracle
//! The worked examples of `mid-year-rule-examples.md` that have a stream: K1 to K33, Y1 to Y13 and Y16.
//! The rows of the tables stand here as they stand in the text; how they are read is in `mod.rs`.

use super::Ticks::*;
use super::{Example, ANY, TO_THE_END};

/// The records of Y1, which Y2 to Y6 and Y8 to Y13 use as well.
const RECORDS_OF_Y1: &str = "
            | 5 Jan 09:30 | request 0 of 600,000 | code 1 |
            | 5 Jan 15:15 | `CLEARING` 0 of 600,000 | accepted |
            | 26 Jan 10:05 | request 1 of 40,000 | code 1 |
            | 30 Jan 10:05 | request 2 of 50,000 | code 1 |
            | 3 Feb 12:05 | `PAYMENT` 1 of 1,000 | accepted |
            | 7 Feb 09:00 | `LIMIT_SET` 2 | accepted |
            | 8 Feb 10:05 | request 3 of 1,000 | code 1 |
            | 8 Feb 10:06 | request 4 of 1,000 | code 1 |
            | 8 Feb 12:05 | `PAYMENT` 0 of 2,000 | accepted |
            | 9 Feb 10:05 | request 5 of 1,000 | code 5 |
            | 10 Feb 12:05 | `CLEARING` 2 of 50,000 | accepted |
            | 12 Feb 10:05 | request 6 of 1,000 | code 1 |";

pub const EXAMPLES: [Example; 47] = [
    // used up and refused
    Example {
        name: "K1",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:07 | request 2 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:00 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
            | 12 Jan 10:06 | 1 | 2 | 2 | 2 | 2 | 0x11 | 2,000 | 1,000,000 | — |
            | 12 Jan 10:07 | 1 | 2 | 2 | 3 | 3 | 0x511 | 2,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |", "
            | At | Slot | `state` | `response` | `hold` | `flags` | `settled_s` |
            | 12 Jan 11:00 | 10 | 1 | 1 | 1,000 | 0 | 1,076,400 |
            | 12 Jan 11:00 | 11 | 3 | 5 | 0 | 0 | 1,076,400 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // no limit
    Example {
        name: "K2",
        records: &["
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:07 | request 2 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:07 | 1 | 0 | 0 | 0 | 3 | 0x111 | 3,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // declined for another reason and counted
    Example {
        name: "K3",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 12 Jan 10:05 | request 0 of 2,000,000 | code 2 |
            | 12 Jan 10:06 | request 1 of 1,000, issuer 2 | code 4 |
            | 12 Jan 10:07 | request 2 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:05 | 1 | 2 | 1 | 1 | 1 | 0x2 | 0 | 1,000,000 | — |
            | 12 Jan 10:06 | 1 | 2 | 2 | 2 | 2 | 0x42 | 0 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 1,000,000 | 2, 4, 5 |"],
        egress: 0,
        dead_letters: 0,
        ..ANY
    },
    // the order of the tests
    Example {
        name: "K4",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 2,000,000 | code 5 |
            | 12 Jan 10:07 | request 2 of 1,000, issuer 2 | code 4 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:07 | 1 | 1 | 1 | 3 | 3 | 0x451 | 1,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 1 | 1 | 3 | 3 | 0x0 | 0 | 999,000 | 1, 5, 4 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // set in the middle of a window
    Example {
        name: "K5",
        records: &["
            | 12 Jan 10:01 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:02 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:03 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:04 | request 2 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 3 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:02 | 1 | 0 | 0 | 0 | 2 | 0x11 | 2,000 | 1,000,000 | — |
            | 12 Jan 10:03 | 1 | 1 | 0 | 0 | 2 | 0x11 | 2,000 | 1,000,000 | — |
            | 12 Jan 10:04 | 1 | 1 | 1 | 3 | 3 | 0x111 | 3,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 1 | 1 | 4 | 4 | 0x0 | 0 | 997,000 | 1, 1, 1, 5 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // an account opened after its limit was set
    Example {
        name: "K6",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 1, account 1 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000, account 1 | code 3 |
            | 12 Jan 10:06 | request 1 of 1,000, account 1 | code 3 |
            | 12 Jan 10:07 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
            | 12 Jan 10:08 | request 2 of 1,000, account 1 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:06 | 2 | 1 | 1 | 2 | 2 | 0x33 | 0 | 0 | — |
            | 12 Jan 10:07 | 2 | 1 | 1 | 2 | 2 | 0x33 | 0 | 1,000,000 | — |
            | 12 Jan 11:00 | 2 | 1 | 1 | 3 | 3 | 0x0 | 0 | 1,000,000 | 3, 3, 5 |"],
        egress: 0,
        dead_letters: 0,
        ..ANY
    },
    // repeated in its window
    Example {
        name: "K7",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | leg 0 of 1,000 | no code |
            | 12 Jan 10:07 | request 1 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:06 | 1 | 2 | 1 | 1 | 1 | 0x1 | 1,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // overtaken
    Example {
        name: "K8",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
            | 12 Jan 10:05 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 0 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:06 | 1 | 5 | 1 | 2 | 2 | 0x15 | 1,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 5 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 5, 1 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // numbers left out
    Example {
        name: "K9",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
            | 12 Jan 10:05 | request 3 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:05 | 1 | 5 | 1 | 4 | 4 | 0x1000 | 1,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 5 | 1 | 4 | 4 | 0x0 | 0 | 999,000 | 15 × 3, 1 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // repeated after the limit was set
    Example {
        name: "K10",
        records: &["
            | 12 Jan 08:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 08:30 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 08:40 | leg 0 of 1,000 | no code |
            | 12 Jan 08:50 | request 1 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 08:40 | 1 | 1 | 1 | 1 | 1 | 0x1 | 1,000 | 1,000,000 | — |
            | 12 Jan 09:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 1, 5 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // beyond the log
    Example {
        name: "K11",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
            | 12 Jan 10:05 | request 16 of 1,000 | no code |
            | 12 Jan 10:06 | request 0 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:05 | 1 | 5 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 5 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | 5, 15 × 16 |", "
            | At | Slot | `state` | `response` | `hold` | `flags` | `settled_s` |
            | 12 Jan 11:00 | 10 | 0 | 15 | 0 | 0 | 0 |
            | 12 Jan 11:00 | 25 | 3 | 15 | 0 | 0 | 1,076,400 |"],
        egress: 0,
        dead_letters: 0,
        ..ANY
    },
    // limit and log full at once
    Example {
        name: "K12",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 16 | accepted |
            | 12 Jan 10:05 | requests 0 to 15 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 16 of 1,000 | no code |
            | 12 Jan 10:07 | request 17 of 1,000 | no code |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:05 | 1 | 16 | 16 | 16 | 16 | 0x1111111111111111 | 16,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 16 | 16 | 18 | 18 | 0x0 | 0 | 984,000 | 1 × 16, 15 × 2 |"],
        egress: 16,
        dead_letters: 0,
        ..ANY
    },
    // the greatest limit
    Example {
        name: "K13",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 65,535 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 11:00 | 1 | 65,535 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // repeated after its window closed and the limit was set
    Example {
        name: "K14",
        records: &["
            | 12 Jan 09:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:10 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:20 | leg 0 of 1,000 | no code |
            | 12 Jan 10:30 | request 1 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:20 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 12 Jan 11:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 1, 5 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // a limit used up by repeated legs
    Example {
        name: "K15",
        records: &["
            | 12 Jan 08:05 | requests 0 to 3 of 1,000 | code 1 |
            | 12 Jan 09:00 | `LIMIT_SET` 3 | accepted |
            | 12 Jan 10:05 | leg 1 of 1,000 | no code |
            | 12 Jan 10:06 | leg 2 of 1,000 | no code |
            | 12 Jan 10:07 | leg 3 of 1,000 | no code |
            | 12 Jan 10:08 | request 4 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:07 | 1 | 3 | 3 | 4 | 4 | 0x0 | 0 | 996,000 | 1 × 4 |
            | 12 Jan 11:00 | 1 | 3 | 3 | 5 | 5 | 0x0 | 0 | 996,000 | 1 × 4, 5 |"],
        egress: 4,
        dead_letters: 0,
        ..ANY
    },
    // overtaken, after the window closed
    Example {
        name: "K16",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
            | 12 Jan 10:05 | request 1 of 1,000 | code 1 |
            | 12 Jan 11:05 | request 0 of 1,000 | no code |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 12:00 | 1 | 5 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 15, 1 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // beyond the log, and the next window
    Example {
        name: "K17",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:05 | leg 16 of 1,000 | no code |
            | 12 Jan 10:06 | request 17 of 1,000 | no code |
            | 12 Jan 11:05 | request 18 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:05 | 1 | 1 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | — |
            | 12 Jan 11:05 | 1 | 1 | 1 | 19 | 19 | 0x5 | 0 | 1,000,000 | 15 × 18 |
            | 12 Jan 12:00 | 1 | 1 | 1 | 19 | 19 | 0x0 | 0 | 1,000,000 | 15 × 18, 5 |"],
        egress: 0,
        dead_letters: 0,
        ..ANY
    },
    // repeated in later windows
    Example {
        name: "K18",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 12:05 | leg 0 of 1,000 | no code |
            | 15 Jan 12:05 | leg 0 of 1,000 | no code |
            | 16 Jan 10:07 | request 1 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 15 Jan 12:05 | 1 | 2 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 16 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // set once
    Example {
        name: "K19",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 12 Jan 09:30 | `LIMIT_SET` 9 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:07 | request 2 of 1,000 | code 5 |
            | 13 Jan 09:30 | `LIMIT_SET` 1 | accepted |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 09:30 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
            | 13 Jan 10:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // a clearing for a refused request
    Example {
        name: "K20",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 2,500 | code 5 |
            | 12 Jan 12:00:01 | `CLEARING` 1 of 2,500 | accepted |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 13:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 996,500 | 1, 5 |", "
            | At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
            | 12 Jan 13:00 | 10 | 3 | 5 | 0 | 2,500 | 1 | 1,083,600 |", "
            | At | Slot | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` |
            | 12 Jan 13:00 | 3 | 2,500 | 1,000 | 2,500 | 1 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // used up, refused, and free again
    Example {
        name: "K21",
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 10 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 10 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 10 Jan 23:59:59 | request 2 of 1,000 | code 5 |
            | 11 Jan 00:00 | request 3 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 10 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |
            | 11 Jan 00:00 | 1 | 2 | 0 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |
            | 11 Jan 01:00 | 1 | 2 | 1 | 4 | 4 | 0x0 | 0 | 997,000 | 1, 1, 5, 1 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // one second before and after the close
    Example {
        name: "K22",
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 10 Jan 23:59:59 | request 0 of 1,000 | code 1 |
            | 11 Jan 00:00:01 | request 1 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Jan 00:00 | 1 | 1 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 11 Jan 01:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // a timestamp of the next cycle
    Example {
        name: "K23",
        stamped: Some((0, "11 Jan 00:00:05")),
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 10 Jan 23:10 | request 0 of 1,000 | code 1 |
            | 11 Jan 00:10 | request 1 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Jan 00:00 | 1 | 1 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 11 Jan 01:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // two cycle closes in one step
    Example {
        name: "K24",
        ticks: Without("10 Jan 21:00", "12 Feb 00:00"),
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 10 Jan 21:05 | request 0 of 1,000 | code 1 |
            | 11 Feb 21:05 | request 1 of 1,000 | code 1 |
            | 12 Feb 00:10 | request 2 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Feb 21:05 | 1 | 2 | 2 | 2 | 2 | 0x11 | 2,000 | 1,000,000 | — |
            | 12 Feb 00:00 | 1 | 2 | 0 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |
            | 12 Feb 01:00 | 1 | 2 | 1 | 3 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |", "
            | At | Slot | `cut_day` |
            | 12 Feb 00:00 | 5 | 21,226 |
            | 12 Feb 00:00 | 6 | 21,226 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // each account has its own cycle
    Example {
        name: "K25",
        records: &["
            | 5 Jan 08:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
            | 5 Jan 09:00 | `LIMIT_SET` 3 | accepted |
            | 5 Jan 09:00 | `LIMIT_SET` 3, account 1 | accepted |
            | 10 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 10 Jan 10:05 | request 0 of 1,000, account 1 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Jan 00:00 | 1 | 3 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 11 Jan 00:00 | 2 | 3 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 21 Jan 00:00 | 1 | 3 | 0 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |
            | 21 Jan 00:00 | 2 | 3 | 0 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // no reset while the account is not open
    Example {
        name: "K26",
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 1, account 1 | accepted |
            | 6 Jan 10:05 | request 0 of 1,000, account 1 | code 3 |
            | 12 Jan 09:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 10 | accepted |
            | 12 Jan 10:08 | request 1 of 1,000, account 1 | code 5 |
            | 11 Feb 00:10 | request 2 of 1,000, account 1 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Jan 00:00 | 2 | 1 | 1 | 1 | 1 | 0x0 | 0 | 0 | 3 |
            | 12 Jan 11:00 | 2 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 3, 5 |
            | 11 Feb 00:00 | 2 | 1 | 0 | 2 | 2 | 0x0 | 0 | 1,000,000 | 3, 5 |
            | 11 Feb 01:00 | 2 | 1 | 1 | 3 | 3 | 0x0 | 0 | 999,000 | 3, 5, 1 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // no close before the range ends
    Example {
        name: "K27",
        records: &["
            | 15 Feb 09:00 | `LIMIT_SET` 1 | accepted |
            | 15 Feb 10:05 | request 0 of 1,000 | code 1 |
            | 29 Feb 10:05 | request 1 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 1 Mar 00:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 1, 5 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // records that are refused
    Example {
        name: "K28",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 0 | dead letter |
            | 12 Jan 09:01 | `LIMIT_SET` 65,536 | dead letter |
            | 12 Jan 09:02 | `LIMIT_SET` −1 | dead letter |
            | 12 Jan 09:03 | `LIMIT_SET` 2, record byte 64 is 1 | dead letter |
            | 12 Jan 09:04 | `LIMIT_SET` 2, record byte 127 is 1 | dead letter |
            | 12 Jan 09:05 | `LIMIT_SET` 2, record byte 32 is 1 | dead letter |
            | 12 Jan 09:06 | `LIMIT_SET` 2, `domain_id` 3 | dead letter |
            | 12 Jan 09:07 | `LIMIT_SET` 2, `domain_id` 0 | dead letter |
            | 12 Jan 09:08 | `LIMIT_SET` 2, `domain_id` 9 | dead letter |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:00 | 1 | 0 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
            | 12 Jan 10:00 | 2 | 0 | 0 | 0 | 0 | 0x0 | 0 | 0 | — |"],
        egress: 0,
        dead_letters: 9,
        ..ANY
    },
    // the version before
    Example {
        name: "K29",
        rules_version: 4,
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 2 | dead letter |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 12 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 12 Jan 10:07 | request 2 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 12 Jan 10:07 | 1 | 0 | 0 | 0 | 3 | 0x111 | 3,000 | 1,000,000 | — |
            | 12 Jan 11:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |"],
        egress: 3,
        dead_letters: 1,
        ..ANY
    },
    // an expiry gives no place back
    Example {
        name: "K30",
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
            | 12 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 21 Jan 10:05 | request 1 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 19 Jan 00:00 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
            | 20 Jan 00:00 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |
            | 21 Jan 11:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 1, 5 |", "
            | At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
            | 20 Jan 00:00 | 9 | 4 | 1 | 0 | 0 | 0 | 1,728,000 |"],
        egress: 1,
        dead_letters: 0,
        ..ANY
    },
    // a request overtaken across the cycle close
    Example {
        name: "K31",
        records: &["
            | 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
            | 10 Jan 10:05 | request 1 of 1,000 | code 1 |
            | 11 Jan 00:10 | request 3 of 1,000 | code 1 |
            | 11 Jan 00:20 | request 2 of 1,000 | code 5 |
            | 11 Jan 00:30 | request 4 of 1,000 | code 1 |
            | 11 Jan 00:40 | request 5 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 11 Jan 00:00 | 1 | 2 | 0 | 2 | 2 | 0x0 | 0 | 999,000 | 15, 1 |
            | 11 Jan 00:20 | 1 | 2 | 1 | 4 | 4 | 0x15 | 1,000 | 999,000 | 15, 1 |
            | 11 Jan 01:00 | 1 | 2 | 2 | 6 | 6 | 0x0 | 0 | 997,000 | 15, 1, 5, 1, 1, 5 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // a limit from the day before the range
    Example {
        name: "K32",
        records: &["
            | 31 Dec 23:30 | `LIMIT_SET` 2 | accepted |
            | 5 Jan 10:05 | request 0 of 1,000 | code 1 |
            | 5 Jan 10:06 | request 1 of 1,000 | code 1 |
            | 5 Jan 10:07 | request 2 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 1 Jan 00:00 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
            | 5 Jan 10:07 | 1 | 2 | 2 | 3 | 3 | 0x511 | 2,000 | 1,000,000 | — |
            | 5 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // request numbers above 255
    Example {
        name: "K33",
        approvals: 512,
        records: &["
            | 12 Jan 09:00 | `LIMIT_SET` 3 | accepted |
            | 12 Jan 10:05 | request 255 of 1,000 | no code |
            | 12 Jan 11:05 | request 256 of 1,000 | code 1 |
            | 12 Jan 11:06 | leg 255 of 1,000 | no code |
            | 12 Jan 11:07 | request 257 of 1,000 | code 1 |
            | 12 Jan 11:08 | request 258 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` |
            | 12 Jan 10:05 | 1 | 3 | 1 | 256 | 256 | 0x0 | 0 | 1,000,000 |
            | 12 Jan 11:05 | 1 | 3 | 2 | 257 | 257 | 0x1 | 1,000 | 1,000,000 |
            | 12 Jan 11:06 | 1 | 3 | 2 | 257 | 257 | 0x1 | 1,000 | 1,000,000 |
            | 12 Jan 11:08 | 1 | 3 | 3 | 259 | 259 | 0x511 | 2,000 | 1,000,000 |
            | 12 Jan 12:00 | 1 | 3 | 3 | 259 | 259 | 0x0 | 0 | 998,000 |", "
            | At | Slot | `state` | `response` | `hold` | `settled_s` |
            | 12 Jan 11:00 | 264 | 3 | 15 | 0 | 1,076,400 |
            | 12 Jan 12:00 | 265 | 1 | 1 | 1,000 | 1,080,000 |
            | 12 Jan 12:00 | 267 | 3 | 5 | 0 | 1,080,000 |"],
        egress: 2,
        dead_letters: 0,
        ..ANY
    },
    // the throughout run
    Example {
        name: "Y1",
        hold_days: 14,
        records: &[RECORDS_OF_Y1],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` | Responses |
            | 7 Feb 00:00 | 1 | 0 | 0 | 0 | 3 | 308,000 | 1 × 3 |
            | 8 Feb 00:00 | 1 | 2 | 0 | 0 | 3 | 308,000 | 1 × 3 |
            | 9 Feb 00:00 | 1 | 2 | 2 | 5 | 5 | 308,000 | 1 × 5 |
            | 10 Feb 00:00 | 1 | 2 | 2 | 6 | 6 | 348,000 | 1 × 5, 5 |
            | 11 Feb 00:00 | 1 | 2 | 0 | 6 | 6 | 348,000 | 1 × 5, 5 |
            | 1 Mar 00:00 | 1 | 2 | 1 | 7 | 7 | 350,000 | 1 × 5, 5, 1 |", "
            | At | Slot | `posted_balance` | `confirmed_holds` | `cycles_closed` | `cycle_payments` | `payments_owed` | `payment_next` | `past_due` | `cycle_late_fee` |
            | 7 Feb 00:00 | 3 | 602,000 | 90,000 | 1 | 1,000 | 1 | 2 | 1 | 3,000 |
            | 9 Feb 00:00 | 3 | 600,000 | 92,000 | 1 | 3,000 | 0 | 2 | 1 | 3,000 |
            | 10 Feb 00:00 | 3 | 600,000 | 52,000 | 1 | 3,000 | 0 | 2 | 1 | 3,000 |
            | 11 Feb 00:00 | 3 | 650,000 | 2,000 | 2 | 0 | 0 | 2 | 0 | 0 |
            | 1 Mar 00:00 | 3 | 650,000 | 0 | 2 | 0 | 0 | 2 | 0 | 0 |", "
            | At | Slot | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `closing_day` | `cut_day` | `due_day` |
            | 11 Jan 00:00 | 5 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,193 | 21,194 | 21,219 |
            | 11 Feb 00:00 | 6 | 600,000 | 50,000 | 3,000 | 3,000 | 650,000 | 9,500 | 1 | 21,224 | 21,225 | 21,248 |"],
        digests: &[
            (38, "180300032a39d563e1b5dd220680e999ecee61605080f1447d726cfb2219dea0"),
            (39, "6cb2d532b7cb445f741ef7d27c70e940e0c581a030504322aaab6f2ffb7689fe"),
            (40, "7bbd70c1f5b10c66fa3921ac56447dee1cdc6c20bfd78a2973ccfa49f26a8d85"),
            (41, "87d9636579ecb13d93e6eb831d4eb7edc42c67afbd681cfcd905266a15688f5c"),
            (42, "173970283465779b4a3e11e23ef4a76c2d997117d2149d10fd8ecfc783a48913"),
            (61, "07ec8ad788bfca27dd773f3141e787109acde5830bb0c65937752cd6c1651aa6"),
        ],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // the change at the last early barrier
    Example {
        name: "Y2",
        hold_days: 14,
        lives: &[(4, 38), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1],
        values: &["
            | At | Slot | Bytes 40 to 47 | `window_base` | `window_next` | `open_to_buy` | `credit_limit` |
            | 7 Feb 00:00 | 1 | 00 00 00 00 00 00 00 00 | 3 | 3 | 308,000 | 1,000,000 |
            | 9 Feb 00:00 | 1 | 02 00 02 00 05 00 00 00 | 5 | 5 | 308,000 | 1,000,000 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // any early barrier
    Example {
        name: "Y3",
        hold_days: 14,
        lives: &[(4, 1), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // back and forth
    Example {
        name: "Y4",
        hold_days: 14,
        lives: &[(4, 10), (5, 20), (4, 30), (5, 35), (4, 38), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // the change inside a window
    Example {
        name: "Y5",
        hold_days: 14,
        lives: &[(4, 31), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1, "
            | 30 Jan 10:10 | `CHECKPOINT` | accepted |"],
        values: &["
            | At | Slot | `window_base` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` |
            | 30 Jan 10:10 | 1 | 2 | 3 | 0x1 | 50,000 | 360,000 |
            | 30 Jan 11:00 | 1 | 3 | 3 | 0x0 | 0 | 310,000 |", "
            | At | Slot | `legs` | `state` | `response` | `hold` |
            | 30 Jan 10:10 | 11 | 1 | 0 | 0 | 0 |
            | 30 Jan 11:00 | 11 | 1 | 1 | 1 | 50,000 |", "
            | At | Slot | `confirmed_holds` |
            | 30 Jan 10:10 | 3 | 40,000 |
            | 30 Jan 11:00 | 3 | 90,000 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // a kill between counting and refusing
    Example {
        name: "Y6",
        hold_days: 14,
        lives: &[(4, 38), (5, 40), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1, "
            | 9 Feb 09:10 | leg 4 of 1,000 | no code |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` |
            | 9 Feb 00:00 | 1 | 2 | 2 | 5 | 5 | 308,000 |
            | 9 Feb 09:10 | 1 | 2 | 2 | 5 | 5 | 308,000 |
            | 10 Feb 00:00 | 1 | 2 | 2 | 6 | 6 | 348,000 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // a kill with one request left
    Example {
        name: "Y7",
        hold_days: 14,
        lives: &[(4, 38), (5, 40), (5, TO_THE_END)],
        records: &["
            | 7 Feb 09:00 | `LIMIT_SET` 3 | accepted |
            | 8 Feb 10:05 | request 0 of 1,000 | code 1 |
            | 8 Feb 10:06 | request 1 of 1,000 | code 1 |
            | 9 Feb 10:05 | request 2 of 1,000 | code 1 |
            | 9 Feb 10:06 | request 3 of 1,000 | code 5 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
            | 9 Feb 00:00 | 1 | 3 | 2 | 2 | 998,000 |
            | 10 Feb 00:00 | 1 | 3 | 3 | 4 | 997,000 |"],
        egress: 3,
        dead_letters: 0,
        ..ANY
    },
    // a malformed `LIMIT_SET` before the change
    Example {
        name: "Y8",
        hold_days: 14,
        lives: &[(4, 38), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1, "
            | 20 Jan 09:00 | `LIMIT_SET` 0 | dead letter |"],
        egress: 6,
        dead_letters: 1,
        ..ANY
    },
    // a hold approved before the change that ends after it
    Example {
        name: "Y9",
        hold_days: 14,
        lives: &[(4, 38), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1, "
            | 20 Feb 12:05 | `CLEARING` 1 of 40,000 | accepted |"],
        values: &["
            | At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
            | 7 Feb 00:00 | 10 | 1 | 1 | 40,000 | 0 | 0 | 2,286,000 |
            | 9 Feb 00:00 | 10 | 1 | 1 | 40,000 | 0 | 0 | 2,286,000 |
            | 10 Feb 00:00 | 10 | 4 | 1 | 0 | 0 | 0 | 3,542,400 |
            | 20 Feb 13:00 | 10 | 4 | 1 | 0 | 40,000 | 4 | 4,453,200 |", "
            | At | Slot | `posted_balance` | `confirmed_holds` |
            | 9 Feb 00:00 | 3 | 600,000 | 92,000 |
            | 10 Feb 00:00 | 3 | 600,000 | 52,000 |
            | 20 Feb 13:00 | 3 | 690,000 | 3,000 |", "
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
            | 20 Feb 13:00 | 1 | 2 | 1 | 7 | 307,000 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // the change on the day before a late fee is charged
    Example {
        name: "Y10",
        hold_days: 14,
        lives: &[(4, 36), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1],
        values: &["
            | At | Slot | `posted_balance` | `cycle_payments` | `past_due` | `cycle_late_fee` | `cycles_closed` |
            | 5 Feb 00:00 | 3 | 599,000 | 1,000 | 0 | 0 | 1 |
            | 6 Feb 00:00 | 3 | 602,000 | 1,000 | 1 | 3,000 | 1 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // the change between a late fee and its statement
    Example {
        name: "Y11",
        hold_days: 14,
        lives: &[(4, 37), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1],
        values: &["
            | At | Slot | `posted_balance` | `past_due` | `cycle_late_fee` | `cycles_closed` |
            | 6 Feb 00:00 | 3 | 602,000 | 1 | 3,000 | 1 |
            | 11 Feb 00:00 | 3 | 650,000 | 0 | 0 | 2 |", "
            | At | Slot | `late_fee` | `flags` | `new_balance` | `minimum_due` |
            | 11 Feb 00:00 | 6 | 3,000 | 1 | 650,000 | 9,500 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // a payment owed across the change
    Example {
        name: "Y12",
        hold_days: 14,
        lives: &[(4, 38), (5, TO_THE_END)],
        records: &[RECORDS_OF_Y1, "
            | 8 Feb 12:10 | `PAYMENT` 0 of 2,000 | accepted |"],
        values: &["
            | At | Slot | `payments_window` | `payments_owed` | `payment_next` | `cycle_payments` | `posted_balance` |
            | 3 Feb 12:05 | 3 | 1,000 | 1 | 2 | 0 | 600,000 |
            | 7 Feb 00:00 | 3 | 0 | 1 | 2 | 1,000 | 602,000 |
            | 8 Feb 12:05 | 3 | 2,000 | 0 | 2 | 1,000 | 602,000 |
            | 8 Feb 12:10 | 3 | 2,000 | 0 | 2 | 1,000 | 602,000 |
            | 8 Feb 13:00 | 3 | 0 | 0 | 2 | 3,000 | 600,000 |"],
        egress: 6,
        dead_letters: 0,
        ..ANY
    },
    // a limit that never bites
    Example {
        name: "Y13",
        hold_days: 14,
        without: &["7 Feb 09:00", "9 Feb 10:05"],
        records: &[RECORDS_OF_Y1, "
            | 7 Feb 09:00 | `LIMIT_SET` 65,535 | accepted |
            | 9 Feb 10:05 | request 5 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` | Responses |
            | 12 Feb 11:00 | 1 | 65,535 | 1 | 7 | 7 | 346,000 | 1 × 7 |
            | 1 Mar 00:00 | 1 | 65,535 | 1 | 7 | 7 | 350,000 | 1 × 7 |"],
        egress: 7,
        dead_letters: 0,
        ..ANY
    },
    // the throughout run of Z
    Example {
        name: "Y16",
        hold_days: 14,
        days: 91,
        ticks: AtMidnightAndNoon,
        records: &["
            | 31 Dec 23:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
            | 5 Jan 09:30 | request 0 of 600,000 | code 1 |
            | 5 Jan 15:15 | `CLEARING` 0 of 600,000 | accepted |
            | 30 Jan 10:05 | request 1 of 50,000 | code 1 |
            | 30 Jan 10:10 | `CHECKPOINT` | accepted |
            | 10 Feb 15:05 | `CLEARING` 1 of 50,000 | accepted |
            | 18 Feb 15:05 | `PAYMENT` 1 of 1,000, account 1 | accepted |
            | 20 Feb 10:05 | request 2 of 1,000 | code 1 |
            | 21 Feb 09:00 | `LIMIT_SET` 3 | accepted |
            | 21 Feb 10:05 | request 3 of 1,000 | code 1 |
            | 21 Feb 10:06 | request 4 of 1,000 | code 1 |
            | 22 Feb 10:05 | request 5 of 1,000 | code 1 |
            | 22 Feb 10:06 | request 6 of 1,000 | code 5 |
            | 23 Feb 10:05 | requests 0 to 3 of 1,000, account 1 | code 1 |
            | 24 Feb 15:05 | `PAYMENT` 0 of 2,000, account 1 | accepted |
            | 12 Mar 10:05 | request 7 of 1,000 | code 1 |"],
        values: &["
            | At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
            | 30 Jan 10:10 | 1 | 0 | 0 | 0 | 2 | 0x1 | 50,000 | 400,000 | 1 |
            | 6 Feb 00:00 | 1 | 0 | 0 | 0 | 2 | 0x0 | 0 | 347,000 | 1 × 2 |
            | 21 Feb 00:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 346,000 | 1 × 3 |
            | 22 Feb 00:00 | 1 | 3 | 2 | 5 | 5 | 0x0 | 0 | 344,000 | 1 × 5 |
            | 23 Feb 00:00 | 1 | 3 | 3 | 7 | 7 | 0x0 | 0 | 343,000 | 1 × 6, 5 |
            | 24 Feb 00:00 | 2 | 0 | 0 | 0 | 4 | 0x0 | 0 | 997,000 | 1 × 4 |
            | 11 Mar 00:00 | 1 | 3 | 0 | 7 | 7 | 0x0 | 0 | 342,900 | 1 × 6, 5 |
            | 12 Mar 12:00 | 1 | 3 | 1 | 8 | 8 | 0x0 | 0 | 341,900 | 1 × 6, 5, 1 |", "
            | At | Slot | `posted_balance` | `confirmed_holds` | `cycles_closed` | `cycle_payments` | `payments_owed` | `payment_next` | `past_due` | `cycle_late_fee` |
            | 30 Jan 10:10 | 3 | 600,000 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
            | 6 Feb 00:00 | 3 | 603,000 | 50,000 | 1 | 0 | 0 | 0 | 1 | 3,000 |
            | 21 Feb 00:00 | 3 | 653,000 | 1,000 | 2 | 0 | 0 | 0 | 0 | 0 |
            | 21 Feb 00:00 | 4 | −1,000 | 0 | 2 | 0 | 1 | 2 | 0 | 0 |
            | 25 Feb 00:00 | 4 | −3,000 | 4,000 | 2 | 2,000 | 0 | 2 | 0 | 0 |
            | 6 Mar 00:00 | 3 | 657,100 | 3,000 | 2 | 0 | 0 | 0 | 1 | 4,100 |
            | 11 Mar 00:00 | 3 | 657,100 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |"],
        digests: &[
            (31, "7c2c7cb7f65016249c0562f7229c3ad276ec80cc0ffc00c4b3c7b817d0034586"),
            (38, "4c8985df9838a9517808572f74d26734644a997b3dd5c8c75400f6b6167523df"),
            (53, "4138f400d92c18da9a53de5d5417ec936b8a1c2d2e2227b7dcc2bde043ff257b"),
            (54, "dc72be94736c139071538d95528d14fa56b56aa9b01358a740aa25f3c00bab83"),
            (55, "7af331ed7a92f380f98bd27466c9149ddf8aaf667134ea5b00579ea4c1a3b888"),
            (72, "c38c6b1c7c9370f9e08e7c06faabe3d2dbbb56223578125cc496dc70e3fc3a8c"),
            (93, "557605fc13bf5b954bb4f56c7ec12de8724bae0aa3acc9eb41124866d99b3fc7"),
        ],
        egress: 11,
        dead_letters: 0,
        ..ANY
    },
];
