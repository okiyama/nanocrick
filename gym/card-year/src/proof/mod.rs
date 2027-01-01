// lane: coordinator
//! `proof`: the commands, the digest and the attack suites
//! (`docs/intent/gym/card-year/proof/proof-design.md`).
//!
//! | Part | Files |
//! |---|---|
//! | Command line | [`cli`], [`args`], [`common`], [`generate_cmd`], [`run_cmd`], [`export_cmd`], [`report_cmd`], [`attack_cmd`] |
//! | Run directory and digest | [`rundir`], [`epochs`], [`image`], [`digest`] |
//! | What every suite uses | [`suite`], [`scale`], [`pool`], [`fixtures`], [`memory`], [`predict`] |
//! | Kill schedule | [`probe`], [`life`], [`plan`], [`schedule`], [`parent`], [`kills`], [`barriers`] |
//! | Judges | [`check`], [`check_cmd`], [`compare`], [`compare_cmd`] |
//! | Other suites | [`change`], [`matrix`], [`determinism`], [`scan`], [`sim`], [`power`], [`errors`], [`engine_attacks`], [`external`], [`mutants`] |
//! | Measurements, evidence files | [`measure`], [`evidence`] |
//!
//! Items are used by module path (`proof::plan::Plan`); only the most common ones are re-exported.
//! Short ids in this module: `PROOF-001` is `NC-GYM-CARD-PROOF-001`.

pub mod args;
pub mod attack_cmd;
pub mod barriers;
pub mod change;
pub mod check;
pub mod check_cmd;
pub mod cli;
pub mod common;
pub mod compare;
pub mod compare_cmd;
pub mod determinism;
pub mod digest;
pub mod engine_attacks;
pub mod epochs;
pub mod errors;
pub mod evidence;
pub mod export_cmd;
pub mod external;
pub mod fixtures;
pub mod generate_cmd;
pub mod image;
pub mod kills;
pub mod life;
pub mod matrix;
pub mod measure;
pub mod memory;
pub mod mutants;
pub mod parent;
pub mod plan;
pub mod pool;
pub mod power;
pub mod predict;
pub mod probe;
pub mod report_cmd;
pub mod run_cmd;
pub mod rundir;
pub mod scale;
pub mod scan;
pub mod schedule;
pub mod sim;
pub mod suite;

pub use common::{CommandEnd, ProofError};
pub use scale::Scale;
pub use suite::{Suite, SuiteContext, SuiteReport};
