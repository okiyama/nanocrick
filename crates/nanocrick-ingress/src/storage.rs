//! The storage seam the adapter's sidecars and the claim-ticket egress go through
//! (`ingress-design.md` §5): the `Storage` trait of `NC-CORE-STATE` (state LLD §9), re-exported.
//! The adapters and `ClaimTicketEgress` default to `FsStorage`; the simulation harness passes
//! its own implementation to their `open_with_storage` constructors.
pub use nc_core::savepoint::{FsStorage, OpenMode, Storage};
