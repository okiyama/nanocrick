// lane: proof-core
//! The command line, the run directory, the digest and the checks of `run`
//! (`docs/intent/gym/card-year/proof/proof-specs.md`, section 1). Requirement ids `PROOF-…` in messages are
//! `NC-GYM-CARD-PROOF-…`.
//!
//! `args`, `files` and `checks` need the lane's own files only, `inputs` the sibling leaves but no run, and
//! `pipeline` runs the binary over whole streams. `manifests` has the commands over a damaged manifest and over a
//! directory whose run has lost its stream. `versions` holds what rules version 2 adds, `fees` what version 3 adds,
//! `expiry` what version 4 adds, `change` what version 5 and a year that changes its rules add, and `order` which of
//! several refusals `export`, `check` and `report` make.

#[path = "proof-core/args.rs"]
mod args;
#[path = "proof-core/change.rs"]
mod change;
#[path = "proof-core/checks.rs"]
mod checks;
#[path = "proof-core/directory.rs"]
mod directory;
#[path = "proof-core/expiry.rs"]
mod expiry;
#[path = "proof-core/fees.rs"]
mod fees;
#[path = "proof-core/files.rs"]
mod files;
#[path = "proof-core/inputs.rs"]
mod inputs;
#[path = "proof-core/manifests.rs"]
mod manifests;
#[path = "proof-core/order.rs"]
mod order;
#[path = "proof-core/pipeline.rs"]
mod pipeline;
#[path = "proof-core/support.rs"]
mod support;
#[path = "version-3/mod.rs"]
mod version_3;
#[path = "version-4/mod.rs"]
mod version_4;
#[path = "proof-core/versions.rs"]
mod versions;
