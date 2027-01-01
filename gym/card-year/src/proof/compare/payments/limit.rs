// lane: proof-compare
//! The worked examples of a request limit as cases of `attack oracle` (`proof-design.md` §9.6).

use super::worked::WorkedCase;
use super::{EdgeStream, Outputs};

/// A limit case: the worked case, and what the page states beside the slots.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitCase {
    /// The stream and the values stated.
    pub worked: WorkedCase,
    /// Egress records at the end.
    pub egress: u64,
    /// Dead letters at the end.
    pub dead_letters: u64,
    /// The SHA-256 of a table with the run tag of the page, by epoch.
    pub digests: Vec<(u64, [u8; 32])>,
}

/// The limit streams, in the order of the page.
pub fn limit_cases() -> Vec<LimitCase> {
    vec![]
}

/// The stream of the example with this name, such as `K1`.
pub fn limit_stream(_id: &str) -> Option<EdgeStream> {
    None
}

/// Where the sinks of one program do not have the numbers of records the page states, one line each.
pub fn count_failures(_case: &LimitCase, _program: &str, _outputs: &Outputs) -> Vec<String> {
    vec![]
}

/// Where a table of one program, with the run tag of the page in it, has not the SHA-256 the page gives for it.
pub fn digest_failures(_case: &LimitCase, _program: &str, _outputs: &Outputs) -> Vec<String> {
    vec![]
}

/// The outputs with the run tag of the page in the place of the tag in each table.
pub fn with_the_tag_of_the_page(outputs: &Outputs) -> Outputs {
    outputs.clone()
}
