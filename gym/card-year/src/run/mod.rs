// lane: coordinator
//! `run`: pipeline assembly, binding a run to its stream, start, resume and end checks
//! (`docs/intent/gym/card-year/engine/engine-design.md` §2, §5). The public items of §5.1 are all
//! re-exported here.
//!
//! Short ids in this module: `RUN-001` is `NC-GYM-CARD-ENGINE-RUN-001`.

pub mod assemble;
pub mod begun;
pub(crate) mod change;
pub mod constants;
pub mod error;
pub mod files;
pub mod images;
pub mod inputs;
pub(crate) mod kind;
pub mod lock;
pub mod options;
pub mod outcome;
pub mod sinks;
pub mod start;

pub use assemble::{assemble, assemble_witnessed, Seams};
pub use begun::Begun;
pub use constants::{applied_constants, run_constants, run_tag, tag_of_identity};
pub use images::{check_images, Images};
pub use inputs::check_inputs;
pub use lock::{lock_dir, DirLock};
pub use options::{Expected, NoWrappers, Options, Topology, Wrappers};
pub use outcome::{EndCheck, EndValue, FailedCheck, Outcome, ResumePoint, Verdict, Written};
pub use sinks::create_sinks;
pub use start::{stands_at_stop, start};
