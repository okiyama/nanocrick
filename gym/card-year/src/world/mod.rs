// lane: coordinator
//! `world`: the seeded generator, the manifest, the stream checker and the mutations
//! (`docs/intent/gym/card-year/world/world-design.md`). The public items of its §11 are all re-exported
//! here; `files` is shared inside the module only.
//!
//! Short ids in this module: `WORLD-001` is `NC-GYM-CARD-WORLD-001`.

pub mod check;
pub mod draw;
pub mod edited;
pub mod error;
pub(crate) mod files;
pub mod generate;
pub mod manifest;
pub mod model;
pub mod mutate;
pub mod params;
pub(crate) mod population;
pub(crate) mod purchases;
pub mod request;

pub use check::{check, Broken};
pub use edited::{manifest_for_edited, RecordCountChoice};
pub use error::WorldError;
pub use generate::{generate, generate_with, GENERATOR_VERSION};
pub use manifest::{Applied, Derivation, Kind, Manifest, RecordCounts, WorldCounts};
pub use model::{ModelAnswer, OracleModel, ReferenceModel, StatementAsked};
pub use mutate::{mutate, MutationKind};
pub use params::{
    ActivityClass, Behaviour, Category, HoldParams, LateFeeParams, LimitBand, LimitParams, PayerClass, PaymentParams, Rules, UnknownRules, WorldParams,
    HOLD_SETTINGS, LATE_FEE_SETTINGS, LIMIT_SETTINGS, PAYMENT_SETTINGS,
};
pub use request::{mutation_kinds, MutationRequest, MUTATION_KINDS};
