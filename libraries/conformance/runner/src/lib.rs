//! Conformance runner (conformance-design §6.3): runtime cells and the `matrix`, `crash`,
//! `syscall-order` and `rss` checks.
pub mod cell;
pub mod crash;
pub mod matrix;
pub mod rss;
pub mod strace;
