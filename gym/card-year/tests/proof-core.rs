// lane: proof-core
//! The command line, the run directory, the digest and the checks of `run`
//! (`docs/intent/gym/card-year/proof/proof-specs.md`, section 1). Requirement ids `PROOF-…` in messages are
//! `NC-GYM-CARD-PROOF-…`.
//!
//! `args`, `files` and `checks` need the lane's own files only, `inputs` the sibling leaves but no run, and
//! `pipeline` runs the binary over whole streams. `versions` holds what rules version 2 adds.

#[path = "proof-core/args.rs"]
mod args;
#[path = "proof-core/checks.rs"]
mod checks;
#[path = "proof-core/directory.rs"]
mod directory;
#[path = "proof-core/files.rs"]
mod files;
#[path = "proof-core/inputs.rs"]
mod inputs;
#[path = "proof-core/pipeline.rs"]
mod pipeline;
#[path = "proof-core/support.rs"]
mod support;
#[path = "proof-core/versions.rs"]
mod versions;
