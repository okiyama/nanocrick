//! nanocrick deterministic simulation harness (`NC-DST-SIM`, sim-design).
//!
//! The real pipeline runs in process over a storage layer, a source and sinks the harness
//! controls: [`SimStorage`] (the `Storage` seam of the savepoint store, in memory, with an
//! operation log and torn-write and crash faults), [`SimSource`] and [`SimSink`] (with stalls),
//! all over one [`SimWorld`]. Every fault is a value in a plan drawn from one seed, and every
//! result is compared with an uninterrupted baseline run and with a 30-line `HashMap` model of
//! the reference fraud chain ([`oracle`]).
#![warn(missing_docs)]

pub mod case;
pub mod io;
pub mod marking;
pub mod oracle;
pub mod scenario;
pub mod seeds;
pub mod storage;
pub mod stream;
pub mod suite;
pub mod world;

pub use io::{SimSink, SimSource};
pub use oracle::oracle;
pub use storage::{SimFile, SimStorage};
pub use world::{Fault, FaultPlan, Point, SimCrash, SimWorld, SinkKind, SlowSink, Trigger};
